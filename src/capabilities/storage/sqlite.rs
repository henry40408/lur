//! `SQLite` storage backend: pool, SQL, `?` binding, row→Lua mapping, busy retry. What
//! script SQL is refused lives in `lockdown`, the transactions `lur` runs in `transaction`,
//! stopping the statements of dropped calls in `cancel`, the wait for a lock that a dropped call
//! gives up in `busy`, the in-memory database in `memory`.
//!
//! ## Design notes
//!
//! - **SQLite retry** wraps only lock acquisition and single statements; re-running a
//!   transaction body was rejected (duplicated side effects).
//! - **A rolled-back transaction is detected, not prevented**: conflict clauses, `RAISE` and a
//!   full disk end it from inside SQLite. `db.tx` asks only after a failed statement, to spare
//!   the success path a round trip to the connection's worker thread. A cancelled statement
//!   ends it without asking (see `cancel`).

mod busy;
mod cancel;
mod lockdown;
mod memory;
mod session;
mod sqlx_defects;
mod transaction;

use std::future::Future;
use std::path::Path;
use std::time::Duration;

use mlua::{Error, Function, Lua, Table, Value};
use sqlx::sqlite::{
    SqliteArguments, SqliteConnectOptions, SqliteConnection, SqliteJournalMode, SqlitePool,
    SqlitePoolOptions, SqliteRow,
};
use sqlx::{Column, Row, TypeInfo, ValueRef};

use super::{
    ForeignKeys, IncrRefusal, PurgeClock, Ttl, counter_range_for_step, expiry_at, incr_count,
    now_ms,
};
use crate::async_call;
use crate::capabilities::null;
pub use memory::MemoryDb;
pub(crate) use memory::{Spelling, spelling};
use transaction::PinnedTransaction;

/// A dynamically-bound `SQLite` query.
pub(crate) type Query<'q> = sqlx::query::Query<'q, sqlx::Sqlite, SqliteArguments>;

/// Retries on write-lock contention, on top of the first try.
const MAX_BUSY_RETRIES: u32 = 4;

/// How long a connection waits for a lock before it reports `database is locked`.
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// `SQLITE_BUSY`/`SQLITE_LOCKED` (codes 5/6); extended variants match by message.
fn is_busy(e: &sqlx::Error) -> bool {
    if let Some(db) = e.as_database_error() {
        let code = db.code();
        let code = code.as_deref().unwrap_or("");
        return code == "5"
            || code == "6"
            || db.message().contains("database is locked")
            || db.message().contains("database table is locked");
    }
    false
}

/// Full-jitter backoff: uniform in `[0, min(200 ms, 5 ms·2^attempt))`.
fn jitter_delay(attempt: u32) -> std::time::Duration {
    const BASE_MS: u64 = 5;
    const CAP_MS: u64 = 200;
    // Bound the shift; 5·2^6 already exceeds the cap.
    let ceil = (BASE_MS << attempt.min(6)).clamp(1, CAP_MS);
    let mut buf = [0u8; 8];
    getrandom::fill(&mut buf).expect("OS CSPRNG unavailable");
    let ms = u64::from_le_bytes(buf) % ceil;
    std::time::Duration::from_millis(ms)
}

/// Run `op`, retrying busy errors with jittered backoff. `op` must rebuild its
/// query on each call and have no side effects outside `SQLite`.
pub(crate) async fn retry_busy<T, F, Fut>(mut op: F) -> sqlx::Result<T>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = sqlx::Result<T>>,
{
    let mut attempt = 0u32;
    loop {
        match op().await {
            Ok(v) => return Ok(v),
            Err(e) if is_busy(&e) && attempt < MAX_BUSY_RETRIES => {
                tokio::time::sleep(jitter_delay(attempt)).await;
                attempt += 1;
            }
            Err(e) => return Err(e),
        }
    }
}

/// Convert a result row to a Lua table keyed by column name.
pub(crate) fn read_row(lua: &Lua, row: &SqliteRow) -> mlua::Result<Table> {
    let t = lua.create_table()?;
    for col in row.columns() {
        let i = col.ordinal();
        let raw = row
            .try_get_raw(i)
            .map_err(|e| Error::runtime(format!("lur.db: {e}")))?;
        let value = if raw.is_null() {
            null::value(lua)?
        } else {
            match raw.type_info().name() {
                "INTEGER" => Value::Integer(get::<i64>(row, i)?),
                "REAL" => Value::Number(get::<f64>(row, i)?),
                // TEXT and BLOB both come back as raw bytes.
                _ => Value::String(lua.create_string(get::<Vec<u8>>(row, i)?)?),
            }
        };
        t.set(col.name(), value)?;
    }
    Ok(t)
}

fn get<'r, T>(row: &'r SqliteRow, i: usize) -> mlua::Result<T>
where
    T: sqlx::Decode<'r, sqlx::Sqlite> + sqlx::Type<sqlx::Sqlite>,
{
    row.try_get::<T, usize>(i)
        .map_err(|e| Error::runtime(format!("lur.db: decoding column {i}: {e}")))
}

/// Open the WAL-mode pool of a database file.
pub(crate) async fn open_pool(path: &Path) -> sqlx::Result<SqlitePool> {
    open_pool_with(
        SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal),
    )
    .await
}

