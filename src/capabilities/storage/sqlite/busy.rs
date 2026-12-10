//! How a `SQLite` connection waits for a lock another connection holds, so that a call dropped
//! in the middle of the wait stops it (see `cancel`).
//!
//! `SQLite` waits inside the statement: when a lock is taken it calls a busy handler, which
//! sleeps and says whether to try again. Neither the progress handler nor `sqlite3_interrupt`
//! is looked at during that wait, and the handler `SQLite` gives a `busy_timeout` sleeps for
//! all of it. A call dropped meanwhile kept its connection busy for the rest of the timeout (5
//! s), and enough of them left the pool without a connection for as long. This handler sleeps
//! in short steps and gives up as soon as the connection is abandoned, so the statement
//! fails at once with `database is locked` and the pool gets the connection back.
//!
//! Safety: calls on the raw handle are made while sqlx's handle lock is held. `SQLite` calls
//! the handler only while a statement of its connection waits, and the connection owns the
//! handler's context, which it frees only when it closes.
//!
//! ## Design notes
//!
//! - **The schedule is `SQLite`'s own**: the same pauses (1, 2, 5, 10 ms and so on, up to
//!   100 ms) and the same total, so contention between writers behaves as before. Only the
//!   sleeping differs.
//! - **The timeout is read back from the connection** (`PRAGMA busy_timeout`) instead of being
//!   given again, so the connect options stay its one source.
//! - **A call that was dropped before its statement started does not wait at all**: the
//!   handler looks at the mark before its first sleep.
//! - **Known limit:** script SQL that runs `PRAGMA busy_timeout = n` puts `SQLite`'s own
//!   handler back for the rest of its connection's life. The pool closes the connection after
//!   the call, like any other it changed (see `lockdown`), but a statement of that call that
//!   waits goes on waiting after the call is dropped, for up to `n` ms. `n` can be as large as
//!   2147483647 (about 24.8 days), so one script call can hold its connection until the other
//!   writer releases the lock, and ten such calls leave the pool with none.

#![allow(unsafe_code)]

use std::ffi::{CStr, c_int, c_void};
use std::sync::Arc;
use std::time::{Duration, Instant};

use libsqlite3_sys as ffi;
use sqlx::sqlite::SqliteConnection;

use super::lockdown;
use super::session::Session;

/// The name a connection keeps its `Waiter` under.
const CONTEXT_KEY: &CStr = c"lur.busy";

/// Pause before each try, in milliseconds; the last one repeats. The same as `SQLite`'s
/// default handler.
const PAUSES_MS: [u64; 12] = [1, 2, 5, 10, 15, 20, 25, 25, 25, 50, 50, 100];

/// How long a sleep goes on before it looks at the mark again.
const LOOK_EVERY: Duration = Duration::from_millis(5);

/// What the busy handler works with. The connection owns it.
struct Waiter {
    session: Arc<Session>,
    timeout: Duration,
}

impl Waiter {
    /// Wait before the next try. False if there should be none.
    fn wait(&self, tries: u32) -> bool {
        let Some(pause) = pause_before(tries, self.timeout) else {
            return false;
        };
        self.sleep_unless_abandoned(pause)
    }

    /// Sleep for `pause`, or until the connection is abandoned. False in that case.
    fn sleep_unless_abandoned(&self, pause: Duration) -> bool {
        let wake = Instant::now() + pause;
        loop {
            if self.session.is_abandoned() {
                return false;
            }
            let left = wake.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return true;
            }
            std::thread::sleep(left.min(LOOK_EVERY));
        }
    }
}

/// How long to sleep before the try after `tries` earlier ones, or `None` once `timeout` has
/// gone by. The last pause is cut short so that the sleeps add up to `timeout`.
fn pause_before(tries: u32, timeout: Duration) -> Option<Duration> {
    let tries = usize::try_from(tries).unwrap_or(usize::MAX);
    let last = PAUSES_MS.len() - 1;
    let listed = tries.min(last);
    let repeats = u64::try_from(tries - listed).unwrap_or(u64::MAX);
    let slept_ms = PAUSES_MS[..listed]
        .iter()
        .sum::<u64>()
        .saturating_add(repeats.saturating_mul(PAUSES_MS[last]));
    let left = timeout
        .checked_sub(Duration::from_millis(slept_ms))
        .filter(|left| !left.is_zero())?;
    Some(Duration::from_millis(PAUSES_MS[listed]).min(left))
}

