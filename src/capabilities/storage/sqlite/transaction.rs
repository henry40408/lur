//! A transaction on a connection pinned until it ends. Script SQL cannot issue transaction
//! statements (see `lockdown`), so only this code begins and ends one.
//!
//! Dropping a `PinnedTransaction` that has not ended (cancellation, a failed `COMMIT`) abandons
//! its connection (see `cancel`) and returns it mid-transaction; the pool then discards it,
//! which rolls back.

use std::ops::{Deref, DerefMut};
use std::sync::Arc;

use sqlx::pool::PoolConnection;
use sqlx::sqlite::{SqliteConnection, SqlitePool, SqliteRow};
use sqlx::{Row, Sqlite};

use super::super::ForeignKeys;
use super::lockdown;
use super::session::Session;

pub(super) struct PinnedTransaction {
    conn: PoolConnection<Sqlite>,
    session: Arc<Session>,
    foreign_keys: ForeignKeys,
}

impl PinnedTransaction {
    /// `BEGIN IMMEDIATE`: take the write lock up front.
    pub(super) async fn begin(pool: &SqlitePool, foreign_keys: ForeignKeys) -> sqlx::Result<Self> {
        let mut conn = pool.acquire().await?;
        let session = lockdown::session(&mut conn).await?;
        // Dropped while it waits for the write lock, the connection is abandoned, which ends
        // the wait.
        session
            .watch(open(&session, &mut conn, foreign_keys))
            .await?;
        session.enter_transaction();
        Ok(Self {
            conn,
            session,
            foreign_keys,
        })
    }

    /// Describe a row that breaks a foreign key, if this transaction left them unchecked.
    pub(super) async fn foreign_key_violation(&mut self) -> sqlx::Result<Option<String>> {
        if self.foreign_keys == ForeignKeys::Enforced {
            return Ok(None);
        }
        // The pragma, not `pragma_foreign_key_check`, which a table of that name would hide.
        let row = sqlx::query("PRAGMA foreign_key_check")
            .persistent(false)
            .fetch_optional(&mut *self.conn)
            .await?;
        row.map(|row| describe_violation(&row)).transpose()
    }

    pub(super) async fn commit(mut self) -> sqlx::Result<()> {
        self.session.run_control(&mut self.conn, "COMMIT").await?;
        self.leave();
        Ok(())
    }

    pub(super) async fn rollback(mut self) -> sqlx::Result<()> {
        self.session.run_control(&mut self.conn, "ROLLBACK").await?;
        self.leave();
        Ok(())
    }

    /// Whether `SQLite` still holds the transaction open: some errors make it roll back.
    pub(super) async fn is_open(&mut self) -> sqlx::Result<bool> {
        Ok(!lockdown::is_autocommit(&mut self.conn).await?)
    }

    pub(super) fn session(&self) -> Arc<Session> {
        self.session.clone()
    }

    /// Hand back the connection once no transaction is open on it.
    pub(super) fn leave(self) {
        self.session.leave_transaction();
    }
}

impl Drop for PinnedTransaction {
    fn drop(&mut self) {
        // Still open, so whoever ran it has given up: nothing more of it may run or commit.
        if self.session.is_in_transaction() {
            self.session.abandon();
        }
    }
}

impl Deref for PinnedTransaction {
    type Target = SqliteConnection;

    fn deref(&self) -> &Self::Target {
        &self.conn
    }
}

impl DerefMut for PinnedTransaction {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.conn
    }
}

/// Run the statements that open a transaction on `conn`.
async fn open(
    session: &Session,
    conn: &mut SqliteConnection,
    foreign_keys: ForeignKeys,
) -> sqlx::Result<()> {
    if foreign_keys == ForeignKeys::CheckedAtCommit {
        // Marked first: however this call ends, the pool must not hand the connection on.
        session.mark_altered();
        // `SQLite` takes this only outside a transaction.
        sqlx::raw_sql("PRAGMA foreign_keys = OFF")
            .execute(&mut *conn)
            .await?;
    }
    session.run_control(conn, "BEGIN IMMEDIATE").await
}

/// Put a row of `PRAGMA foreign_key_check` into words.
fn describe_violation(row: &SqliteRow) -> sqlx::Result<String> {
    let table: String = row.try_get(0)?;
    // NULL for a `WITHOUT ROWID` table.
    let rowid: Option<i64> = row.try_get(1)?;
    let parent: String = row.try_get(2)?;
    let which = rowid.map_or_else(|| "a row".to_owned(), |id| format!("rowid {id}"));
    Ok(format!(
        "{which} of table {table:?} has no matching row in {parent:?}"
    ))
}

/// Whether a script statement run inside a transaction may stay in the statement cache. The
/// authorizer is asked only when a statement is compiled, so a cached savepoint statement
/// would later run outside a transaction unchecked. Each kind contains one of these words.
pub(super) fn may_be_cached(sql: &str) -> bool {
    let sql = sql.to_ascii_lowercase();
    !["savepoint", "release", "rollback"]
        .iter()
        .any(|word| sql.contains(word))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode};

    use super::super::{contended_pool, hold_write_lock};
    use super::*;

    // The lock stays held, so only the dropped `begin` can have freed its connection.
    #[test]
    fn sqlite_a_begin_dropped_while_waiting_for_the_write_lock_frees_its_connection() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let options = SqliteConnectOptions::new()
                .filename(dir.path().join("lock.db"))
                .create_if_missing(true)
                .journal_mode(SqliteJournalMode::Wal);
            let pool = contended_pool(options, 2).await;
            let _writer = hold_write_lock(&pool).await;

            let begin = PinnedTransaction::begin(&pool, ForeignKeys::Enforced);
            let dropped = tokio::time::timeout(Duration::from_millis(50), begin).await;
            assert!(dropped.is_err(), "begin waits for the lock");

            let freed = tokio::time::timeout(Duration::from_secs(1), pool.acquire()).await;
            assert!(
                freed.is_ok(),
                "the dropped begin still holds its connection"
            );
        });
    }
}