/// Open the pool for `opts` and ensure the internal `lur_kv` table.
///
/// Both layers are needed: `busy_timeout` (5 s) waits out ordinary write-lock
/// contention; `retry_busy` covers locks `SQLite` fails fast on (the WAL-mode
/// switch on a fresh connection, lock upgrades). Don't lower `busy_timeout`:
/// `retry_busy` sleeps < 75 ms in total, so 200 ms surfaced `database is
/// locked` under load.
async fn open_pool_with(opts: SqliteConnectOptions) -> sqlx::Result<SqlitePool> {
    let opts = opts.busy_timeout(BUSY_TIMEOUT);
    let pool = retry_busy(|| {
        let opts = opts.clone();
        async move { restricted_pool_options().connect_with(opts).await }
    })
    .await?;
    retry_busy(|| ensure_kv_schema(&pool)).await?;
    retry_busy(|| purge_expired(&pool, now_ms())).await?;
    Ok(pool)
}

/// Pool options that restrict every connection, including those opened later, and drop
/// one that a call has left changed.
fn restricted_pool_options() -> SqlitePoolOptions {
    SqlitePoolOptions::new()
        .after_connect(|conn, _| Box::pin(prepare_connection(conn)))
        .after_release(|conn, _| Box::pin(lockdown::is_reusable(conn)))
        // Calls begin with a round trip of their own, asking for the session, so a ping would
        // only add cost. One on a dead connection fails rather than getting a replacement.
        .test_before_acquire(false)
}

async fn prepare_connection(conn: &mut SqliteConnection) -> sqlx::Result<()> {
    lockdown::apply(conn).await?;
    cancel::install(conn).await?;
    busy::install(conn).await
}

/// Create `lur_kv`, adding `expires_at` to tables that predate TTLs.
async fn ensure_kv_schema(pool: &SqlitePool) -> sqlx::Result<()> {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS lur_kv \
         (key TEXT PRIMARY KEY, value BLOB, expires_at INTEGER)",
    )
    .execute(pool)
    .await?;
    let has_expiry: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM pragma_table_info('lur_kv') WHERE name = 'expires_at'",
    )
    .fetch_one(pool)
    .await?;
    if has_expiry == 0 {
        // SQLite has no ADD COLUMN IF NOT EXISTS: tolerate losing the race to
        // another process opening the same file.
        match sqlx::query("ALTER TABLE lur_kv ADD COLUMN expires_at INTEGER")
            .execute(pool)
            .await
        {
            Err(e) if !e.to_string().contains("duplicate column") => return Err(e),
            _ => {}
        }
    }
    sqlx::query("CREATE INDEX IF NOT EXISTS lur_kv_expires_at ON lur_kv (expires_at)")
        .execute(pool)
        .await?;
    Ok(())
}

async fn purge_expired(pool: &SqlitePool, now: i64) -> sqlx::Result<()> {
    // Straight on the pool, so that once sent, `lur`'s own sweep finishes even if the write
    // that started it is cancelled.
    sqlx::query("DELETE FROM lur_kv WHERE expires_at IS NOT NULL AND expires_at <= ?")
        .bind(now)
        .execute(pool)
        .await?;
    Ok(())
}

/// Bind each Lua value as a positional parameter.
pub(crate) fn bind_all<'q>(mut q: Query<'q>, params: &[Value]) -> mlua::Result<Query<'q>> {
    for v in params {
        q = bind_one(q, v)?;
    }
    Ok(q)
}

fn bind_one<'q>(q: Query<'q>, v: &Value) -> mlua::Result<Query<'q>> {
    Ok(match v {
        Value::Nil => q.bind(None::<i64>),
        Value::UserData(_) if null::is_null(v) => q.bind(None::<i64>),
        Value::Boolean(b) => q.bind(*b as i64),
        Value::Integer(i) => q.bind(*i),
        Value::Number(n) => {
            if n.fract() == 0.0 && *n >= i64::MIN as f64 && *n < i64::MAX as f64 {
                q.bind(*n as i64)
            } else {
                q.bind(*n)
            }
        }
        Value::String(s) => {
            let bytes = s.as_bytes();
            match std::str::from_utf8(&bytes) {
                Ok(text) => q.bind(text.to_owned()),
                Err(_) => q.bind(bytes.to_vec()),
            }
        }
        other => {
            return Err(Error::runtime(format!(
                "lur.db: cannot bind a {} value (encode tables with lur.json.encode)",
                other.type_name()
            )));
        }
    })
}

/// Column 0 as bytes (`None` for NULL); INTEGER/REAL render as decimal text.
pub(crate) fn value_to_bytes(row: &sqlx::sqlite::SqliteRow) -> mlua::Result<Option<Vec<u8>>> {
    let raw = row
        .try_get_raw(0)
        .map_err(|e| Error::runtime(format!("lur.kv: {e}")))?;
    if raw.is_null() {
        return Ok(None);
    }
    let bytes: Vec<u8> = match raw.type_info().name() {
        "INTEGER" => decode::<i64>(row)?.to_string().into_bytes(),
        "REAL" => decode::<f64>(row)?.to_string().into_bytes(),
        _ => decode::<Vec<u8>>(row)?,
    };
    Ok(Some(bytes))
}

/// Decode column 0 of a single-column row, lur-voiced on failure.
pub(crate) fn decode<'r, T>(row: &'r sqlx::sqlite::SqliteRow) -> mlua::Result<T>
where
    T: sqlx::Decode<'r, sqlx::Sqlite> + sqlx::Type<sqlx::Sqlite>,
{
    row.try_get::<T, usize>(0)
        .map_err(|e| Error::runtime(format!("lur.kv: decoding value: {e}")))
}

/// `SQLite` backend; cloning clones the pool handle.
#[derive(Clone)]
pub(crate) struct SqliteBackend {
    pool: SqlitePool,
    purge: PurgeClock,
}

impl SqliteBackend {
    pub(crate) async fn open(path: &Path) -> mlua::Result<Self> {
        let pool = open_pool(path)
            .await
            .map_err(|e| Error::runtime(format!("lur.db: opening {}: {e}", path.display())))?;
        Ok(Self::with_pool(pool))
    }

