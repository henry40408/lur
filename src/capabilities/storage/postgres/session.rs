//! Clears what a call leaves on a pooled connection, so that the next call does not see it:
//! settings, the role, temporary objects, advisory locks, `LISTEN`, cursors and prepared
//! statements. A connection that a dropped call left busy is closed.
//!
//! ## Design notes
//!
//! - **After every release**, since the SQL does not show what changes a session: a `SELECT`
//!   can call `set_config` or take a lock. Releasing at once also frees the locks of a call
//!   that ended, instead of holding them until the connection is next used.
//! - **Not `DISCARD ALL`**, which also drops the statements `sqlx` has prepared and cached.
//! - **Some leftovers close the connection**: a statement prepared in SQL, and driver
//!   statements on the server that do not number what `sqlx` has cached. Fewer
//!   (`DEALLOCATE`, `DISCARD ALL`) would fail a later transaction; more are left behind by a
//!   call cancelled while preparing. Both are rare, so neither earns a round trip.
//! - **A failed reset closes the connection** (`sqlx` does so when this hook fails).
//! - **Only a connection idle for a while is pinged before use**, in place of `sqlx`'s ping
//!   on every acquire: one round trip less pays for the reset, which has just shown the
//!   connection to be alive. One lost within that time fails the call that gets it.
//! - **A release takes two round trips** (the reset, then `sqlx`'s own ping), so calls in a
//!   row spread over more of the pool's connections.
//! - **A release that takes too long closes the connection.** A dropped call leaves it busy
//!   until the server answers. `sqlx` offers no query cancellation and hides the backend key
//!   a cancel request needs, so the connection is given up instead. A reset that is slow for
//!   another reason costs its connection too, and a reconnect.
//! - **The server is asked to watch for its client** (`client_connection_check_interval`), so
//!   the statement of a closed connection stops. `lur`'s value replaces one from the URL or
//!   the database: a statement that runs on is outside the pool's limit, so it must stop
//!   soon. Where the server refuses the setting (before `PostgreSQL` 14, or on a system that
//!   cannot tell) a busy connection is waited for instead.
//! - **Known limit:** a statement that turns the watch off, or waits where the server does not
//!   look (a `COMMIT` waiting for a synchronous standby), runs on after its connection is
//!   closed.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use sqlx::postgres::{PgConnection, PgDatabaseError, PgPoolOptions, PgSeverity};
use sqlx::{Connection, Row};

/// Sent with `LEFTOVERS` in one message, so one round trip.
const CLEAR: &str = "\
    CLOSE ALL; SET SESSION AUTHORIZATION DEFAULT; RESET ALL; UNLISTEN *; \
    SELECT pg_catalog.pg_advisory_unlock_all(); DISCARD TEMP; DISCARD SEQUENCES; ";

/// Counts the prepared statements that are left: those made in SQL, then those made by the
/// driver.
const LEFTOVERS: &str = "\
    SELECT count(*) FILTER (WHERE from_sql), count(*) FILTER (WHERE NOT from_sql) \
    FROM pg_catalog.pg_prepared_statements";

/// Makes the server check, while a statement runs, that its client is still there.
const WATCH_CLIENT: &str = "SET client_connection_check_interval = '100ms'; ";

/// How long the release of a watched connection may take.
const RELEASE_LIMIT: Duration = Duration::from_secs(1);

/// How long a pooled connection is trusted to be alive.
const IDLE_BEFORE_PING: Duration = Duration::from_secs(1);

/// Options for a pool whose connections start every call with a clean session.
pub(super) fn pool_options() -> PgPoolOptions {
    // Whether the server of the newest connection accepts `WATCH_CLIENT`.
    let watched = Arc::new(AtomicBool::new(false));
    let accepted = Arc::clone(&watched);
    PgPoolOptions::new()
        .after_connect(move |conn, _| {
            let accepted = Arc::clone(&accepted);
            Box::pin(async move {
                accepted.store(start_watch(conn).await?, Ordering::Relaxed);
                Ok(())
            })
        })
        .test_before_acquire(false)
        .before_acquire(|conn, meta| {
            Box::pin(async move {
                if meta.idle_for > IDLE_BEFORE_PING {
                    conn.ping().await?;
                }
                Ok(true)
            })
        })
        .after_release(move |conn, _| Box::pin(release(conn, watched.load(Ordering::Relaxed))))
}

/// Whether the server accepts the watch.
async fn start_watch(conn: &mut PgConnection) -> sqlx::Result<bool> {
    match sqlx::raw_sql(WATCH_CLIENT).execute(conn).await {
        Ok(_) => Ok(true),
        Err(e) if is_refusal(&e) => Ok(false),
        Err(e) => Err(e),
    }
}

/// Whether the server turned a statement down and kept the connection.
fn is_refusal(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .and_then(|e| e.try_downcast_ref::<PgDatabaseError>())
        .is_some_and(|e| !matches!(e.severity(), PgSeverity::Fatal | PgSeverity::Panic))
}

/// Reset the session; whether the connection may be used again.
async fn release(conn: &mut PgConnection, watched: bool) -> sqlx::Result<bool> {
    let reset = reset(conn, watched);
    if !watched {
        return reset.await;
    }
    // Closing a busy connection frees its place in the pool, and the server stops the
    // statement.
    tokio::time::timeout(RELEASE_LIMIT, reset)
        .await
        .unwrap_or(Ok(false))
}

/// Clear the session; whether nothing is left that the next call must not meet.
async fn reset(conn: &mut PgConnection, watched: bool) -> sqlx::Result<bool> {
    // `RESET ALL` drops the watch, so it is asked for again.
    let watch = if watched { WATCH_CLIENT } else { "" };
    let batch = [CLEAR, watch, LEFTOVERS].concat();
    let rows = sqlx::raw_sql(sqlx::AssertSqlSafe(batch))
        .fetch_all(&mut *conn)
        .await?;
    let Some(left) = rows.last() else {
        return Ok(false);
    };
    let made_in_sql: i64 = left.try_get(0)?;
    let made_by_driver: i64 = left.try_get(1)?;
    let cached = conn.cached_statements_size();
    Ok(made_in_sql == 0 && usize::try_from(made_by_driver) == Ok(cached))
}
