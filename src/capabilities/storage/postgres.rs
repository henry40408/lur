//! `PostgreSQL` storage backend: pool, SQL, `$n` binding, row→Lua mapping (core
//! types only), and the `kind`-discriminated kv schema. No retry layer: single
//! statements block rather than fail busy, and `SERIALIZABLE` APIs are
//! documented as fallible.
//!
//! ## Design notes
//!
//! - **Postgres non-core column types raise** instead of being stringified: sqlx returns the
//!   binary wire format with no generic to-text, and text forms like `timestamptz` depend on
//!   server `TimeZone`/`DateStyle`. Users cast (`col::text`). Lua strings bind as `text` if
//!   valid UTF-8, else `bytea`; mismatched target columns need an explicit `$1::bytea` cast.
//! - **Prepared statements are cached per SQL text and parameter types** (see
//!   `script_query`). Unnamed statements would also be safe, at one more round trip
//!   per script query.
//! - **Transaction statements are refused by their first words** (see `statement`), so only
//!   `lur` begins and ends a transaction. sqlx does not expose the server's transaction
//!   status, and a check made after a `COMMIT` ran could not undo it.
//! - **A nil is sent as `text`**, so a non-text column needs a cast. Leaving the type
//!   unspecified for the server to infer fails where the SQL gives it nothing to
//!   infer from.
//! - **`db.tx` probes for an aborted transaction before `COMMIT`**, only after a
//!   statement failed. `sqlx` exposes neither the server's transaction status nor
//!   the command tag, and a savepoint may have recovered the transaction.
//! - **Postgres `db.tx`/`kv.update` use `SERIALIZABLE`** because the database may be shared
//!   with non-lur writers; an advisory lock only serializes cooperating writers. Hence they're
//!   fallible and never auto-retried (the body may have side effects).
//! - **A script cannot lower the level of `db.tx`**: the transaction opens with a `SELECT`,
//!   after which Postgres refuses to change it. Its snapshot is therefore taken at the start.
//! - **A session lasts one call** (see `session`).

mod session;
mod statement;

use std::str::FromStr;

use mlua::{Error, Function, Lua, Table, Value};
use sqlx::postgres::{PgArguments, PgConnectOptions, PgPool, PgRow};
use sqlx::{Column, Postgres, Row, TypeInfo, ValueRef};

use super::{IncrRefusal, PurgeClock, Ttl, expiry_at, incr_count, now_ms};
use crate::async_call;
use crate::capabilities::null;

const SERIALIZATION_FAILURE: &str = "40001";
const NUMERIC_VALUE_OUT_OF_RANGE: &str = "22003";
const IN_FAILED_SQL_TRANSACTION: &str = "25P02";

/// Opens `db.tx`. The `SELECT` fixes the isolation level before the script runs.
const BEGIN_SCRIPT_TX: &str = "BEGIN ISOLATION LEVEL SERIALIZABLE; SELECT 1";

/// Matched by code: the message is localized, the code isn't.
fn has_sqlstate(e: &sqlx::Error, sqlstate: &str) -> bool {
    e.as_database_error()
        .and_then(sqlx::error::DatabaseError::code)
        .is_some_and(|code| code == sqlstate)
}

/// `"{ctx}: {e}"`, except a serialization failure gets a stable message that a
/// `pcall` retry loop can match.
fn pg_error_message(ctx: &str, e: &sqlx::Error) -> String {
    if has_sqlstate(e, SERIALIZATION_FAILURE) {
        format!(
            "{ctx}: serialization failure (SQLSTATE 40001): concurrent transaction conflict, retry the transaction"
        )
    } else {
        format!("{ctx}: {e}")
    }
}

fn map_pg_error(ctx: &str, e: &sqlx::Error) -> Error {
    Error::runtime(pg_error_message(ctx, e))
}

/// The error for a failed incr upsert. `num + step` outside `BIGINT` aborts the statement,
/// so nothing is written; the code is matched, since the message is localized.
fn incr_error(voice: &str, key: &str, e: &sqlx::Error) -> Error {
    if has_sqlstate(e, NUMERIC_VALUE_OUT_OF_RANGE) {
        return IncrRefusal::Overflow.into_error(voice, key);
    }
    Error::runtime(format!("{voice}: {e}"))
}

/// A dynamically-bound Postgres query.
type PgQuery = sqlx::query::Query<'static, Postgres, PgArguments>;

/// A script value, as the Postgres type it is sent as.
enum Param {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
    Bytes(Vec<u8>),
}