    /// Open `memory`; if it is new, limit it to `limit` bytes (see [`MemoryDb::connect_options`]).
    pub(crate) async fn open_memory(memory: &MemoryDb, limit: usize) -> mlua::Result<Self> {
        let opening_failed =
            |e: sqlx::Error| Error::runtime(format!("lur.db: opening the in-memory database: {e}"));
        let options = memory
            .connect_options(limit)
            .await
            .map_err(opening_failed)?;
        let pool = open_pool_with(options).await.map_err(opening_failed)?;
        Ok(Self::with_pool(pool))
    }

    fn with_pool(pool: SqlitePool) -> Self {
        Self {
            pool,
            purge: PurgeClock::started(now_ms()),
        }
    }

    pub(crate) async fn exec(
        &self,
        _lua: &Lua,
        sql: String,
        params: Vec<Value>,
    ) -> mlua::Result<super::ExecResult> {
        sqlx_defects::refuse_sqlx_defects(&sql)?;
        // Validate binds once (non-retryable), then retry the execute.
        let _ = bind_all(sqlx::query(sqlx::AssertSqlSafe(sql.as_str())), &params)?;
        let res = retry_busy(|| async {
            let query = bind_all(sqlx::query(sqlx::AssertSqlSafe(sql.as_str())), &params)
                .expect("params validated before retry loop");
            cancel::execute(&self.pool, query).await
        })
        .await
        .map_err(|e| Error::runtime(format!("lur.db.exec: {e}")))?;
        Ok(super::ExecResult {
            rows_affected: res.rows_affected(),
            last_insert_id: res.last_insert_rowid(),
        })
    }

    pub(crate) async fn query(
        &self,
        lua: &Lua,
        sql: String,
        params: Vec<Value>,
    ) -> mlua::Result<Table> {
        sqlx_defects::refuse_sqlx_defects(&sql)?;
        let query = bind_all(sqlx::query(sqlx::AssertSqlSafe(sql.as_str())), &params)?;
        let rows = cancel::fetch_all(&self.pool, query)
            .await
            .map_err(|e| Error::runtime(format!("lur.db.query: {e}")))?;
        let out = lua.create_table()?;
        for (i, row) in rows.iter().enumerate() {
            out.raw_set(i as i64 + 1, read_row(lua, row)?)?;
        }
        Ok(out)
    }

    /// `BEGIN IMMEDIATE` on a pinned connection, retrying on busy.
    pub(crate) async fn begin(&self, foreign_keys: ForeignKeys) -> mlua::Result<SqliteTransaction> {
        let tx = retry_busy(|| PinnedTransaction::begin(&self.pool, foreign_keys))
            .await
            .map_err(|e| Error::runtime(format!("lur.db.tx: begin: {e}")))?;
        Ok(SqliteTransaction {
            slot: tokio::sync::Mutex::new(Slot::Open { tx, unseen: false }),
        })
    }

    pub(crate) async fn kv_get(&self, lua: &Lua, key: String) -> mlua::Result<Value> {
        let select = sqlx::query(
            "SELECT value FROM lur_kv WHERE key = ?1 AND (expires_at IS NULL OR expires_at > ?2)",
        )
        .bind(key)
        .bind(now_ms());
        let row = cancel::fetch_optional(&self.pool, select)
            .await
            .map_err(|e| Error::runtime(format!("lur.kv.get: {e}")))?;
        match row {
            None => Ok(Value::Nil),
            Some(r) => match value_to_bytes(&r)? {
                None => Ok(Value::Nil),
                Some(bytes) => Ok(Value::String(lua.create_string(bytes)?)),
            },
        }
    }

    /// Sweeps expired rows at most once an hour; best-effort, so errors are dropped.
    async fn maybe_purge(&self) {
        let now = now_ms();
        if self.purge.due(now) {
            let _ = retry_busy(|| purge_expired(&self.pool, now)).await;
        }
    }

    pub(crate) async fn kv_set(
        &self,
        key: String,
        value: Vec<u8>,
        ttl_ms: Option<i64>,
    ) -> mlua::Result<()> {
        let expires_at = expiry_at(now_ms(), ttl_ms);
        let upsert =
            sqlx::query("INSERT OR REPLACE INTO lur_kv (key, value, expires_at) VALUES (?, ?, ?)")
                .bind(key)
                .bind(value)
                .bind(expires_at);
        cancel::execute(&self.pool, upsert)
            .await
            .map_err(|e| Error::runtime(format!("lur.kv.set: {e}")))?;
        self.maybe_purge().await;
        Ok(())
    }

    pub(crate) async fn kv_delete(&self, key: String) -> mlua::Result<()> {
        let delete = sqlx::query("DELETE FROM lur_kv WHERE key = ?").bind(key);
        cancel::execute(&self.pool, delete)
            .await
            .map_err(|e| Error::runtime(format!("lur.kv.delete: {e}")))?;
        Ok(())
    }

    /// Insert unless a live row exists; an expired row is taken over.
    async fn insert_absent(
        &self,
        voice: &str,
        key: &str,
        value: &[u8],
        ttl_ms: Option<i64>,
    ) -> mlua::Result<bool> {
        let now = now_ms();
        let expires_at = expiry_at(now, ttl_ms);
        let res = retry_busy(|| async {
            let insert = sqlx::query(
                "INSERT INTO lur_kv (key, value, expires_at) VALUES (?1, ?2, ?3) \
                 ON CONFLICT(key) DO UPDATE SET \
                   value = excluded.value, expires_at = excluded.expires_at \
                 WHERE lur_kv.expires_at IS NOT NULL AND lur_kv.expires_at <= ?4",
            )
            .bind(key)
            .bind(value)
            .bind(expires_at)
            .bind(now);
            cancel::execute(&self.pool, insert).await
        })
        .await
        .map_err(|e| Error::runtime(format!("{voice}: {e}")))?;
        Ok(res.rows_affected() == 1)
    }

