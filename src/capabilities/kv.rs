//! `lur.kv` — string keys, raw-byte values in the backend's internal `lur_kv`
//! table. Atomic ops rely on the backend's own atomicity.
//!
//! ## Design notes
//!
//! **Value model and expiry**
//! - The value model is defined at the seam (opaque bytes vs integer counter). Don't
//!   harmonize it by changing the SQLite schema; a future SQLite→Postgres migration should
//!   read through one `Backend` and write through the other, not copy tables.
//! - Expiry is a per-key absolute `expires_at`, not a TTL the database enforces. `now` comes
//!   from Rust so both backends agree and a skewed Postgres clock cannot change results;
//!   every op filters on it (lazy expiry) and deletion is housekeeping (on open, then hourly
//!   on writes), the same "TTL lags, filter on read" shape as Postgres/DynamoDB.
//! - The unit is `ttl_ms` because Redis `EX` is seconds and a bare `60` would silently mean
//!   60 ms; `ttl_ms <= 0` raises rather than meaning "now" or "never".
//!
//! **TTL semantics follow Redis where it has an answer**
//! - `set` without `ttl_ms` clears the expiry (like `SET`; `KEEPTTL` is opt-in there).
//! - `incr` keeps the expiry, as Redis `INCR` does. Its `ttl_ms` applies only if the key has
//!   no expiry (Redis `EXPIRE NX`), folded into the same statement because the usual
//!   `INCR`-then-`EXPIRE` pair leaks a counter that never expires if the second call is lost.
//!   So a rate limit is a fixed window (opened by the first hit, not extended by later ones);
//!   `renew_ttl = true` is the idle-timeout variant.
//! - `cas`/`update` keep the existing expiry. Redis has no equivalent, but clearing it would
//!   turn a rate-limit window or a session with an absolute lifetime into a permanent key.
//! - Rejected: always-refresh as the `incr` default (a client that keeps retrying is never
//!   released), a separate `window_ms`/`nx` knob, and a `kv.hit` rate-limit helper for now
//!   (the `incr` form reads better; revisit).
//! - Sharp edge: forgetting `ttl_ms` on `incr` leaves a counter that never resets until a
//!   later `incr` supplies one (it is added then, so old counters heal).
//!
//! **Counters stay integers.** `incr`/`decr` raise when the result would leave the `i64` range,
//! and write nothing. The check is inside the one atomic statement, so concurrent calls cannot
//! together push the counter past the end. `SQLite` does not fail on an integer overflow; it
//! stores the sum as a `REAL`, so the statement admits only values that leave room for the
//! step. Postgres `BIGINT` addition raises by itself. Rejected: reading the value first (a race,
//! or a transaction on every call) and saturating at the end (the caller could not tell a
//! counter at its limit from one that stopped counting).
//!
//! **`kv.ttl` returns `ms, exists`** rather than one three-state value: `nil, false` absent,
//! `nil, true` no expiry, `ms, true` expiring. One-value callers get a number or `nil` (safe
//! in arithmetic); Redis's `-1`/`-2` would make `ttl < 1000` true for a missing key.
//!
//! **Limit**: a `lur.db` write inside a `kv.update` transform blocks on the lock; on Postgres
//! it hangs unless `--timeout` is set. On a `:memory:` database a `lur.db` read waits too, and
//! fails with `database is locked` after about 5 s.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use std::future::Future;

use mlua::{Error, FromLuaMulti, Function, IntoLuaMulti, Lua, MaybeSend, Table, Value};

use crate::async_call;
use crate::capabilities::argcheck;
use crate::capabilities::storage::{Shared, Ttl};
use crate::runtime::RunError;

/// Set while this VM runs a `kv.update` transform, so a nested `lur.kv` call
/// errors instead of blocking on the transaction's write lock. Per VM, not
/// per thread: server VMs share worker threads and resume on any of them.
type InUpdate = Arc<AtomicBool>;