impl Param {
    fn from_lua(v: &Value) -> mlua::Result<Self> {
        Ok(match v {
            Value::Nil => Self::Null,
            Value::UserData(_) if null::is_null(v) => Self::Null,
            Value::Boolean(b) => Self::Bool(*b),
            Value::Integer(i) => Self::Int(*i),
            Value::Number(n) => {
                if n.fract() == 0.0 && *n >= i64::MIN as f64 && *n < i64::MAX as f64 {
                    Self::Int(*n as i64)
                } else {
                    Self::Float(*n)
                }
            }
            Value::String(s) => {
                let bytes = s.as_bytes();
                match std::str::from_utf8(&bytes) {
                    Ok(text) => Self::Text(text.to_owned()),
                    Err(_) => Self::Bytes(bytes.to_vec()),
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

    /// One letter per Postgres type that [`Self::bind`] sends.
    fn type_tag(&self) -> char {
        match self {
            Self::Null | Self::Text(_) => 't',
            Self::Bool(_) => 'b',
            Self::Int(_) => 'i',
            Self::Float(_) => 'f',
            Self::Bytes(_) => 'y',
        }
    }

    fn bind(self, q: PgQuery) -> PgQuery {
        match self {
            // A text NULL; non-text columns need an explicit cast such as `$1::int`.
            Self::Null => q.bind(None::<String>),
            Self::Bool(b) => q.bind(b),
            Self::Int(i) => q.bind(i),
            Self::Float(n) => q.bind(n),
            Self::Text(s) => q.bind(s),
            Self::Bytes(b) => q.bind(b),
        }
    }
}

/// A script's statement with `params` bound as `$n`.
///
/// `sqlx` caches prepared statements by SQL text alone, but Postgres fixes the
/// parameter types at prepare time and would read a later value of another type
/// as the first one. The trailing comment makes the types part of the cache key,
/// and keeps script SQL from matching `lur`'s own statements.
fn script_query(sql: &str, params: &[Value]) -> mlua::Result<PgQuery> {
    if statement::controls_transaction(sql) {
        return Err(Error::runtime(
            "lur.db: transaction statements are not allowed; use lur.db.tx",
        ));
    }
    let params = params
        .iter()
        .map(Param::from_lua)
        .collect::<mlua::Result<Vec<_>>>()?;
    let tags: String = params.iter().map(Param::type_tag).collect();
    // The newline ends a `--` comment the script's SQL may finish with.
    let keyed = format!("{sql}\n--lur:{tags}");
    let query = sqlx::query(sqlx::AssertSqlSafe(keyed));
    Ok(params.into_iter().fold(query, |q, p| p.bind(q)))
}

/// Convert a row to a Lua table keyed by column name. Non-core types error with
/// a cast-to-text hint: `sqlx` reads binary wire format, so `lur` can't render
/// arbitrary types.
pub(crate) fn read_row(lua: &Lua, row: &PgRow) -> mlua::Result<Table> {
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
                "INT2" => Value::Integer(i64::from(get::<i16>(row, i)?)),
                "INT4" => Value::Integer(i64::from(get::<i32>(row, i)?)),
                "INT8" => Value::Integer(get::<i64>(row, i)?),
                "FLOAT4" => Value::Number(f64::from(get::<f32>(row, i)?)),
                "FLOAT8" => Value::Number(get::<f64>(row, i)?),
                "TEXT" | "VARCHAR" | "BPCHAR" | "NAME" => {
                    Value::String(lua.create_string(get::<String>(row, i)?)?)
                }
                "BYTEA" => Value::String(lua.create_string(get::<Vec<u8>>(row, i)?)?),
                other => {
                    let name = col.name();
                    return Err(Error::runtime(format!(
                        "lur.db: unsupported column type '{other}' in column '{name}'; \
                         CAST it to text (e.g. {name}::text)"
                    )));
                }
            }
        };
        t.set(col.name(), value)?;
    }
    Ok(t)
}

fn get<'r, T>(row: &'r PgRow, i: usize) -> mlua::Result<T>
where
    T: sqlx::Decode<'r, Postgres> + sqlx::Type<Postgres>,
{
    row.try_get::<T, usize>(i)
        .map_err(|e| Error::runtime(format!("lur.db: decoding column {i}: {e}")))
}

/// `SELECT kind, bytes, num` row → bytes; a `kind=1` counter renders as decimal.
fn kv_row_to_bytes(row: &PgRow) -> mlua::Result<Vec<u8>> {
    let kind: i16 = row
        .try_get::<i16, usize>(0)
        .map_err(|e| Error::runtime(format!("lur.kv: decoding kind: {e}")))?;
    if kind == 1 {
        let n: i64 = row
            .try_get::<i64, usize>(2)
            .map_err(|e| Error::runtime(format!("lur.kv: decoding counter: {e}")))?;
        Ok(n.to_string().into_bytes())
    } else {
        let b: Option<Vec<u8>> = row
            .try_get::<Option<Vec<u8>>, usize>(1)
            .map_err(|e| Error::runtime(format!("lur.kv: decoding value: {e}")))?;
        Ok(b.unwrap_or_default())
    }
}

async fn purge_expired(pool: &PgPool, now: i64) -> sqlx::Result<()> {
    sqlx::query("DELETE FROM lur_kv WHERE expires_at IS NOT NULL AND expires_at <= $1")
        .bind(now)
        .execute(pool)
        .await?;
    Ok(())
}

/// Postgres backend; cloning clones the pool handle.
#[derive(Clone)]
pub(crate) struct PgBackend {
    pool: PgPool,
    purge: PurgeClock,
}

impl PgBackend {
    /// Connect to an existing database and ensure the internal `lur_kv` table.
    pub(crate) async fn open(url: &str) -> mlua::Result<Self> {
        let opts = PgConnectOptions::from_str(url)
            .map_err(|e| Error::runtime(format!("lur.db: invalid postgres url: {e}")))?;
        let pool = session::pool_options()
            .connect_with(opts)
            .await
            .map_err(|e| Error::runtime(format!("lur.db: connecting to postgres: {e}")))?;
        let ensure = |e: sqlx::Error| Error::runtime(format!("lur.db: ensuring lur_kv: {e}"));
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS lur_kv (\
             key TEXT PRIMARY KEY, kind SMALLINT NOT NULL, bytes BYTEA, num BIGINT, \
             expires_at BIGINT)",
        )
        .execute(&pool)
        .await
        .map_err(ensure)?;
        // Tables created before TTLs lack the column.
        sqlx::query("ALTER TABLE lur_kv ADD COLUMN IF NOT EXISTS expires_at BIGINT")
            .execute(&pool)
            .await
            .map_err(ensure)?;
        sqlx::query("CREATE INDEX IF NOT EXISTS lur_kv_expires_at ON lur_kv (expires_at)")
            .execute(&pool)
            .await
            .map_err(ensure)?;
        purge_expired(&pool, now_ms()).await.map_err(ensure)?;
        Ok(Self {
            pool,
            purge: PurgeClock::started(now_ms()),
        })
    }