    pub(crate) async fn kv_add(
        &self,
        key: String,
        value: Vec<u8>,
        ttl_ms: Option<i64>,
    ) -> mlua::Result<bool> {
        let added = self
            .insert_absent("lur.kv.add", &key, &value, ttl_ms)
            .await?;
        self.maybe_purge().await;
        Ok(added)
    }

    /// `ttl_ms` of `None` keeps the row's existing expiry.
    pub(crate) async fn kv_cas(
        &self,
        key: String,
        expected: Option<Vec<u8>>,
        new: Option<Vec<u8>>,
        ttl_ms: Option<i64>,
    ) -> mlua::Result<bool> {
        let now = now_ms();
        let applied = match (expected, new) {
            (None, Some(v)) => self.insert_absent("lur.kv.cas", &key, &v, ttl_ms).await?,
            (None, None) => self.cas_expect_absent(key, now).await?,
            (Some(e), Some(v)) => {
                let expires_at = expiry_at(now, ttl_ms);
                self.cas_replace(&key, (e, v), expires_at, now).await?
            }
            (Some(e), None) => self.cas_delete(&key, e, now).await?,
        };
        Ok(applied)
    }

    /// `cas(key, nil, nil)`: true when the key is absent or expired.
    async fn cas_expect_absent(&self, key: String, now: i64) -> mlua::Result<bool> {
        let select = sqlx::query(
            "SELECT 1 FROM lur_kv WHERE key = ?1 \
             AND (expires_at IS NULL OR expires_at > ?2)",
        )
        .bind(key)
        .bind(now);
        let r = cancel::fetch_optional(&self.pool, select)
            .await
            .map_err(|e| Error::runtime(format!("lur.kv.cas: {e}")))?;
        Ok(r.is_none())
    }

    /// `cas(key, expected, new)`: `swap` is `(expected, new)`.
    async fn cas_replace(
        &self,
        key: &str,
        swap: (Vec<u8>, Vec<u8>),
        expires_at: Option<i64>,
        now: i64,
    ) -> mlua::Result<bool> {
        let (expected, new) = swap;
        let res = retry_busy(|| async {
            let update = sqlx::query(
                "UPDATE lur_kv SET value = ?1, expires_at = COALESCE(?2, expires_at) \
                 WHERE key = ?3 AND value = ?4 \
                 AND (expires_at IS NULL OR expires_at > ?5)",
            )
            .bind(new.clone())
            .bind(expires_at)
            .bind(key.to_owned())
            .bind(expected.clone())
            .bind(now);
            cancel::execute(&self.pool, update).await
        })
        .await
        .map_err(|e| Error::runtime(format!("lur.kv.cas: {e}")))?;
        Ok(res.rows_affected() == 1)
    }

    /// `cas(key, expected, nil)`: delete the row when it still holds `expected`.
    async fn cas_delete(&self, key: &str, expected: Vec<u8>, now: i64) -> mlua::Result<bool> {
        let res = retry_busy(|| async {
            let delete = sqlx::query(
                "DELETE FROM lur_kv WHERE key = ?1 AND value = ?2 \
                 AND (expires_at IS NULL OR expires_at > ?3)",
            )
            .bind(key.to_owned())
            .bind(expected.clone())
            .bind(now);
            cancel::execute(&self.pool, delete).await
        })
        .await
        .map_err(|e| Error::runtime(format!("lur.kv.cas: {e}")))?;
        Ok(res.rows_affected() == 1)
    }

    /// Atomic upsert-add. A live value that is not an integer, or one the step would
    /// push out of the `i64` range, yields no row and writes nothing → error (`SQLite`
    /// would store an overflowing sum as a `REAL`). An expired row restarts from
    /// `delta`. The expiry is set when the row has none (or `renew`), so a counter that
    /// predates TTLs heals itself.
    pub(crate) async fn kv_incr(
        &self,
        voice: &'static str,
        key: String,
        delta: i64,
        ttl: Option<Ttl>,
    ) -> mlua::Result<i64> {
        let now = now_ms();
        let expires_at = expiry_at(now, ttl.map(|t| t.ms));
        let renew = i64::from(ttl.is_some_and(|t| t.renew));
        let may_hold = counter_range_for_step(delta);
        let row = retry_busy(|| async {
            let upsert = sqlx::query(
                "INSERT INTO lur_kv (key, value, expires_at) VALUES (?1, ?2, ?3) \
                 ON CONFLICT(key) DO UPDATE SET \
                   value = CASE WHEN lur_kv.expires_at IS NOT NULL AND lur_kv.expires_at <= ?4 \
                                THEN excluded.value ELSE lur_kv.value + excluded.value END, \
                   expires_at = CASE \
                     WHEN lur_kv.expires_at IS NOT NULL AND lur_kv.expires_at <= ?4 \
                       THEN excluded.expires_at \
                     WHEN ?5 = 1 OR lur_kv.expires_at IS NULL \
                       THEN COALESCE(excluded.expires_at, lur_kv.expires_at) \
                     ELSE lur_kv.expires_at END \
                 WHERE (lur_kv.expires_at IS NOT NULL AND lur_kv.expires_at <= ?4) \
                    OR (typeof(lur_kv.value) = 'integer' \
                        AND lur_kv.value BETWEEN ?6 AND ?7) \
                 RETURNING value",
            )
            .bind(key.clone())
            .bind(delta)
            .bind(expires_at)
            .bind(now)
            .bind(renew)
            .bind(*may_hold.start())
            .bind(*may_hold.end());
            cancel::fetch_optional(&self.pool, upsert).await
        })
        .await
        .map_err(|e| Error::runtime(format!("{voice}: {e}")))?;
        let Some(row) = row else {
            let refusal = self.incr_refusal(voice, &key, now).await?;
            return Err(refusal.into_error(voice, &key));
        };
        let n = incr_count(&row, voice)?;
        self.maybe_purge().await;
        Ok(n)
    }

