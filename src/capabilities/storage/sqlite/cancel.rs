//! What dropping a call (`lur.async.race`, `--timeout`) does to its `SQLite` statement.
//!
//! Dropping a future only stops listening: the connection's worker thread carries on. So a call
//! dropped mid-statement marks its connection abandoned (see `Session`), and the connection asks
//! for that mark while it works: a progress handler stops a statement between its
//! instructions, a commit hook turns a commit into a rollback, and the busy handler (see
//! `busy`) stops waiting for a lock. Once the worker has finished, the pool takes the mark
//! back and keeps the connection, unless something else is left on it. A `db.tx` with a
//! dropped statement is rolled back as a whole.
//!
//! ## Design notes
//!
//! - **A mark the worker asks for, not `sqlite3_interrupt`**, which does nothing to a statement
//!   that has not started, such as one still queued for the worker. It also does not reach a
//!   busy handler, which is why `busy` reads the mark itself.
//! - **The commit hook** covers a write too short for the progress handler to see.
//! - **The progress handler looks every 10 instructions**, not every 1000. A statement that
//!   calls a slow function for each row can spend over a second in 1000 instructions, and the
//!   pool did not get its connection back for that long after the call was dropped.
//! - **One function call is not stopped.** Neither handler runs inside a built-in function such
//!   as `randomblob` or `replace`, so one call over a huge value runs to its end.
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

/// Virtual machine instructions between two looks at the mark. A statement that calls a slow
/// function for each row is stopped after about this many instructions' worth of rows, so 1000
/// kept a connection busy for over a second. A look costs little: 10 is about 2% slower than
/// 1000 on a CPU-bound scan, and 1 is about 13% slower.
const INSTRUCTIONS_PER_CHECK: i32 = 10;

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
    use std::path::Path;
    use std::time::{Duration, Instant};

    use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode};

    use super::super::{MemoryDb, contended_pool, hold_write_lock, restricted_pool_options};
    use super::*;

    const WRITE: &str = "INSERT INTO lur_kv (key, value) VALUES ('k', 'v')";

    fn file_options(dir: &Path) -> SqliteConnectOptions {
        SqliteConnectOptions::new()
            .filename(dir.join("lock.db"))
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
    }

    fn block_on<F: Future>(future: F) -> F::Output {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(future)
    }

    // The lock stays held, so only the dropped statement can have freed its connection.
    async fn assert_a_dropped_waiter_frees_its_connection(options: SqliteConnectOptions) {
        let pool = contended_pool(options, 2).await;
        let _writer = hold_write_lock(&pool).await;
        let waiting = execute(&pool, sqlx::query(WRITE));
        let dropped = tokio::time::timeout(Duration::from_millis(50), waiting).await;
        assert!(dropped.is_err(), "the write waits for the lock");

        let freed = tokio::time::timeout(Duration::from_secs(1), pool.acquire()).await;
        assert!(
            freed.is_ok(),
            "the dropped statement still holds its connection"
        );
    }

    #[test]
    fn sqlite_a_statement_dropped_while_waiting_for_a_lock_frees_its_connection() {
        block_on(async {
            let dir = tempfile::tempdir().unwrap();
            assert_a_dropped_waiter_frees_its_connection(file_options(dir.path())).await;
        });
    }

    #[test]
    fn sqlite_a_statement_dropped_while_waiting_in_memory_frees_its_connection() {
        block_on(async {
            let memory = MemoryDb::default();
            let options = memory.connect_options(0).await.unwrap();
            assert_a_dropped_waiter_frees_its_connection(options).await;
        });
    }

    // Dropped before it began, so the mark is set when the statement first meets the lock.
    #[test]
    fn sqlite_an_abandoned_connection_does_not_wait_for_a_lock() {
        block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let pool = contended_pool(file_options(dir.path()), 2).await;
            let _writer = hold_write_lock(&pool).await;
            let (mut conn, session) = lease(&pool).await.unwrap();

            session.abandon();
            let started = Instant::now();
            let refused = sqlx::query(WRITE).execute(&mut *conn).await.unwrap_err();
            assert!(
                refused.to_string().contains("database is locked"),
                "{refused}"
            );
            assert!(started.elapsed() < Duration::from_secs(1), "it waited");
        });
    }

    #[test]
    fn sqlite_a_statement_waits_for_a_lock_that_is_released_in_time() {
        block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let pool = contended_pool(file_options(dir.path()), 2).await;
            let mut writer = hold_write_lock(&pool).await;

            let write = execute(&pool, sqlx::query(WRITE));
            let release = async {
                tokio::time::sleep(Duration::from_millis(300)).await;
                let session = lockdown::session(&mut writer).await.unwrap();
                session.run_control(&mut writer, "ROLLBACK").await.unwrap();
            };
            let (written, ()) = tokio::join!(write, release);
            assert_eq!(written.unwrap().rows_affected(), 1);
        });
    }

    // The timeout is the one in the connect options, not a fixed one.
    #[test]
    fn sqlite_a_statement_gives_up_when_the_busy_timeout_ends() {
        block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let options = file_options(dir.path()).busy_timeout(Duration::from_millis(300));
            let pool = restricted_pool_options()
                .max_connections(2)
                .connect_with(options)
                .await
                .unwrap();
            sqlx::query("CREATE TABLE lur_kv (key TEXT, value BLOB)")
                .execute(&pool)
                .await
                .unwrap();
            let _writer = hold_write_lock(&pool).await;

            let started = Instant::now();
            let refused = execute(&pool, sqlx::query(WRITE)).await.unwrap_err();
            let waited = started.elapsed();
            assert!(
                refused.to_string().contains("database is locked"),
                "{refused}"
            );
            assert!(
                waited >= Duration::from_millis(250),
                "gave up after {waited:?}"
            );
            assert!(waited < Duration::from_secs(2), "waited {waited:?}");
        });
    }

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

    // A statement that calls a slow function for each row has to be stopped after a few rows,
    // not dozens, so this counts the rows an abandoned statement still produces. It is the
    // number of rows, not a time, so that a busy machine cannot change the outcome.
    #[test]
    fn sqlite_an_abandoned_statement_stops_within_a_few_rows() {
        use futures_util::StreamExt;

        block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let pool = contended_pool(file_options(dir.path()), 1).await;
            let (mut conn, session) = lease(&pool).await.unwrap();

            session.abandon();
            let endless = sqlx::query(
                "WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM c) SELECT x FROM c",
            );
            let mut rows = endless.fetch(&mut *conn);
            let mut produced = 0;
            while let Some(Ok(_)) = rows.next().await {
                produced += 1;
                assert!(produced < 20, "still producing rows after {produced}");
            }
        });
    }

    // A write of the file header takes fewer instructions than the progress handler waits for,
    // so only the commit hook can stop it.
    #[test]
    fn sqlite_an_abandoned_connection_commits_nothing() {
        use sqlx::Row;

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let backend = super::super::max1_backend(dir.path()).await;
            let (mut conn, session) = lease(&backend.pool).await.unwrap();

            session.abandon();
            let refused = sqlx::query("PRAGMA user_version = 7")
                .execute(&mut *conn)
                .await
                .unwrap_err();
            assert!(
                refused.to_string().contains("constraint failed"),
                "{refused}"
            );
            drop(conn);

            let version = sqlx::query("PRAGMA user_version");
            let rows = fetch_all(&backend.pool, version).await.unwrap();
            assert_eq!(rows[0].get::<i64, _>(0), 0, "the write was rolled back");
        });
    }
}
