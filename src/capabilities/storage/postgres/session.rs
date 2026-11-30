//! Clears what a call leaves on a pooled connection, so that the next call does not see it:
//! settings, the role, temporary objects, advisory locks, `LISTEN`, cursors and prepared
//! statements.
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

use std::time::Duration;

use sqlx::postgres::{PgConnection, PgPoolOptions};
use sqlx::{Connection, Row};

/// One message, so one round trip. Its last row counts the prepared statements that are left:
/// those made in SQL, then those made by the driver.
const RESET: &str = "\
    CLOSE ALL; SET SESSION AUTHORIZATION DEFAULT; RESET ALL; UNLISTEN *; \
    SELECT pg_catalog.pg_advisory_unlock_all(); DISCARD TEMP; DISCARD SEQUENCES; \
    SELECT count(*) FILTER (WHERE from_sql), count(*) FILTER (WHERE NOT from_sql) \
    FROM pg_catalog.pg_prepared_statements";

/// How long a pooled connection is trusted to be alive.
const IDLE_BEFORE_PING: Duration = Duration::from_secs(1);

/// Options for a pool whose connections start every call with a clean session.
pub(super) fn pool_options() -> PgPoolOptions {
    PgPoolOptions::new()
        .test_before_acquire(false)
        .before_acquire(|conn, meta| {
            Box::pin(async move {
                if meta.idle_for > IDLE_BEFORE_PING {
                    conn.ping().await?;
                }
                Ok(true)
            })
        })
        .after_release(|conn, _| Box::pin(reset(conn)))
}

/// Reset the session; whether the connection may be used again.
async fn reset(conn: &mut PgConnection) -> sqlx::Result<bool> {
    let rows = sqlx::raw_sql(RESET).fetch_all(&mut *conn).await?;
    let Some(left) = rows.last() else {
        return Ok(false);
    };
    let made_in_sql: i64 = left.try_get(0)?;
    let made_by_driver: i64 = left.try_get(1)?;
    let cached = conn.cached_statements_size();
    Ok(made_in_sql == 0 && usize::try_from(made_by_driver) == Ok(cached))
}
