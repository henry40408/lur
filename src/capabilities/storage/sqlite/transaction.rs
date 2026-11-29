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
        if foreign_keys == ForeignKeys::CheckedAtCommit {
            // Marked first: however this call ends, the pool must not hand the connection on.
            session.mark_altered();
            // `SQLite` takes this only outside a transaction.
            sqlx::raw_sql("PRAGMA foreign_keys = OFF")
                .execute(&mut *conn)
                .await?;
        }
        session.run_control(&mut conn, "BEGIN IMMEDIATE").await?;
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
