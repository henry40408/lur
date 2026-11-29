//! A transaction on a connection pinned until it ends. Script SQL cannot issue transaction
//! statements (see `lockdown`), so only this code begins and ends one.
//!
//! Dropping a `PinnedTransaction` that has not ended (cancellation, a failed `COMMIT`) returns
//! its connection mid-transaction; the pool then discards it, which rolls back.

use std::ops::{Deref, DerefMut};
use std::sync::Arc;

use sqlx::Sqlite;
use sqlx::pool::PoolConnection;
use sqlx::sqlite::{SqliteConnection, SqlitePool};

use super::lockdown;
use super::session::Session;

pub(super) struct PinnedTransaction {
    conn: PoolConnection<Sqlite>,
    session: Arc<Session>,
}

impl PinnedTransaction {
    /// `BEGIN IMMEDIATE`: take the write lock up front.
    pub(super) async fn begin(pool: &SqlitePool) -> sqlx::Result<Self> {
        let mut conn = pool.acquire().await?;
        let session = lockdown::session(&mut conn).await?;
        session.run_control(&mut conn, "BEGIN IMMEDIATE").await?;
        session.enter_transaction();
        Ok(Self { conn, session })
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

    /// Hand back the connection once no transaction is open on it.
    pub(super) fn leave(self) {
        self.session.leave_transaction();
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

/// Whether a script statement run inside a transaction may stay in the statement cache. The
/// authorizer is asked only when a statement is compiled, so a cached savepoint statement
/// would later run outside a transaction unchecked. Each kind contains one of these words.
pub(super) fn may_be_cached(sql: &str) -> bool {
    let sql = sql.to_ascii_lowercase();
    !["savepoint", "release", "rollback"]
        .iter()
        .any(|word| sql.contains(word))
}