    pub(crate) async fn exec(
        &self,
        _lua: &Lua,
        sql: String,
        params: Vec<Value>,
    ) -> mlua::Result<super::ExecResult> {
        let res = script_query(&sql, &params)?
            .execute(&self.pool)
            .await
            .map_err(|e| Error::runtime(format!("lur.db.exec: {e}")))?;
        // Postgres has no last_insert_rowid(); generated keys come via RETURNING.
        Ok(super::ExecResult {
            rows_affected: res.rows_affected(),
            last_insert_id: 0,
        })
    }

    pub(crate) async fn query(
        &self,
        lua: &Lua,
        sql: String,
        params: Vec<Value>,
    ) -> mlua::Result<Table> {
        let rows = script_query(&sql, &params)?
            .fetch_all(&self.pool)
            .await
            .map_err(|e| Error::runtime(format!("lur.db.query: {e}")))?;
        let out = lua.create_table()?;
        for (i, row) in rows.iter().enumerate() {
            out.raw_set(i as i64 + 1, read_row(lua, row)?)?;
        }
        Ok(out)
    }

    pub(crate) async fn kv_get(&self, lua: &Lua, key: String) -> mlua::Result<Value> {
        let row = sqlx::query(
            "SELECT kind, bytes, num FROM lur_kv WHERE key = $1 \
             AND (expires_at IS NULL OR expires_at > $2)",
        )
        .bind(key)
        .bind(now_ms())
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| Error::runtime(format!("lur.kv.get: {e}")))?;
        match row {
            None => Ok(Value::Nil),
            Some(r) => Ok(Value::String(lua.create_string(kv_row_to_bytes(&r)?)?)),
        }
    }

    /// Sweeps expired rows at most once an hour; best-effort, so errors are dropped.
    async fn maybe_purge(&self) {
        let now = now_ms();
        if self.purge.due(now) {
            let _ = purge_expired(&self.pool, now).await;
        }
    }

    pub(crate) async fn kv_set(
        &self,
        key: String,
        value: Vec<u8>,
        ttl_ms: Option<i64>,
    ) -> mlua::Result<()> {
        let expires_at = expiry_at(now_ms(), ttl_ms);
        sqlx::query(
            "INSERT INTO lur_kv (key, kind, bytes, num, expires_at) VALUES ($1, 0, $2, NULL, $3) \
             ON CONFLICT (key) DO UPDATE SET kind = 0, bytes = excluded.bytes, num = NULL, \
               expires_at = excluded.expires_at",
        )
        .bind(key)
        .bind(value)
        .bind(expires_at)
        .execute(&self.pool)
        .await
        .map_err(|e| Error::runtime(format!("lur.kv.set: {e}")))?;
        self.maybe_purge().await;
        Ok(())
    }

    pub(crate) async fn kv_delete(&self, key: String) -> mlua::Result<()> {
        sqlx::query("DELETE FROM lur_kv WHERE key = $1")
            .bind(key)
            .execute(&self.pool)
            .await
            .map_err(|e| Error::runtime(format!("lur.kv.delete: {e}")))?;
        Ok(())
    }

    /// Insert unless a live row exists; an expired row is taken over.
    async fn insert_absent(
        &self,
        voice: &str,
        key: String,
        value: Vec<u8>,
        ttl_ms: Option<i64>,
    ) -> mlua::Result<bool> {
        let now = now_ms();
        let res = sqlx::query(
            "INSERT INTO lur_kv (key, kind, bytes, expires_at) VALUES ($1, 0, $2, $3) \
             ON CONFLICT (key) DO UPDATE SET kind = 0, bytes = excluded.bytes, num = NULL, \
               expires_at = excluded.expires_at \
             WHERE lur_kv.expires_at IS NOT NULL AND lur_kv.expires_at <= $4",
        )
        .bind(key)
        .bind(value)
        .bind(expiry_at(now, ttl_ms))
        .bind(now)
        .execute(&self.pool)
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
        let added = self.insert_absent("lur.kv.add", key, value, ttl_ms).await?;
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
        let pool = &self.pool;
        let now = now_ms();
        match (expected, new) {
            (None, Some(v)) => self.insert_absent("lur.kv.cas", key, v, ttl_ms).await,
            (None, None) => cas_expect_absent(pool, key, now).await,
            (Some(e), Some(v)) => {
                let update = CasUpdate {
                    key,
                    expected: e,
                    new: v,
                    expires_at: expiry_at(now, ttl_ms),
                    now,
                };
                cas_replace(pool, update).await
            }
            (Some(e), None) => cas_delete(pool, key, e, now).await,
        }
    }

    /// Atomic upsert-add; a live value that is not a counter yields no row → error. A
    /// step that overflows `BIGINT` fails the statement, which writes nothing. An
    /// expired row restarts from `delta`. The expiry is set when the row has
    /// none (or `renew`), so a counter that predates TTLs heals itself.
    pub(crate) async fn kv_incr(
        &self,
        voice: &'static str,
        key: String,
        delta: i64,
        ttl: Option<Ttl>,
    ) -> mlua::Result<i64> {
        let now = now_ms();
        let row = sqlx::query(
            "INSERT INTO lur_kv (key, kind, num, expires_at) VALUES ($1, 1, $2, $3) \
             ON CONFLICT (key) DO UPDATE SET \
               kind = 1, bytes = NULL, \
               num = CASE WHEN lur_kv.expires_at IS NOT NULL AND lur_kv.expires_at <= $4 \
                          THEN excluded.num ELSE lur_kv.num + excluded.num END, \
               expires_at = CASE \
                 WHEN lur_kv.expires_at IS NOT NULL AND lur_kv.expires_at <= $4 \
                   THEN excluded.expires_at \
                 WHEN $5::boolean OR lur_kv.expires_at IS NULL \
                   THEN COALESCE(excluded.expires_at, lur_kv.expires_at) \
                 ELSE lur_kv.expires_at END \
             WHERE (lur_kv.expires_at IS NOT NULL AND lur_kv.expires_at <= $4) \
                OR (lur_kv.kind = 1 AND lur_kv.num IS NOT NULL) \
             RETURNING num",
        )
        .bind(&key)
        .bind(delta)
        .bind(expiry_at(now, ttl.map(|t| t.ms)))
        .bind(now)
        .bind(ttl.is_some_and(|t| t.renew))
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| incr_error(voice, &key, &e))?;
        let Some(row) = row else {
            return Err(IncrRefusal::NotInteger.into_error(voice, &key));
        };
        let n = incr_count(&row, voice)?;
        self.maybe_purge().await;
        Ok(n)
    }

    pub(crate) async fn kv_expire(&self, key: String, ttl_ms: i64) -> mlua::Result<bool> {
        let now = now_ms();
        let res = sqlx::query(
            "UPDATE lur_kv SET expires_at = $1 WHERE key = $2 \
             AND (expires_at IS NULL OR expires_at > $3)",
        )
        .bind(now.saturating_add(ttl_ms))
        .bind(key)
        .bind(now)
        .execute(&self.pool)
        .await
        .map_err(|e| Error::runtime(format!("lur.kv.expire: {e}")))?;
        Ok(res.rows_affected() == 1)
    }

    pub(crate) async fn kv_ttl(&self, key: String) -> mlua::Result<Option<Option<i64>>> {
        let now = now_ms();
        let row = sqlx::query(
            "SELECT expires_at FROM lur_kv WHERE key = $1 \
             AND (expires_at IS NULL OR expires_at > $2)",
        )
        .bind(key)
        .bind(now)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| Error::runtime(format!("lur.kv.ttl: {e}")))?;
        row.map(|r| {
            r.try_get::<Option<i64>, usize>(0)
                .map(|exp| exp.map(|e| e - now))
                .map_err(|e| Error::runtime(format!("lur.kv.ttl: {e}")))
        })
        .transpose()
    }

    /// `SERIALIZABLE` transaction on a pinned connection. Conflicts surface as
    /// 40001 (at a statement or at COMMIT) and are not retried: the body may have
    /// external side effects.
    pub(crate) async fn begin(&self) -> mlua::Result<PgTransaction> {
        let tx = self
            .pool
            .begin_with(BEGIN_SCRIPT_TX)
            .await
            .map_err(|e| Error::runtime(format!("lur.db.tx: begin: {e}")))?;
        Ok(PgTransaction {
            slot: tokio::sync::Mutex::new(Slot::Open(tx)),
            failure: std::sync::Mutex::new(None),
        })
    }

    /// `lur.kv.update` read-modify-write inside `SERIALIZABLE`; conflicts surface
    /// as 40001, not retried. Writes `kind=0` bytes so `kv_cas` can match it.
    pub(crate) async fn kv_update(
        &self,
        lua: &Lua,
        key: String,
        func: Function,
        ttl_ms: Option<i64>,
    ) -> mlua::Result<Value> {
        let mut tx = self
            .pool
            .begin_with("BEGIN ISOLATION LEVEL SERIALIZABLE")
            .await
            .map_err(|e| Error::runtime(format!("lur.kv.update: begin: {e}")))?;

        // Cancellation or an error anywhere in here drops `tx`, which rolls back.
        async {
            let (cur, cur_expiry) = read_live_value(&mut tx, lua, &key).await?;
            let new = async_call::call::<Value>(lua, &func, cur).await?;
            let expires_at = expiry_at(now_ms(), ttl_ms).or(cur_expiry);
            write_updated(&mut tx, &key, &new, expires_at).await?;
            tx.commit()
                .await
                .map_err(|e| map_pg_error("lur.kv.update: commit", &e))?;
            Ok(new)
        }
        .await
    }
}