/// Make a restricted connection stop waiting for a lock once it is abandoned.
pub(super) async fn install(conn: &mut SqliteConnection) -> sqlx::Result<()> {
    let session = lockdown::session(conn).await?;
    let timeout_ms: i64 = sqlx::query_scalar("PRAGMA busy_timeout")
        .persistent(false)
        .fetch_one(&mut *conn)
        .await?;
    let timeout = Duration::from_millis(u64::try_from(timeout_ms).unwrap_or(0));
    let mut handle = conn.lock_handle().await?;
    // SAFETY: the handle is this connection's open handle, with no statement running, and
    // `handle` keeps sqlx off it until the call has returned.
    unsafe { register(handle.as_raw_handle().as_ptr(), Waiter { session, timeout }) }
}

/// # Safety
/// `db` must be an open connection with no statement running.
unsafe fn register(db: *mut ffi::sqlite3, waiter: Waiter) -> sqlx::Result<()> {
    let context = Box::into_raw(Box::new(waiter)).cast::<c_void>();
    // SAFETY: the caller's contract. `SQLite` takes ownership of `context`: it frees it with
    // `free_waiter` when the connection closes, or at once if it cannot store it.
    let rc = unsafe {
        ffi::sqlite3_set_clientdata(db, CONTEXT_KEY.as_ptr(), context, Some(free_waiter))
    };
    if rc != ffi::SQLITE_OK {
        return Err(setup_error("the busy handler's state"));
    }
    // SAFETY: the caller's contract. `SQLite` calls `wait_for_lock` only while a statement of
    // this connection waits for a lock, so never after the connection has freed `context`.
    let rc = unsafe { ffi::sqlite3_busy_handler(db, Some(wait_for_lock), context) };
    if rc != ffi::SQLITE_OK {
        return Err(setup_error("the busy handler"));
    }
    Ok(())
}

fn setup_error(what: &str) -> sqlx::Error {
    sqlx::Error::Configuration(format!("SQLite did not accept {what}").into())
}

/// # Safety
/// `context` must come from `Box::into_raw` of a `Waiter` and not be used again.
unsafe extern "C" fn free_waiter(context: *mut c_void) {
    // SAFETY: the caller's contract.
    drop(unsafe { Box::from_raw(context.cast::<Waiter>()) });
}

/// Tell `SQLite` whether to try for the lock again. `SQLite`'s C API fixes the signature.
/// Must not panic: it is called from C.
unsafe extern "C" fn wait_for_lock(context: *mut c_void, tries: c_int) -> c_int {
    // SAFETY: `context` is the `Waiter` of the connection making this call (see `register`).
    let waiter = unsafe { &*context.cast::<Waiter>() };
    c_int::from(waiter.wait(u32::try_from(tries).unwrap_or(0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pauses_are_sqlites_own_and_add_up_to_the_timeout() {
        let timeout = Duration::from_millis(5000);
        let mut pauses = Vec::new();
        while let Some(pause) = pause_before(u32::try_from(pauses.len()).unwrap(), timeout) {
            pauses.push(pause.as_millis());
        }
        assert_eq!(pauses[..12], [1, 2, 5, 10, 15, 20, 25, 25, 25, 50, 50, 100]);
        assert!(pauses[12..pauses.len() - 1].iter().all(|&ms| ms == 100));
        assert_eq!(pauses.iter().sum::<u128>(), timeout.as_millis());
    }

    #[test]
    fn a_timeout_of_zero_does_not_wait() {
        assert_eq!(pause_before(0, Duration::ZERO), None);
    }

    #[test]
    fn a_short_timeout_cuts_the_last_pause() {
        let timeout = Duration::from_millis(5);
        let pauses: Vec<_> = (0..4).map(|tries| pause_before(tries, timeout)).collect();
        let ms = Duration::from_millis;
        assert_eq!(pauses, [Some(ms(1)), Some(ms(2)), Some(ms(2)), None]);
    }
}
