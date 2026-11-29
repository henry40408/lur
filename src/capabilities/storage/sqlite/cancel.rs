//! What dropping a call (`lur.async.race`, `--timeout`) does to its `SQLite` statement.
//!
//! Dropping a future only stops listening: the connection's worker thread carries on. So a call
//! dropped mid-statement marks its connection abandoned (see `Session`), and the connection asks
//! for that mark while it works: a progress handler stops a statement between its
//! instructions, and a commit hook turns a commit into a rollback. Once the worker has
//! finished, the pool takes the mark back and keeps the connection, unless something else is
//! left on it. A `db.tx` with a dropped statement is rolled back as a whole.
//!
//! ## Design notes
//!
//! - **A mark the worker asks for, not `sqlite3_interrupt`**, which does nothing to a statement
//!   that has not started, such as one still queued for the worker.
//! - **The commit hook** covers a write too short for the progress handler to see, such as one
//!   that was waiting for the write lock.
//! - **The whole transaction goes**: a short statement may finish before it can be stopped, so
//!   keeping the rest would commit a mix that depends on timing.
//! - **No extra round trip**: asking a connection for its session replaces the pool's ping
//!   before each use.

use std::sync::Arc;

use sqlx::Sqlite;
use sqlx::pool::PoolConnection;
use sqlx::sqlite::{SqliteConnection, SqlitePool, SqliteQueryResult, SqliteRow};

use super::Query;
use super::lockdown;
use super::session::Session;

/// Virtual machine instructions between two looks at the mark.
const INSTRUCTIONS_PER_CHECK: i32 = 1000;

/// Make a restricted connection stop working once it is abandoned.
pub(super) async fn install(conn: &mut SqliteConnection) -> sqlx::Result<()> {
    let session = lockdown::session(conn).await?;
    let mut handle = conn.lock_handle().await?;
    let running = session.clone();
    // Both callbacks answer whether to carry on.
    handle.set_progress_handler(INSTRUCTIONS_PER_CHECK, move || !running.is_abandoned());
    handle.set_commit_hook(move || !session.is_abandoned());
    Ok(())
}

/// Run a statement on a pooled connection, abandoning it if dropped first.
pub(super) async fn execute(
    pool: &SqlitePool,
    query: Query<'_>,
) -> sqlx::Result<SqliteQueryResult> {
    let (mut conn, session) = lease(pool).await?;
    session.watch(query.execute(&mut *conn)).await
}

/// Like `execute`, for every row.
pub(super) async fn fetch_all(pool: &SqlitePool, query: Query<'_>) -> sqlx::Result<Vec<SqliteRow>> {
    let (mut conn, session) = lease(pool).await?;
    session.watch(query.fetch_all(&mut *conn)).await
}

/// Like `execute`, for the first row if there is one.
pub(super) async fn fetch_optional(
    pool: &SqlitePool,
    query: Query<'_>,
) -> sqlx::Result<Option<SqliteRow>> {
    let (mut conn, session) = lease(pool).await?;
    session.watch(query.fetch_optional(&mut *conn)).await
}

async fn lease(pool: &SqlitePool) -> sqlx::Result<(PoolConnection<Sqlite>, Arc<Session>)> {
    let mut conn = pool.acquire().await?;
    let session = lockdown::session(&mut conn).await?;
    Ok((conn, session))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    // A pool of one, so that a reused connection is the only one there can be.
    #[test]
    fn sqlite_a_connection_is_reused_after_a_dropped_statement() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let backend = super::super::max1_backend(dir.path()).await;
            let (conn, before) = lease(&backend.pool).await.unwrap();
            drop(conn);

            let endless = sqlx::query(
                "WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM c) \
                 SELECT count(*) FROM c",
            );
            let limit = Duration::from_millis(20);
            let dropped = tokio::time::timeout(limit, fetch_all(&backend.pool, endless)).await;
            assert!(dropped.is_err(), "the statement never ends");

            let (_conn, after) = lease(&backend.pool).await.unwrap();
            assert!(Arc::ptr_eq(&before, &after), "the same connection");
            assert!(!after.is_abandoned(), "the mark is taken back");
        });
    }

    // Too short for the progress handler, so only the commit hook can stop it.
    #[test]
    fn sqlite_an_abandoned_connection_commits_nothing() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let backend = super::super::max1_backend(dir.path()).await;
            let (mut conn, session) = lease(&backend.pool).await.unwrap();

            session.abandon();
            let insert = sqlx::query("INSERT INTO lur_kv (key, value) VALUES ('k', 'v')");
            let refused = insert.execute(&mut *conn).await.unwrap_err();
            assert!(
                refused.to_string().contains("constraint failed"),
                "{refused}"
            );
            drop(conn);

            let count = sqlx::query("SELECT key FROM lur_kv");
            let rows = fetch_all(&backend.pool, count).await.unwrap();
            assert!(rows.is_empty(), "the insert was rolled back");
        });
    }
}