fn reject_kv_reentry(in_update: &AtomicBool, fname: &str) -> mlua::Result<()> {
    if in_update.load(Ordering::Relaxed) {
        return Err(Error::runtime(format!(
            "{fname}: cannot re-enter lur.kv from inside update()"
        )));
    }
    Ok(())
}

/// Sets the flag, restoring the prior value on drop — including
/// cancellation, so the flag can't stay stuck on a pooled VM.
struct KvUpdateGuard {
    flag: InUpdate,
    prev: bool,
}

impl KvUpdateGuard {
    fn enter(flag: InUpdate) -> Self {
        let prev = flag.swap(true, Ordering::Relaxed);
        KvUpdateGuard { flag, prev }
    }
}

impl Drop for KvUpdateGuard {
    fn drop(&mut self) {
        self.flag.store(self.prev, Ordering::Relaxed);
    }
}

/// `opts.ttl_ms`: a positive whole number of milliseconds. Zero and negative
/// values raise rather than silently meaning "expire now" or "never".
pub(crate) fn ttl_ms_opt(opts: &Table, fname: &str) -> mlua::Result<Option<i64>> {
    let bad = || Error::runtime(format!("{fname}.ttl_ms must be a positive integer"));
    let ms = match opts.get::<Value>("ttl_ms")? {
        Value::Nil => return Ok(None),
        Value::Integer(i) => i,
        Value::Number(f) => argcheck::whole_f64_to_i64(f).ok_or_else(bad)?,
        _ => return Err(bad()),
    };
    if ms <= 0 {
        return Err(bad());
    }
    Ok(Some(ms))
}

fn ttl_opt(opts: Option<&Table>, fname: &str) -> mlua::Result<Option<i64>> {
    opts.map_or(Ok(None), |t| ttl_ms_opt(t, fname))
}

/// `incr`/`decr` options: `ttl_ms`, plus `renew_ttl` (which needs it).
fn counter_ttl(opts: Option<&Table>, fname: &str) -> mlua::Result<Option<Ttl>> {
    let Some(opts) = opts else { return Ok(None) };
    let ms = ttl_ms_opt(opts, &format!("{fname}: opts"))?;
    let renew = match opts.get::<Value>("renew_ttl")? {
        Value::Nil => false,
        Value::Boolean(b) => b,
        _ => {
            return Err(Error::runtime(format!(
                "{fname}: opts.renew_ttl must be a boolean"
            )));
        }
    };
    match (ms, renew) {
        (Some(ms), renew) => Ok(Some(Ttl { ms, renew })),
        (None, true) => Err(Error::runtime(format!(
            "{fname}: opts.renew_ttl requires opts.ttl_ms"
        ))),
        (None, false) => Ok(None),
    }
}

/// What every `lur.kv` function needs: the lazily opened backend and this
/// VM's re-entry flag.
#[derive(Clone)]
struct KvEnv {
    shared: Shared,
    in_update: InUpdate,
}

pub(crate) fn install(lua: &Lua, lur: &Table, shared: &Shared) -> Result<(), RunError> {
    let kv = build(lua, shared)?;
    lur.set("kv", kv).map_err(RunError::from)
}

fn build(lua: &Lua, shared: &Shared) -> mlua::Result<Table> {
    let env = KvEnv {
        shared: shared.clone(),
        in_update: InUpdate::default(),
    };
    let kv = lua.create_table()?;
    kv.set("get", get_fn(lua, &env)?)?;
    kv.set("set", set_fn(lua, &env)?)?;
    kv.set("delete", delete_fn(lua, &env)?)?;
    kv.set("add", add_fn(lua, &env)?)?;
    kv.set("cas", cas_fn(lua, &env)?)?;
    kv.set("incr", incr_fn(lua, &env)?)?;
    kv.set("decr", decr_fn(lua, &env)?)?;
    kv.set("update", update_fn(lua, &env)?)?;
    kv.set("expire", expire_fn(lua, &env)?)?;
    kv.set("ttl", ttl_fn(lua, &env)?)?;
    Ok(kv)
}

