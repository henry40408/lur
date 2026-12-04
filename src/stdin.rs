//! Standard input, with an optional deadline.
//!
//! A read that waits for the writer does so in a syscall that neither timeout layer can
//! interrupt. With a deadline, each read is made only once `poll` says there is something to
//! take, and fails with `TimedOut` past the deadline. Without one it just blocks.
//!
//! Writes are not handled this way: polling before each of them costs several times the
//! write itself, so in a script run a stuck one is left to the watchdog (`watchdog.rs`).
//!
//! Unix only: elsewhere the deadline is not applied.

use std::io::{self, BufReader, Read};
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

/// Everything that reads standard input goes through this one buffer. `std::io::stdin` has a
/// buffer of its own that `poll` cannot see, so nothing may read through it.
static BUFFERED: LazyLock<Mutex<BufReader<Input>>> =
    LazyLock::new(|| Mutex::new(BufReader::new(Input { deadline: None })));

/// Unbuffered standard input.
pub struct Input {
    deadline: Option<Instant>,
}

impl Read for Input {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        sys::read(buf, self.deadline)
    }
}

/// Buffered standard input, for reads that end at `deadline`.
pub fn lock(deadline: Option<Instant>) -> MutexGuard<'static, BufReader<Input>> {
    let mut input = BUFFERED.lock().unwrap_or_else(PoisonError::into_inner);
    input.get_mut().deadline = deadline;
    input
}

#[cfg(unix)]
mod sys {
    use std::io;
    use std::os::fd::{AsFd, BorrowedFd};
    use std::time::{Duration, Instant};

    use rustix::event::{PollFd, PollFlags, Timespec, poll};
    use rustix::io::Errno;

    /// Some systems refuse a very long wait; the clock is read again after each one.
    const LONGEST_WAIT: Duration = Duration::from_secs(24 * 60 * 60);

    /// As with `std::io::stdin`, a closed standard input reads as empty.
    pub fn read(buf: &mut [u8], deadline: Option<Instant>) -> io::Result<usize> {
        let stdin = io::stdin();
        loop {
            if let Some(deadline) = deadline {
                wait_readable(stdin.as_fd(), deadline)?;
            }
            match rustix::io::read(&stdin, &mut *buf) {
                Err(Errno::BADF) => return Ok(0),
                // The parent handed down a non-blocking standard input.
                Err(Errno::AGAIN) if deadline.is_some() => {}
                result => return Ok(result?),
            }
        }
    }

    /// Returns once a read of `fd` would not wait; `TimedOut` at `deadline`.
    fn wait_readable(fd: BorrowedFd<'_>, deadline: Instant) -> io::Result<()> {
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(io::Error::new(io::ErrorKind::TimedOut, "deadline exceeded"));
            }
            let wait = Timespec::try_from(left.min(LONGEST_WAIT)).expect("a day fits");
            match poll(&mut [PollFd::new(&fd, PollFlags::IN)], Some(&wait)) {
                // Nothing yet, or a signal: look at the clock again.
                Ok(0) | Err(Errno::INTR) => {}
                // Any event, errors included: the read reports what it was.
                Ok(_) => return Ok(()),
                Err(e) => return Err(e.into()),
            }
        }
    }
}

#[cfg(not(unix))]
mod sys {
    use std::io::{self, Read};
    use std::time::Instant;

    pub fn read(buf: &mut [u8], _: Option<Instant>) -> io::Result<usize> {
        io::stdin().lock().read(buf)
    }
}
