//! What the authorizer and the pool know about one connection.

use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};

use sqlx::sqlite::SqliteConnection;

#[derive(Default)]
pub(super) struct Session {
    /// `lur` is running a transaction statement of its own.
    running_control: AtomicBool,
    /// A `lur` transaction is open, so savepoints are allowed.
    in_transaction: AtomicBool,
    /// Settings or temporary objects that a later call must not see.
    altered: AtomicBool,
    /// A call was dropped mid-statement: stop working and commit nothing (see `cancel`).
    abandoned: AtomicBool,
}

impl Session {
    /// Run a transaction statement, which only this may do.
    pub(super) async fn run_control(
        &self,
        conn: &mut SqliteConnection,
        sql: &'static str,
    ) -> sqlx::Result<()> {
        self.running_control.store(true, Ordering::SeqCst);
        // `raw_sql` is never cached, so the authorizer is asked every time.
        let outcome = sqlx::raw_sql(sql).execute(conn).await;
        // Not reached on cancellation: the flag then keeps the connection out of the pool.
        self.running_control.store(false, Ordering::SeqCst);
        outcome.map(drop)
    }

    pub(super) fn is_running_control(&self) -> bool {
        self.running_control.load(Ordering::SeqCst)
    }

    pub(super) fn enter_transaction(&self) {
        self.in_transaction.store(true, Ordering::SeqCst);
    }

    pub(super) fn leave_transaction(&self) {
        self.in_transaction.store(false, Ordering::SeqCst);
    }

    pub(super) fn is_in_transaction(&self) -> bool {
        self.in_transaction.load(Ordering::SeqCst)
    }

    pub(super) fn mark_altered(&self) {
        self.altered.store(true, Ordering::SeqCst);
    }

    /// Await a statement. Dropping this first abandons the connection.
    pub(super) async fn watch<F: Future>(&self, statement: F) -> F::Output {
        let mut guard = AbandonOnDrop(Some(self));
        let output = statement.await;
        guard.0 = None;
        output
    }

    pub(super) fn abandon(&self) {
        self.abandoned.store(true, Ordering::SeqCst);
    }

    /// Let the connection work again. Only for when its worker has nothing left to run.
    pub(super) fn reclaim(&self) {
        self.abandoned.store(false, Ordering::SeqCst);
    }

    pub(super) fn is_abandoned(&self) -> bool {
        self.abandoned.load(Ordering::SeqCst)
    }

    /// Whether nothing is left on the connection that a later call would notice.
    pub(super) fn is_clean(&self) -> bool {
        [&self.running_control, &self.in_transaction, &self.altered]
            .iter()
            .all(|flag| !flag.load(Ordering::SeqCst))
    }
}

/// Abandons its session on drop, unless emptied first.
struct AbandonOnDrop<'a>(Option<&'a Session>);

impl Drop for AbandonOnDrop<'_> {
    fn drop(&mut self) {
        if let Some(session) = self.0 {
            session.abandon();
        }
    }
}