/// Builds one `lur.kv` function. The re-entry check runs before `body` so it
/// precedes argument validation and opening the backend.
fn kv_fn<A, R, F, Fut>(
    lua: &Lua,
    env: &KvEnv,
    fname: &'static str,
    body: F,
) -> mlua::Result<Function>
where
    A: FromLuaMulti + 'static,
    R: IntoLuaMulti + 'static,
    F: Fn(Lua, KvEnv, A) -> Fut + MaybeSend + 'static,
    Fut: Future<Output = mlua::Result<R>> + MaybeSend + 'static,
{
    let env = env.clone();
    lua.create_async_function(move |lua, args: A| {
        let env = env.clone();
        let run = reject_kv_reentry(&env.in_update, fname).map(|()| body(lua, env, args));
        async move { run?.await }
    })
}

fn get_fn(lua: &Lua, env: &KvEnv) -> mlua::Result<Function> {
    kv_fn(lua, env, "lur.kv.get", |lua, env, key: String| async move {
        env.shared.ensure().await?.kv_get(&lua, key).await
    })
}

fn set_fn(lua: &Lua, env: &KvEnv) -> mlua::Result<Function> {
    kv_fn(
        lua,
        env,
        "lur.kv.set",
        |_, env, (key, value, opts): (String, mlua::LuaString, Option<Table>)| async move {
            let ttl_ms = ttl_opt(opts.as_ref(), "lur.kv.set: opts")?;
            let backend = env.shared.ensure().await?;
            backend.kv_set(key, value.as_bytes().to_vec(), ttl_ms).await
        },
    )
}

fn delete_fn(lua: &Lua, env: &KvEnv) -> mlua::Result<Function> {
    kv_fn(
        lua,
        env,
        "lur.kv.delete",
        |_, env, key: String| async move { env.shared.ensure().await?.kv_delete(key).await },
    )
}

fn add_fn(lua: &Lua, env: &KvEnv) -> mlua::Result<Function> {
    kv_fn(
        lua,
        env,
        "lur.kv.add",
        |_, env, (key, value, opts): (String, mlua::LuaString, Option<Table>)| async move {
            let ttl_ms = ttl_opt(opts.as_ref(), "lur.kv.add: opts")?;
            let backend = env.shared.ensure().await?;
            backend.kv_add(key, value.as_bytes().to_vec(), ttl_ms).await
        },
    )
}

type CasArgs = (
    String,
    Option<mlua::LuaString>,
    Option<mlua::LuaString>,
    Option<Table>,
);

fn cas_fn(lua: &Lua, env: &KvEnv) -> mlua::Result<Function> {
    kv_fn(
        lua,
        env,
        "lur.kv.cas",
        |_, env, (key, expected, new, opts): CasArgs| async move {
            let ttl_ms = ttl_opt(opts.as_ref(), "lur.kv.cas: opts")?;
            let backend = env.shared.ensure().await?;
            let expected = expected.map(|s| s.as_bytes().to_vec());
            let new = new.map(|s| s.as_bytes().to_vec());
            backend.kv_cas(key, expected, new, ttl_ms).await
        },
    )
}

fn incr_fn(lua: &Lua, env: &KvEnv) -> mlua::Result<Function> {
    kv_fn(
        lua,
        env,
        "lur.kv.incr",
        |_, env, (key, n, opts): (String, Value, Option<Table>)| async move {
            let n = argcheck::integer_arg(n, "lur.kv.incr", 2)?;
            let ttl = counter_ttl(opts.as_ref(), "lur.kv.incr")?;
            let backend = env.shared.ensure().await?;
            backend
                .kv_incr("lur.kv.incr", key, n.unwrap_or(1), ttl)
                .await
        },
    )
}

fn decr_fn(lua: &Lua, env: &KvEnv) -> mlua::Result<Function> {
    kv_fn(
        lua,
        env,
        "lur.kv.decr",
        |_, env, (key, n, opts): (String, Value, Option<Table>)| async move {
            let n = argcheck::integer_arg(n, "lur.kv.decr", 2)?;
            let delta = n.unwrap_or(1).checked_neg().ok_or_else(|| {
                Error::runtime(format!(
                    "lur.kv.decr: step for counter {key:?} would overflow the 64-bit integer range"
                ))
            })?;
            let ttl = counter_ttl(opts.as_ref(), "lur.kv.decr")?;
            let backend = env.shared.ensure().await?;
            backend.kv_incr("lur.kv.decr", key, delta, ttl).await
        },
    )
}