    /// Why an incr was refused: the live value of `key` is an integer (so the step
    /// would overflow it) or is not. A separate read, not part of the refused
    /// statement, so a concurrent write can make it stale; it only picks the message.
    /// `now` is the refused statement's own clock, so a row that expires between the
    /// two statements is still judged as the upsert saw it.
    async fn incr_refusal(&self, voice: &str, key: &str, now: i64) -> mlua::Result<IncrRefusal> {
        let select = sqlx::query(
            "SELECT typeof(value) FROM lur_kv WHERE key = ?1 \
             AND (expires_at IS NULL OR expires_at > ?2)",
        )
        .bind(key.to_owned())
        .bind(now);
        let row = cancel::fetch_optional(&self.pool, select)
            .await
            .map_err(|e| Error::runtime(format!("{voice}: {e}")))?;
        let Some(row) = row else {
            return Ok(IncrRefusal::NotInteger);
        };
        let stored_type: String = row
            .try_get(0)
            .map_err(|e| Error::runtime(format!("{voice}: {e}")))?;
        Ok(if stored_type == "integer" {
            IncrRefusal::Overflow
        } else {
            IncrRefusal::NotInteger
        })
    }

    pub(crate) async fn kv_expire(&self, key: String, ttl_ms: i64) -> mlua::Result<bool> {
        let now = now_ms();
        let res = retry_busy(|| async {
            let update = sqlx::query(
                "UPDATE lur_kv SET expires_at = ?1 WHERE key = ?2 \
                 AND (expires_at IS NULL OR expires_at > ?3)",
            )
            .bind(now.saturating_add(ttl_ms))
            .bind(key.clone())
            .bind(now);
            cancel::execute(&self.pool, update).await
        })
        .await
        .map_err(|e| Error::runtime(format!("lur.kv.expire: {e}")))?;
        Ok(res.rows_affected() == 1)
    }

    pub(crate) async fn kv_ttl(&self, key: String) -> mlua::Result<Option<Option<i64>>> {
        let now = now_ms();
        let select = sqlx::query(
            "SELECT expires_at FROM lur_kv WHERE key = ?1 \
             AND (expires_at IS NULL OR expires_at > ?2)",
        )
        .bind(key)
        .bind(now);
        let row = cancel::fetch_optional(&self.pool, select)
            .await
            .map_err(|e| Error::runtime(format!("lur.kv.ttl: {e}")))?;
        row.map(|r| {
            r.try_get::<Option<i64>, usize>(0)
                .map(|exp| exp.map(|e| e - now))
                .map_err(|e| Error::runtime(format!("lur.kv.ttl: {e}")))
        })
        .transpose()
    }

    /// `lur.kv.update` read-modify-write inside `BEGIN IMMEDIATE`. The result is
    /// bound as BLOB (not via `bind_one`, which would store TEXT) so it stays
    /// comparable under `lur.kv.cas`; `SQLite` never equates TEXT and BLOB.
    pub(crate) async fn kv_update(
        &self,
        lua: &Lua,
        key: String,
        func: Function,
        ttl_ms: Option<i64>,
    ) -> mlua::Result<Value> {
        let mut tx = retry_busy(|| PinnedTransaction::begin(&self.pool, ForeignKeys::Enforced))
            .await
            .map_err(|e| Error::runtime(format!("lur.kv.update: begin: {e}")))?;

        // A cancellation anywhere from here on drops `tx`; the pool then discards the
        // connection, which rolls back.
        let outcome: mlua::Result<Value> = async {
            let (cur, cur_expiry) = read_live_value(&mut tx, lua, &key).await?;
            let new = async_call::call::<Value>(lua, &func, cur).await?;
            let expires_at = expiry_at(now_ms(), ttl_ms).or(cur_expiry);
            write_updated(&mut tx, &key, &new, expires_at).await?;
            Ok(new)
        }
        .await;
        match outcome {
            Ok(new) => {
                tx.commit()
                    .await
                    .map_err(|e| Error::runtime(format!("lur.kv.update: commit: {e}")))?;
                Ok(new)
            }
            Err(e) => {
                // If this fails, the pool discards the connection instead.
                let _ = tx.rollback().await;
                Err(e)
            }
        }
    }
}

/// The live value of `key` and its expiry. An expired row reads as absent; a
/// live one keeps its expiry unless `ttl_ms` replaces it.
async fn read_live_value(
    conn: &mut SqliteConnection,
    lua: &Lua,
    key: &str,
) -> mlua::Result<(Value, Option<i64>)> {
    let row = sqlx::query(
        "SELECT value, expires_at FROM lur_kv WHERE key = ?1 \
         AND (expires_at IS NULL OR expires_at > ?2)",
    )
    .bind(key)
    .bind(now_ms())
    .fetch_optional(conn)
    .await
    .map_err(|e| Error::runtime(format!("lur.kv.update: {e}")))?;
    let Some(r) = row else {
        return Ok((Value::Nil, None));
    };
    let expiry = r
        .try_get::<Option<i64>, usize>(1)
        .map_err(|e| Error::runtime(format!("lur.kv.update: {e}")))?;
    let value = match value_to_bytes(&r)? {
        None => Value::Nil,
        Some(bytes) => Value::String(lua.create_string(bytes)?),
    };
    Ok((value, expiry))
}

