//! Time limits on a *serve* client that stops making progress, so that it cannot hold
//! a connection for ever. hyper limits the whole request head, from when it starts
//! waiting for it, which also bounds an idle connection. The body and the response are
//! limited here.
//!
//! The body limit is on one pause, not on the whole upload, so a large upload over a
//! slow link goes on for as long as it moves.
//!
//! The response limit is on how long one write stays blocked, which catches more than
//! a client that stops reading: a kernel reports a full socket writable only once a good
//! part of its send buffer has drained, so a client that reads too slowly to drain that
//! part within the limit is cut off too (on Linux over loopback, a 25 KiB/s download
//! was cut at 30 s and a 40 KiB/s one was not). `TCP_NOTSENT_LOWAT` helps only partly,
//! and only on Linux. Only writes are timed on the stream, because hyper keeps a read
//! pending while a handler runs.

use std::future::Future;
use std::io::{self, IoSlice};
use std::pin::Pin;
use std::task::{Context, Poll, ready};
use std::time::Duration;

use http_body_util::BodyExt;
use hyper::body::{Body, Bytes};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::time::Sleep;

/// Why a request body was not collected.
pub(crate) enum BodyError<E> {
    /// The client sent nothing for the whole limit.
    Stalled,
    Read(E),
}

/// Collects `body`, giving up when nothing of it arrives for `limit`.
pub(crate) async fn collect_body<B>(
    mut body: B,
    limit: Option<Duration>,
) -> Result<Vec<u8>, BodyError<B::Error>>
where
    B: Body<Data = Bytes> + Unpin,
{
    let mut collected = Vec::new();
    loop {
        let next = body.frame();
        let frame = match limit {
            Some(limit) => tokio::time::timeout(limit, next)
                .await
                .map_err(|_elapsed| BodyError::Stalled)?,
            None => next.await,
        };
        let Some(frame) = frame else {
            return Ok(collected);
        };
        if let Ok(data) = frame.map_err(BodyError::Read)?.into_data() {
            collected.extend_from_slice(&data);
        }
    }
}

/// A client's stream, on which a write fails once it has been blocked for `limit`.
pub(crate) struct WriteLimited<S> {
    stream: S,
    limit: Option<Duration>,
    /// Runs while a write is blocked.
    blocked: Option<Pin<Box<Sleep>>>,
}

impl<S> WriteLimited<S> {
    pub(crate) fn new(stream: S, limit: Option<Duration>) -> Self {
        Self {
            stream,
            limit,
            blocked: None,
        }
    }

    /// Passes `written` on, unless writes have now been blocked for the whole limit.
    fn timed(
        &mut self,
        cx: &mut Context<'_>,
        written: Poll<io::Result<usize>>,
    ) -> Poll<io::Result<usize>> {
        let Some(limit) = self.limit else {
            return written;
        };
        if written.is_ready() {
            self.blocked = None;
            return written;
        }
        let blocked = self
            .blocked
            .get_or_insert_with(|| Box::pin(tokio::time::sleep(limit)));
        ready!(blocked.as_mut().poll(cx));
        Poll::Ready(Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "response write blocked for the whole client timeout",
        )))
    }
}

impl<S: AsyncRead + Unpin> AsyncRead for WriteLimited<S> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_read(cx, buf)
    }
}

/// Flush and shutdown are not timed: neither waits on a TCP stream.
impl<S: AsyncWrite + Unpin> AsyncWrite for WriteLimited<S> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        let written = Pin::new(&mut self.stream).poll_write(cx, buf);
        self.timed(cx, written)
    }

    fn poll_write_vectored(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bufs: &[IoSlice<'_>],
    ) -> Poll<io::Result<usize>> {
        let written = Pin::new(&mut self.stream).poll_write_vectored(cx, bufs);
        self.timed(cx, written)
    }

    fn is_write_vectored(&self) -> bool {
        self.stream.is_write_vectored()
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_shutdown(cx)
    }
}

#[cfg(test)]
mod tests {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    use super::*;

    const LIMIT: Duration = Duration::from_secs(30);
    /// A pause just inside the limit.
    const ALMOST: Duration = Duration::from_secs(29);

    #[tokio::test(start_paused = true)]
    async fn a_write_nobody_takes_fails_after_the_limit() {
        let (near, _far) = tokio::io::duplex(4);
        let mut stream = WriteLimited::new(near, Some(LIMIT));
        let started = tokio::time::Instant::now();

        let failed = stream.write_all(b"more than four bytes").await.unwrap_err();

        assert_eq!(failed.kind(), io::ErrorKind::TimedOut);
        assert_eq!(started.elapsed().as_secs(), LIMIT.as_secs());
    }

    #[tokio::test(start_paused = true)]
    async fn a_write_that_keeps_moving_outlasts_the_limit() {
        let (near, mut far) = tokio::io::duplex(4);
        let mut stream = WriteLimited::new(near, Some(LIMIT));
        let reader = tokio::spawn(async move {
            let mut taken = [0; 4];
            for _ in 0..5 {
                tokio::time::sleep(ALMOST).await;
                far.read_exact(&mut taken).await.unwrap();
            }
            far
        });

        stream.write_all(b"twenty bytes in all.").await.unwrap();
        reader.await.unwrap();
    }
}