fn update_fn(lua: &Lua, env: &KvEnv) -> mlua::Result<Function> {
    kv_fn(
        lua,
        env,
        "lur.kv.update",
        |lua, env, (key, func, opts): (String, Function, Option<Table>)| async move {
            let ttl_ms = ttl_opt(opts.as_ref(), "lur.kv.update: opts")?;
            let backend = env.shared.ensure().await?;
            // Guard only the transform, not the tx's own I/O, so sibling
            // lur.async kv calls aren't rejected as re-entry.
            let in_update = env.in_update.clone();
            let wrapped = lua.create_async_function(move |lua, cur: Value| {
                let func = func.clone();
                let in_update = in_update.clone();
                async move {
                    let _guard = KvUpdateGuard::enter(in_update);
                    async_call::call::<Value>(&lua, &func, cur).await
                }
            })?;
            backend.kv_update(&lua, key, wrapped, ttl_ms).await
        },
    )
}

fn expire_fn(lua: &Lua, env: &KvEnv) -> mlua::Result<Function> {
    kv_fn(
        lua,
        env,
        "lur.kv.expire",
        |_, env, (key, ms): (String, Value)| async move {
            let ms = argcheck::integer_arg(ms, "lur.kv.expire", 2)?
                .filter(|ms| *ms > 0)
                .ok_or_else(|| {
                    Error::runtime("lur.kv.expire: argument #2 must be a positive integer (ms)")
                })?;
            env.shared.ensure().await?.kv_expire(key, ms).await
        },
    )
}

/// `ms, exists`: `nil, false` absent · `nil, true` no expiry · `n, true` expiring.
fn ttl_fn(lua: &Lua, env: &KvEnv) -> mlua::Result<Function> {
    kv_fn(lua, env, "lur.kv.ttl", |_, env, key: String| async move {
        Ok(match env.shared.ensure().await?.kv_ttl(key).await? {
            None => (None, false),
            Some(left) => (left, true),
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn kv_update_guard_restores_flag_on_cancellation() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let flag = InUpdate::default();
            let parked = async {
                let _guard = KvUpdateGuard::enter(flag.clone());
                assert!(flag.load(Ordering::Relaxed), "flag set inside guard");
                std::future::pending::<()>().await;
            };
            // Polls once (entering the guard), then drops it mid-await.
            let _ = tokio::time::timeout(Duration::ZERO, parked).await;
            assert!(
                !flag.load(Ordering::Relaxed),
                "flag must be restored after the guarded future is cancelled"
            );
        });
    }

    #[test]
    #[allow(clippy::disallowed_methods)] // No memory cap here.
    fn parked_transform_does_not_block_another_vm_on_the_same_thread() {
        // Server VMs share tokio worker threads; one VM's transform parked on
        // an await must not make another VM's kv calls look like re-entry.
        let dir = tempfile::tempdir().unwrap();
        let config = crate::runtime::RuntimeConfig {
            db_path: Some(dir.path().join("kv.db")),
            ..Default::default()
        };
        let (a, _) = crate::runtime::build_lua(&config, None).unwrap();
        let (b, _) = crate::runtime::build_lua(&config, None).unwrap();
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let updating = a
                .load("lur.kv.update('a', function(_) lur.async.sleep(200); return '1' end)")
                .exec_async();
            let reading = b
                .load("lur.async.sleep(50); lur.kv.set('b', '2'); return lur.kv.get('b')")
                .eval_async::<String>();
            let (updated, read) = tokio::join!(updating, reading);
            updated.expect("update succeeds");
            assert_eq!(read.expect("other VM's kv calls succeed"), "2");
        });
    }
}