/// Store `new` (a string, or nil to delete) for `key` with `expires_at`.
async fn write_updated(
    conn: &mut SqliteConnection,
    key: &str,
    new: &Value,
    expires_at: Option<i64>,
) -> mlua::Result<()> {
    match new {
        Value::Nil => {
            sqlx::query("DELETE FROM lur_kv WHERE key = ?")
                .bind(key)
                .execute(conn)
                .await
                .map_err(|e| Error::runtime(format!("lur.kv.update: {e}")))?;
        }
        Value::String(s) => {
            sqlx::query("INSERT OR REPLACE INTO lur_kv (key, value, expires_at) VALUES (?, ?, ?)")
                .bind(key)
                .bind(s.as_bytes().to_vec())
                .bind(expires_at)
                .execute(conn)
                .await
                .map_err(|e| Error::runtime(format!("lur.kv.update: {e}")))?;
        }
        other => {
            return Err(Error::runtime(format!(
                "lur.kv.update: transform must return a string or nil, got {}",
                other.type_name()
            )));
        }
    }
    Ok(())
}

/// Write transaction held across Lua calls; calls after commit/rollback error.
/// Dropping it (e.g. on cancellation) rolls back.
pub(crate) struct SqliteTransaction {
    slot: tokio::sync::Mutex<Slot>,
}

/// How far a `SqliteTransaction` has come.
enum Slot {
    Open {
        tx: PinnedTransaction,
        /// Set while a statement runs. A later call that finds it set knows the script
        /// cancelled that one, so how it ended was never seen.
        unseen: bool,
    },
    /// Ended before the script ended it; holds why.
    RolledBack(String),
    Finished,
}

impl Slot {
    /// The connection for the next statement, while the transaction is still open.
    fn start_statement(&mut self) -> mlua::Result<&mut PinnedTransaction> {
        self.drop_if_cancelled();
        match self {
            Slot::Open { tx, unseen } => {
                *unseen = true;
                Ok(tx)
            }
            Slot::RolledBack(why) => Err(rolled_back(why)),
            Slot::Finished => Err(Error::runtime("lur.db.tx: transaction already finished")),
        }
    }

    /// Note how a statement ended, voicing its error.
    async fn end_statement<T>(
        &mut self,
        context: &str,
        outcome: sqlx::Result<T>,
    ) -> mlua::Result<T> {
        match outcome {
            Ok(value) => {
                if let Slot::Open { unseen, .. } = self {
                    *unseen = false;
                }
                Ok(value)
            }
            Err(e) => {
                let message = format!("{context}: {e}");
                self.confirm_open(&message).await;
                Err(Error::runtime(message))
            }
        }
    }

    /// Whether a cancelled statement took effect depends on timing, so nothing of its
    /// transaction is kept: dropping it stops the statement and rolls back.
    fn drop_if_cancelled(&mut self) {
        if matches!(self, Slot::Open { unseen: true, .. }) {
            let why = "transaction rolled back because a statement in it was cancelled";
            *self = Slot::RolledBack(why.to_owned());
        }
    }

    /// Give the transaction up if `SQLite` has rolled it back. What ran after that would
    /// commit on its own, so nothing more may run.
    async fn confirm_open(&mut self, cause: &str) {
        let Slot::Open { tx, unseen } = self else {
            return;
        };
        if tx.is_open().await.unwrap_or(false) {
            *unseen = false;
            return;
        }
        let why = format!("SQLite rolled the transaction back after an earlier error ({cause})");
        let ended = std::mem::replace(self, Slot::RolledBack(why));
        if let Slot::Open { tx, .. } = ended {
            tx.leave();
        }
    }
}

fn rolled_back(why: &str) -> Error {
    Error::runtime(format!("lur.db.tx: {why}"))
}

/// Commit, unless the transaction ran without foreign keys and left one broken.
async fn commit_checked(mut tx: PinnedTransaction) -> mlua::Result<()> {
    let refusal = match tx.foreign_key_violation().await {
        // A failed commit drops `tx`, which rolls back.
        Ok(None) => {
            return tx
                .commit()
                .await
                .map_err(|e| Error::runtime(format!("lur.db.tx: commit: {e}")));
        }
        Ok(Some(violation)) => format!("lur.db.tx: foreign key check failed: {violation}"),
        Err(e) => format!("lur.db.tx: foreign key check: {e}"),
    };
    // If this fails, the pool discards the connection instead.
    let _ = tx.rollback().await;
    Err(Error::runtime(refusal))
}

/// A script's statement inside a transaction.
fn tx_query<'q>(sql: &'q str, params: &[Value]) -> mlua::Result<Query<'q>> {
    sqlx_defects::refuse_sqlx_defects(sql)?;
    let query = sqlx::query(sqlx::AssertSqlSafe(sql));
    Ok(bind_all(query, params)?.persistent(transaction::may_be_cached(sql)))
}

impl SqliteTransaction {
    pub(crate) async fn exec(
        &self,
        _lua: &Lua,
        sql: String,
        params: Vec<Value>,
    ) -> mlua::Result<super::ExecResult> {
        let mut slot = self.slot.lock().await;
        let query = tx_query(&sql, &params)?;
        let tx = slot.start_statement()?;
        let session = tx.session();
        let outcome = session.watch(query.execute(&mut **tx)).await;
        let res = slot.end_statement("lur.db.tx exec", outcome).await?;
        Ok(super::ExecResult {
            rows_affected: res.rows_affected(),
            last_insert_id: res.last_insert_rowid(),
        })
    }

