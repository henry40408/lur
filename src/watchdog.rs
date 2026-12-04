//! The last resort for `--timeout` on a script run.
//!
//! The deadline interrupt and `tokio::time::timeout` cannot reach a thread inside a blocking
//! call, such as a write to a pipe nobody reads, or the flush on the way out. A thread outside
//! the run ends a process that is still there a while after its limit. What could not be
//! written by then is lost.
//!
//! Watching from outside costs the run nothing, unlike waiting for each stream to be ready.
//!
//! Unix only: elsewhere nothing watches.

use std::time::Duration;

/// Starts watching a run that may take `limit`.
#[cfg(unix)]
pub fn start(limit: Duration) {
    std::thread::spawn(move || {
        std::thread::sleep(limit.saturating_add(unix::OVERRUN));
        unix::end_process();
    });
}

#[cfg(not(unix))]
pub fn start(_limit: Duration) {}

#[cfg(unix)]
mod unix {
    use std::io::Write;
    use std::sync::mpsc;
    use std::time::Duration;

    /// How long past its limit a run has to end by itself.
    pub const OVERRUN: Duration = Duration::from_secs(1);
    /// How long the writes made on its behalf may then take.
    const LAST_WRITES: Duration = Duration::from_secs(1);
    const TIMED_OUT: i32 = 124;

    pub fn end_process() -> ! {
        let (running, finished) = mpsc::channel::<()>();
        // Either stream may be the stuck one, so neither waits for the other.
        for write in [flush_output, report] {
            let running = running.clone();
            // Ending the process must not depend on there being a thread to write with.
            let _ = std::thread::Builder::new().spawn(move || {
                write();
                drop(running);
            });
        }
        drop(running);
        // Returns as soon as both are done.
        let _ = finished.recv_timeout(LAST_WRITES);
        exit_now(TIMED_OUT)
    }

    fn flush_output() {
        let _ = std::io::stdout().flush();
        flush_c_streams();
    }

    fn report() {
        let _ = writeln!(
            std::io::stderr(),
            "lur: still running past the time limit, exiting"
        );
    }

    #[allow(
        unsafe_code,
        reason = "C stdio, which holds what `print` wrote, has no safe interface"
    )]
    fn flush_c_streams() {
        // SAFETY: a null stream asks `fflush` for every output stream, under their locks.
        unsafe { libc::fflush(std::ptr::null_mut()) };
    }

    #[allow(
        unsafe_code,
        reason = "`std::process::exit` flushes the streams, which may be what is stuck"
    )]
    fn exit_now(code: i32) -> ! {
        // SAFETY: `_exit` has no preconditions.
        unsafe { libc::_exit(code) }
    }
}
