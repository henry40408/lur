//! `lur.db` — Lua wiring over `storage::Backend` (`SQLite` or Postgres).
//!
//! ## Design notes
//!
//! - **`db.tx` takes the write lock on SQLite even when read-only** (`BEGIN IMMEDIATE`) —
//!   deliberate.

use mlua::{Error, Function, Lua, MultiValue, Table, Value, Variadic};
use std::sync::{Arc, Weak};

use crate::async_call;
pub use crate::capabilities::storage::MemoryDb;
use crate::capabilities::storage::{ForeignKeys, Shared, StorageConfig};
use crate::capabilities::validate::opts_of;
use crate::runtime::RunError;

/// Install `lur.db`. Returns the shared backend handle so `kv::install` reuses it.
pub(crate) fn install(lua: &Lua, lur: &Table, storage: StorageConfig) -> Result<Shared, RunError> {
    let shared = Shared::new(storage);
    let db = lua.create_table()?;

    {
        let shared = shared.clone();
        let exec =
            lua.create_async_function(move |lua, (sql, params): (String, Variadic<Value>)| {
                let shared = shared.clone();
                async move {
                    let backend = shared.ensure().await?;
                    let res = backend
                        .exec(&lua, sql, params.into_iter().collect())
                        .await?;
                    let t = lua.create_table()?;
                    t.set("rows_affected", res.rows_affected)?;
                    t.set("last_insert_id", res.last_insert_id)?;
                    Ok(t)
                }
            })?;
        db.set("exec", exec)?;
    }
    {
        let shared = shared.clone();
        let query =
            lua.create_async_function(move |lua, (sql, params): (String, Variadic<Value>)| {
                let shared = shared.clone();
                async move {
                    let backend = shared.ensure().await?;
                    backend.query(&lua, sql, params.into_iter().collect()).await
                }
            })?;
        db.set("query", query)?;
    }
    {
        let shared = shared.clone();
        let tx = lua.create_async_function(move |lua, (func, opts): (Function, Value)| {
            let shared = shared.clone();
            async move {
                let foreign_keys = foreign_keys_opt(opts)?;
                run_tx(lua, &shared, TxCall { func, foreign_keys }).await
            }
        })?;
        db.set("tx", tx)?;
    }

    lur.set("db", db)?;
    Ok(shared)
}

/// What one `db.tx` call asked for.
struct TxCall {
    func: Function,
    foreign_keys: Option<ForeignKeys>,
}

/// `opts` of `db.tx`. An unknown key is an error: a misspelt `foreign_keys` would otherwise
/// leave `ON DELETE` actions running.
fn foreign_keys_opt(opts: Value) -> mlua::Result<Option<ForeignKeys>> {
    let Some(opts) = opts_of(opts, "lur.db.tx", 2, &["foreign_keys"])? else {
        return Ok(None);
    };
    match opts.raw_get("foreign_keys")? {
        Value::Nil => Ok(None),
        Value::Boolean(true) => Ok(Some(ForeignKeys::Enforced)),
        Value::Boolean(false) => Ok(Some(ForeignKeys::CheckedAtCommit)),
        other => Err(Error::runtime(format!(
            "lur.db.tx: opts.foreign_keys must be boolean, got {}",
            other.type_name()
        ))),
    }
}

/// Run `func(tx)`, committing on return and rolling back on error.
///
/// The `tx` closures hold only `Weak` refs, so on cancellation the sole strong
/// ref drops with this frame and rolls back now, not at Luau GC.
async fn run_tx(lua: Lua, shared: &Shared, call: TxCall) -> mlua::Result<()> {
    let TxCall { func, foreign_keys } = call;
    let backend = shared.ensure().await?;
    let tx = Arc::new(backend.begin(foreign_keys).await?);

    let handle = lua.create_table()?;
    {
        let tx: Weak<crate::capabilities::storage::Transaction> = Arc::downgrade(&tx);
        let exec =
            lua.create_async_function(move |lua, (sql, params): (String, Variadic<Value>)| {
                let tx = tx.clone();
                async move {
                    let tx = tx.upgrade().ok_or_else(|| {
                        Error::runtime(
                            "lur.db.tx: transaction handle used after the transaction ended",
                        )
                    })?;
                    let res = tx.exec(&lua, sql, params.into_iter().collect()).await?;
                    let t = lua.create_table()?;
                    t.set("rows_affected", res.rows_affected)?;
                    t.set("last_insert_id", res.last_insert_id)?;
                    Ok(t)
                }
            })?;
        handle.set("exec", exec)?;
    }
    {
        let tx: Weak<crate::capabilities::storage::Transaction> = Arc::downgrade(&tx);
        let query =
            lua.create_async_function(move |lua, (sql, params): (String, Variadic<Value>)| {
                let tx = tx.clone();
                async move {
                    let tx = tx.upgrade().ok_or_else(|| {
                        Error::runtime(
                            "lur.db.tx: transaction handle used after the transaction ended",
                        )
                    })?;
                    tx.query(&lua, sql, params.into_iter().collect()).await
                }
            })?;
        handle.set("query", query)?;
    }

    match async_call::call::<MultiValue>(&lua, &func, handle).await {
        Ok(_) => tx.commit().await,
        Err(e) => {
            tx.rollback().await;
            Err(e)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capabilities::storage::{Shared, sqlite_max1_backend};
    use std::sync::Arc;
    use std::time::Duration;
    use tokio::sync::Notify;

    // Cancelling db.tx rolls back immediately, not at GC (see `run_tx`).
    #[test]
    fn db_tx_cancellation_rolls_back_synchronously() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let backend = sqlite_max1_backend(dir.path()).await;
            let shared = Shared::from_backend(backend.clone());
            let lua = Lua::new();

            // func(tx): insert a row, signal entry, then park forever.
            let entered = Arc::new(Notify::new());
            let entered2 = entered.clone();
            let func = lua
                .create_async_function(move |lua, handle: Table| {
                    let entered2 = entered2.clone();
                    async move {
                        let exec: Function = handle.get("exec")?;
                        let insert = "INSERT INTO lur_kv (key, value) VALUES ('k', 'v')";
                        async_call::call::<Table>(&lua, &exec, insert).await?;
                        entered2.notify_one();
                        std::future::pending::<mlua::Result<()>>().await
                    }
                })
                .unwrap();

            let call = TxCall {
                func,
                foreign_keys: None,
            };
            let mut fut = Box::pin(run_tx(lua.clone(), &shared, call));
            tokio::select! {
                _ = &mut fut => panic!("run_tx should park in the transform"),
                () = entered.notified() => {}
            }
            drop(fut); // cancel mid-transform → strong Arc drops → rollback fires

            // Bounded so a regression fails fast instead of waiting out acquire.
            let begin = backend.begin(None);
            let tx2 = tokio::time::timeout(Duration::from_secs(5), begin)
                .await
                .expect("second begin must not hang: the connection must be released")
                .expect("second begin must succeed after the cancelled tx rolled back");
            let rows = tx2
                .query(
                    &lua,
                    "SELECT value FROM lur_kv WHERE key = 'k'".to_string(),
                    vec![],
                )
                .await
                .unwrap();
            assert_eq!(
                rows.raw_len(),
                0,
                "row from the cancelled db.tx must be rolled back"
            );
            tx2.rollback().await;
        });
    }
}