    pub(crate) async fn query(
        &self,
        lua: &Lua,
        sql: String,
        params: Vec<Value>,
    ) -> mlua::Result<Table> {
        let mut slot = self.slot.lock().await;
        let query = tx_query(&sql, &params)?;
        let tx = slot.start_statement()?;
        let session = tx.session();
        let outcome = session.watch(query.fetch_all(&mut **tx)).await;
        let rows = slot.end_statement("lur.db.tx query", outcome).await?;
        let out = lua.create_table()?;
        for (i, row) in rows.iter().enumerate() {
            out.raw_set(i as i64 + 1, read_row(lua, row)?)?;
        }
        Ok(out)
    }

    pub(crate) async fn commit(&self) -> mlua::Result<()> {
        let mut slot = self.slot.lock().await;
        slot.drop_if_cancelled();
        match std::mem::replace(&mut *slot, Slot::Finished) {
            Slot::Open { tx, .. } => commit_checked(tx).await,
            Slot::RolledBack(why) => Err(rolled_back(&why)),
            Slot::Finished => Ok(()),
        }
    }

    pub(crate) async fn rollback(&self) {
        let mut slot = self.slot.lock().await;
        if let Slot::Open { tx, .. } = std::mem::replace(&mut *slot, Slot::Finished) {
            // If this fails, the pool discards the connection instead.
            let _ = tx.rollback().await;
        }
    }
}

// One-connection pool: the next acquire must reuse the cancelled tx's
// connection, exposing one returned mid-transaction. Shared with db.rs tests.
#[cfg(test)]
pub(super) async fn max1_backend(dir: &std::path::Path) -> SqliteBackend {
    use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode};
    let opts = SqliteConnectOptions::new()
        .filename(dir.join("cancel.db"))
        .create_if_missing(true)
        .busy_timeout(std::time::Duration::from_millis(200))
        .journal_mode(SqliteJournalMode::Wal);
    let pool = restricted_pool_options()
        .max_connections(1)
        .connect_with(opts)
        .await
        .unwrap();
    ensure_kv_schema(&pool).await.unwrap();
    SqliteBackend {
        pool,
        purge: PurgeClock::default(),
    }
}

// A pool of `max_connections` restricted connections to `options`, waiting for locks as long
// as `lur` does, with `lur_kv` in place.
#[cfg(test)]
pub(super) async fn contended_pool(
    options: sqlx::sqlite::SqliteConnectOptions,
    max_connections: u32,
) -> SqlitePool {
    let pool = restricted_pool_options()
        .max_connections(max_connections)
        .connect_with(options.busy_timeout(BUSY_TIMEOUT))
        .await
        .unwrap();
    ensure_kv_schema(&pool).await.unwrap();
    pool
}