/// The live value of `key` and its expiry. An expired row reads as absent; a
/// live one keeps its expiry unless `ttl_ms` replaces it.
async fn read_live_value(
    conn: &mut sqlx::PgConnection,
    lua: &Lua,
    key: &str,
) -> mlua::Result<(Value, Option<i64>)> {
    let row = sqlx::query(
        "SELECT kind, bytes, num, expires_at FROM lur_kv WHERE key = $1 \
         AND (expires_at IS NULL OR expires_at > $2)",
    )
    .bind(key)
    .bind(now_ms())
    .fetch_optional(conn)
    .await
    .map_err(|e| map_pg_error("lur.kv.update", &e))?;
    let Some(r) = row else {
        return Ok((Value::Nil, None));
    };
    let expiry = r
        .try_get::<Option<i64>, usize>(3)
        .map_err(|e| Error::runtime(format!("lur.kv.update: {e}")))?;
    let value = Value::String(lua.create_string(kv_row_to_bytes(&r)?)?);
    Ok((value, expiry))
}

/// Store `new` (a string, or nil to delete) for `key` with `expires_at`.
async fn write_updated(
    conn: &mut sqlx::PgConnection,
    key: &str,
    new: &Value,
    expires_at: Option<i64>,
) -> mlua::Result<()> {
    match new {
        Value::Nil => {
            sqlx::query("DELETE FROM lur_kv WHERE key = $1")
                .bind(key)
                .execute(conn)
                .await
                .map_err(|e| map_pg_error("lur.kv.update", &e))?;
        }
        Value::String(s) => {
            sqlx::query(
                "INSERT INTO lur_kv (key, kind, bytes, num, expires_at) \
                 VALUES ($1, 0, $2, NULL, $3) \
                 ON CONFLICT (key) DO UPDATE SET kind = 0, bytes = excluded.bytes, \
                   num = NULL, expires_at = excluded.expires_at",
            )
            .bind(key)
            .bind(s.as_bytes().to_vec())
            .bind(expires_at)
            .execute(conn)
            .await
            .map_err(|e| map_pg_error("lur.kv.update", &e))?;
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

/// Write transaction; calls after commit/rollback error. Dropping it (e.g. on
/// cancellation) rolls back via sqlx.
pub(crate) struct PgTransaction {
    slot: tokio::sync::Mutex<Slot>,
    /// The statement failure that may have aborted the transaction.
    failure: std::sync::Mutex<Option<Failure>>,
}

/// How far a `PgTransaction` has come.
enum Slot {
    Open(sqlx::Transaction<'static, Postgres>),
    /// A statement took the transaction and never gave it back: the script cancelled it, and
    /// dropping the transaction rolled it back.
    Cancelled,
    Finished,
}

impl Slot {
    /// Take the transaction for a statement, to be put back once that has ended.
    fn start_statement(&mut self) -> mlua::Result<sqlx::Transaction<'static, Postgres>> {
        if matches!(self, Slot::Finished) {
            return Err(Error::runtime("lur.db.tx: transaction already finished"));
        }
        match std::mem::replace(self, Slot::Cancelled) {
            Slot::Open(tx) => Ok(tx),
            _ => Err(cancelled()),
        }
    }
}

fn cancelled() -> Error {
    Error::runtime("lur.db.tx: transaction rolled back because a statement in it was cancelled")
}

struct Failure {
    message: String,
    followed_by_success: bool,
}

impl PgTransaction {
    /// Note how a statement ended, and voice its error.
    fn track<T>(&self, ctx: &str, outcome: sqlx::Result<T>) -> mlua::Result<T> {
        let mut slot = self.failure_slot();
        match outcome {
            Ok(value) => {
                if let Some(failure) = slot.as_mut() {
                    failure.followed_by_success = true;
                }
                Ok(value)
            }
            Err(e) => {
                let message = pg_error_message(ctx, &e);
                // With nothing succeeding since, this error follows from the first.
                let Some(first) = slot.as_ref().filter(|f| !f.followed_by_success) else {
                    *slot = Some(Failure {
                        message: message.clone(),
                        followed_by_success: false,
                    });
                    return Err(Error::runtime(message));
                };
                // Postgres then says only that the transaction is aborted. Adding why keeps
                // `SQLSTATE 40001` where a retry loop looks for it.
                Err(Error::runtime(
                    if has_sqlstate(&e, IN_FAILED_SQL_TRANSACTION) {
                        format!("{message} ({})", first.message)
                    } else {
                        message
                    },
                ))
            }
        }
    }

    fn failure_slot(&self) -> std::sync::MutexGuard<'_, Option<Failure>> {
        // The slot holds a plain value, so a poisoned lock is still usable.
        self.failure
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub(crate) async fn exec(
        &self,
        _lua: &Lua,
        sql: String,
        params: Vec<Value>,
    ) -> mlua::Result<super::ExecResult> {
        let mut slot = self.slot.lock().await;
        let query = script_query(&sql, &params)?;
        let mut tx = slot.start_statement()?;
        let outcome = query.execute(&mut *tx).await;
        *slot = Slot::Open(tx);
        let res = self.track("lur.db.tx exec", outcome)?;
        Ok(super::ExecResult {
            rows_affected: res.rows_affected(),
            last_insert_id: 0,
        })
    }

    pub(crate) async fn query(
        &self,
        lua: &Lua,
        sql: String,
        params: Vec<Value>,
    ) -> mlua::Result<Table> {
        let mut slot = self.slot.lock().await;
        let query = script_query(&sql, &params)?;
        let mut tx = slot.start_statement()?;
        let outcome = query.fetch_all(&mut *tx).await;
        *slot = Slot::Open(tx);
        let rows = self.track("lur.db.tx query", outcome)?;
        let out = lua.create_table()?;
        for (i, row) in rows.iter().enumerate() {
            out.raw_set(i as i64 + 1, read_row(lua, row)?)?;
        }
        Ok(out)
    }

    pub(crate) async fn commit(&self) -> mlua::Result<()> {
        let mut slot = self.slot.lock().await;
        match std::mem::replace(&mut *slot, Slot::Finished) {
            Slot::Open(tx) => self.commit_open(tx).await,
            Slot::Cancelled => Err(cancelled()),
            Slot::Finished => Ok(()),
        }
    }

    async fn commit_open(&self, mut tx: sqlx::Transaction<'static, Postgres>) -> mlua::Result<()> {
        // An error from here on drops `tx`, which rolls back.
        let failure = self.failure_slot().take();
        if let Some(failure) = failure {
            ensure_committable(&mut tx, &failure.message).await?;
        }
        tx.commit()
            .await
            .map_err(|e| map_pg_error("lur.db.tx: commit", &e))
    }

    pub(crate) async fn rollback(&self) {
        let mut slot = self.slot.lock().await;
        if let Slot::Open(tx) = std::mem::replace(&mut *slot, Slot::Finished) {
            let _ = tx.rollback().await;
        }
    }
}

/// Postgres answers `COMMIT` of an aborted transaction by rolling back without
/// an error, so ask first: `SAVEPOINT` is refused if the transaction is aborted.
async fn ensure_committable(conn: &mut sqlx::PgConnection, cause: &str) -> mlua::Result<()> {
    let Err(e) = sqlx::query("SAVEPOINT lur_probe").execute(conn).await else {
        return Ok(());
    };
    if !has_sqlstate(&e, IN_FAILED_SQL_TRANSACTION) {
        return Err(map_pg_error("lur.db.tx: commit", &e));
    }
    Err(Error::runtime(format!(
        "lur.db.tx: transaction was aborted by an earlier error and rolled back ({cause})"
    )))
}

/// True when no live row exists for `key`.
async fn cas_expect_absent(pool: &PgPool, key: String, now: i64) -> mlua::Result<bool> {
    let row = sqlx::query(
        "SELECT 1 FROM lur_kv WHERE key = $1 \
         AND (expires_at IS NULL OR expires_at > $2)",
    )
    .bind(key)
    .bind(now)
    .fetch_optional(pool)
    .await
    .map_err(|e| Error::runtime(format!("lur.kv.cas: {e}")))?;
    Ok(row.is_none())
}

struct CasUpdate {
    key: String,
    expected: Vec<u8>,
    new: Vec<u8>,
    expires_at: Option<i64>,
    now: i64,
}

/// Replaces a live bytes value equal to `expected`.
async fn cas_replace(pool: &PgPool, update: CasUpdate) -> mlua::Result<bool> {
    let res = sqlx::query(
        "UPDATE lur_kv SET kind = 0, bytes = $1, num = NULL, \
           expires_at = COALESCE($2, expires_at) \
         WHERE key = $3 AND kind = 0 AND bytes = $4 \
         AND (expires_at IS NULL OR expires_at > $5)",
    )
    .bind(update.new)
    .bind(update.expires_at)
    .bind(update.key)
    .bind(update.expected)
    .bind(update.now)
    .execute(pool)
    .await
    .map_err(|e| Error::runtime(format!("lur.kv.cas: {e}")))?;
    Ok(res.rows_affected() == 1)
}

/// Deletes a live bytes value equal to `expected`.
async fn cas_delete(pool: &PgPool, key: String, expected: Vec<u8>, now: i64) -> mlua::Result<bool> {
    let res = sqlx::query(
        "DELETE FROM lur_kv WHERE key = $1 AND kind = 0 AND bytes = $2 \
         AND (expires_at IS NULL OR expires_at > $3)",
    )
    .bind(key)
    .bind(expected)
    .bind(now)
    .execute(pool)
    .await
    .map_err(|e| Error::runtime(format!("lur.kv.cas: {e}")))?;
    Ok(res.rows_affected() == 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Unique within this process only (nextest runs one test per process).
    fn unique_table() -> String {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        format!("lur_cancel_{}", N.fetch_add(1, Ordering::Relaxed))
    }

    // One-connection pool; None (skip) when Postgres is unreachable, except in CI.
    async fn pg_max1() -> Option<PgBackend> {
        use std::time::Duration;
        let url = std::env::var("LUR_TEST_PG_URL")
            .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/postgres".to_string());
        let Ok(opts) = PgConnectOptions::from_str(&url) else {
            return None;
        };
        let Ok(pool) = session::pool_options()
            .max_connections(1)
            .acquire_timeout(Duration::from_secs(2))
            .connect_with(opts)
            .await
        else {
            assert!(
                std::env::var("CI").is_err(),
                "CI: Postgres unreachable but CI must provision it"
            );
            eprintln!("skipping PG test: Postgres unreachable (start it: docker compose up -d)");
            return None;
        };
        Some(PgBackend {
            pool,
            purge: PurgeClock::default(),
        })
    }

    #[test]
    fn pg_a_connection_is_reset_and_reused() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let Some(backend) = pg_max1().await else {
                return;
            };
            let lua = Lua::new();
            let backend_pid = || async {
                let rows = backend
                    .query(&lua, "SELECT pg_backend_pid() AS pid".to_owned(), vec![])
                    .await
                    .unwrap();
                let row: Table = rows.get(1).unwrap();
                row.get::<i64>("pid").unwrap()
            };
            let first = backend_pid().await;

            backend
                .exec(&lua, "SET application_name = 'altered'".to_owned(), vec![])
                .await
                .unwrap();
            assert_eq!(backend_pid().await, first, "a reset connection is kept");

            // More statements than the driver caches, one that cannot be prepared, and a
            // rolled back transaction: none of them is a leftover.
            for i in 0..120 {
                let sql = format!("SELECT {i} AS n");
                backend.query(&lua, sql, vec![]).await.unwrap();
            }
            let invalid = "SELECT * FROM lur_no_such_table".to_owned();
            assert!(backend.query(&lua, invalid, vec![]).await.is_err());
            let tx = backend.begin().await.unwrap();
            let sql = "SELECT 1 AS rolled_back".to_owned();
            tx.query(&lua, sql, vec![]).await.unwrap();
            tx.rollback().await;
            assert_eq!(backend_pid().await, first, "statement churn keeps it");

            backend
                .exec(&lua, "PREPARE kept AS SELECT 1".to_owned(), vec![])
                .await
                .unwrap();
            assert_ne!(backend_pid().await, first, "SQL PREPARE closes it");
        });
    }

    #[test]
    fn pg_deallocating_in_one_call_does_not_fail_a_later_tx() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let Some(backend) = pg_max1().await else {
                return;
            };
            let lua = Lua::new();
            let sql = "SELECT 1 AS reused".to_owned();
            for drop in ["DEALLOCATE ALL", "DISCARD ALL"] {
                backend.query(&lua, sql.clone(), vec![]).await.unwrap();
                backend.exec(&lua, drop.to_owned(), vec![]).await.unwrap();
                let tx = backend.begin().await.unwrap();
                let reused = tx.query(&lua, sql.clone(), vec![]).await;
                tx.rollback().await;
                assert!(reused.is_ok(), "after {drop}: {reused:?}");
            }
        });
    }

    #[test]
    fn pg_a_connection_lost_while_idle_is_replaced() {
        use sqlx::ConnectOptions;

        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let Some(backend) = pg_max1().await else {
                return;
            };
            let lua = Lua::new();
            let sql = "SELECT pg_backend_pid() AS pid".to_owned();
            let rows = backend.query(&lua, sql.clone(), vec![]).await.unwrap();
            let pid: i64 = rows.get::<Table>(1).unwrap().get("pid").unwrap();

            let mut other = backend.pool.connect_options().connect().await.unwrap();
            sqlx::query("SELECT pg_terminate_backend($1::int)")
                .bind(pid)
                .execute(&mut other)
                .await
                .unwrap();
            tokio::time::sleep(std::time::Duration::from_millis(1500)).await;

            let replaced = backend.query(&lua, sql, vec![]).await;
            assert!(replaced.is_ok(), "{replaced:?}");
        });
    }

    // Dropping an unfinished tx rolls back before the connection is reused.
    #[test]
    fn pg_dropped_tx_rolls_back() {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(async {
            let Some(backend) = pg_max1().await else {
                return;
            };
            let lua = Lua::new();
            let t = unique_table();

            // A failed earlier run may have left the table.
            backend
                .exec(&lua, format!("DROP TABLE IF EXISTS {t}"), vec![])
                .await
                .unwrap();
            backend
                .exec(&lua, format!("CREATE TABLE {t} (x INT)"), vec![])
                .await
                .unwrap();

            let tx = backend.begin().await.unwrap();
            tx.exec(&lua, format!("INSERT INTO {t} (x) VALUES (1)"), vec![])
                .await
                .unwrap();
            drop(tx); // simulate a future cancelled mid-transaction

            // Unfixed, the reused connection is still in the tx and sees the row.
            let rows = backend
                .query(&lua, format!("SELECT x FROM {t}"), vec![])
                .await
                .unwrap();
            assert_eq!(
                rows.raw_len(),
                0,
                "row from the cancelled tx must be rolled back"
            );

            backend
                .exec(&lua, format!("DROP TABLE {t}"), vec![])
                .await
                .unwrap();
        });
    }
}