// Take the write lock on a connection of `pool`; it is held until the connection is dropped.
#[cfg(test)]
pub(super) async fn hold_write_lock(pool: &SqlitePool) -> sqlx::pool::PoolConnection<sqlx::Sqlite> {
    let mut conn = pool.acquire().await.unwrap();
    let session = lockdown::session(&mut conn).await.unwrap();
    session
        .run_control(&mut conn, "BEGIN IMMEDIATE")
        .await
        .unwrap();
    conn
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};

    // busy_timeout=0 plus a held write lock yields a genuine SQLITE_BUSY.
    #[test]
    fn is_busy_classifies_sqlite_lock_errors() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let opts = SqliteConnectOptions::new()
                .filename(dir.path().join("busy.db"))
                .create_if_missing(true)
                .busy_timeout(std::time::Duration::from_millis(0))
                .journal_mode(SqliteJournalMode::Wal);
            let pool = SqlitePoolOptions::new()
                .max_connections(2)
                .connect_with(opts)
                .await
                .unwrap();
            sqlx::query("CREATE TABLE t (x)")
                .execute(&pool)
                .await
                .unwrap();

            let mut a = pool.acquire().await.unwrap();
            sqlx::query("BEGIN IMMEDIATE")
                .execute(&mut *a)
                .await
                .unwrap();
            let mut b = pool.acquire().await.unwrap();
            let busy = sqlx::query("BEGIN IMMEDIATE")
                .execute(&mut *b)
                .await
                .unwrap_err();
            assert!(is_busy(&busy), "SQLITE_BUSY not classified busy: {busy:?}");

            // Reuse `b`: the pool is exhausted, so `&pool` would block on acquire.
            let syntax = sqlx::query("NOT VALID SQL")
                .execute(&mut *b)
                .await
                .unwrap_err();
            assert!(!is_busy(&syntax), "syntax error wrongly classified busy");
        });
    }

    // The lur_kv DDL needs the write lock; open must wait out a holder.
    #[test]
    fn open_pool_waits_out_a_held_write_lock() {
        const HOLD_MS: u64 = 500;
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("held.db");

            // Raw pool without lur_kv, so open_pool must run the DDL.
            let opts = SqliteConnectOptions::new()
                .filename(&path)
                .create_if_missing(true)
                .busy_timeout(std::time::Duration::from_millis(200))
                .journal_mode(SqliteJournalMode::Wal);
            let holder = SqlitePoolOptions::new()
                .max_connections(1)
                .connect_with(opts)
                .await
                .unwrap();
            let mut conn = holder.acquire().await.unwrap();
            sqlx::query("BEGIN IMMEDIATE")
                .execute(&mut *conn)
                .await
                .unwrap();

            let releaser = tokio::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(HOLD_MS)).await;
                sqlx::query("COMMIT").execute(&mut *conn).await.unwrap();
            });

            let pool = open_pool(&path)
                .await
                .expect("open waits out a held write lock instead of erroring busy");
            releaser.await.unwrap();
            sqlx::query("SELECT key FROM lur_kv")
                .fetch_optional(&pool)
                .await
                .expect("lur_kv exists after the retried open");
        });
    }

    // A cached statement runs without asking the authorizer again, so one permitted only
    // because a tx was open must not be cached.
    #[test]
    fn sqlite_savepoint_run_in_a_tx_is_still_refused_outside_it() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let backend = max1_backend(dir.path()).await;
            let lua = Lua::new();
            let statements = ["savepoint s", "SavePoint t; SELECT 1"];

            let tx = backend.begin(ForeignKeys::Enforced).await.unwrap();
            for sql in statements {
                tx.exec(&lua, sql.to_string(), vec![]).await.unwrap();
            }
            tx.commit().await.unwrap();

            for sql in statements {
                let outcome = backend.exec(&lua, sql.to_string(), vec![]).await;
                let err = outcome.err().expect(sql).to_string();
                assert!(err.contains("not authorized"), "{sql}: {err}");
            }
        });
    }

    // `last_insert_rowid()` belongs to the connection: a new one answers 0.
    #[test]
    fn sqlite_only_a_pragma_stored_on_the_connection_costs_it() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let backend = max1_backend(dir.path()).await;
            let lua = Lua::new();
            let run = async |sql: &str| {
                backend.exec(&lua, sql.to_string(), vec![]).await.unwrap();
            };
            let read = async |sql: &str| -> i64 {
                let rows = backend.query(&lua, sql.to_string(), vec![]).await;
                let row: Table = rows.unwrap().get(1).unwrap();
                row.get("n").unwrap()
            };
            let last_insert = "SELECT last_insert_rowid() AS n";

            run("INSERT INTO lur_kv (key, value) VALUES ('k', 'v')").await;
            for sql in [
                "PRAGMA user_version = 3",
                "PRAGMA main.application_id = 4",
                "PRAGMA table_info(lur_kv)",
            ] {
                run(sql).await;
                assert_ne!(read(last_insert).await, 0, "{sql} cost the connection");
            }

            run("PRAGMA temp.user_version = 5").await;
            assert_eq!(read(last_insert).await, 0, "the connection was reused");
            let rows = backend.query(&lua, "PRAGMA temp.user_version".to_string(), vec![]);
            let left: Table = rows.await.unwrap().get(1).unwrap();
            assert_eq!(left.get::<i64>("user_version").unwrap(), 0);
        });
    }

    // Dropping an unfinished tx rolls back and frees the sole connection.
    #[test]
    fn sqlite_dropped_tx_rolls_back() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let backend = max1_backend(dir.path()).await;
            let lua = Lua::new();

            let tx = backend.begin(ForeignKeys::Enforced).await.unwrap();
            tx.exec(
                &lua,
                "INSERT INTO lur_kv (key, value) VALUES ('k', 'v')".to_string(),
                vec![],
            )
            .await
            .unwrap();
            drop(tx); // simulate a future cancelled mid-transaction

            // Only succeeds once the dropped tx's connection has left the pool.
            let tx2 = backend
                .begin(ForeignKeys::Enforced)
                .await
                .expect("second begin must succeed after the dropped tx rolled back");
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
                "row from the cancelled tx must be rolled back"
            );
            tx2.rollback().await;
        });
    }

    // The refusal read judges the row at the refused statement's time: a counter that
    // expires between the two statements is still the overflow the upsert refused.
    #[test]
    fn sqlite_incr_refusal_is_judged_at_the_upserts_time() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let backend = max1_backend(dir.path()).await;
            sqlx::query(
                "INSERT INTO lur_kv (key, value, expires_at) VALUES ('k', 9223372036854775807, 1000)",
            )
            .execute(&backend.pool)
            .await
            .unwrap();

            let before_expiry = backend.incr_refusal("lur.kv.incr", "k", 999).await;
            assert!(matches!(before_expiry, Ok(IncrRefusal::Overflow)));
            let after_expiry = backend.incr_refusal("lur.kv.incr", "k", 1000).await;
            assert!(matches!(after_expiry, Ok(IncrRefusal::NotInteger)));
        });
    }

    // Cancelling kv.update mid-transform rolls back and frees the connection.
    #[test]
    fn sqlite_cancelled_kv_update_rolls_back() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let backend = max1_backend(dir.path()).await;
            let lua = Lua::new();

            // Transform signals entry, then parks forever.
            let entered = std::sync::Arc::new(tokio::sync::Notify::new());
            let entered2 = entered.clone();
            let parking = lua
                .create_async_function(move |_, _cur: Value| {
                    let entered2 = entered2.clone();
                    async move {
                        entered2.notify_one();
                        std::future::pending::<mlua::Result<Value>>().await
                    }
                })
                .unwrap();

            let mut fut = Box::pin(backend.kv_update(&lua, "k".to_string(), parking, None));
            tokio::select! {
                _ = &mut fut => panic!("kv_update should park in the transform"),
                () = entered.notified() => {}
            }
            drop(fut); // cancel mid-transform

            // Blocks until the pool has replaced the sole connection.
            let got = backend.kv_get(&lua, "k".to_string()).await.unwrap();
            assert_eq!(got, Value::Nil, "cancelled update must not commit");
            let tx = backend
                .begin(ForeignKeys::Enforced)
                .await
                .expect("connection must be reusable after a cancelled update");
            tx.rollback().await;
        });
    }
}
