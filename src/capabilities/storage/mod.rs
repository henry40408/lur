//! Storage backend seam: keeps `db.rs`/`kv.rs` backend-neutral. The `--db`
//! scheme picks `SQLite` or `Postgres`; a `SQLite` value that names memory picks the
//! in-memory database (see `sqlite::memory`).
//!
//! ## Design notes
//!
//! - **Enum dispatch, not `dyn` trait.** Exactly two backends, one per deployment, no plugin
//!   model; no runtime backend switching. Promoting the enum to a trait later is mechanical.
//! - **No SQL translation.** Each backend uses its native dialect and placeholders (`?` is a
//!   jsonb operator in Postgres, so translating would be ambiguous).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, OnceLock};

use mlua::{Error, Function, Lua, Table, Value};

pub(crate) mod postgres;
pub(crate) mod sqlite;

use postgres::{PgBackend, PgTransaction};
pub use sqlite::MemoryDb;
use sqlite::{Spelling, SqliteBackend, SqliteTransaction};

/// Wall clock in epoch milliseconds; the only clock kv expiry uses, so every
/// backend agrees on "now" regardless of the database server's own clock.
pub(crate) fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// Absolute expiry for a relative `ttl_ms`, saturating instead of overflowing.
pub(crate) fn expiry_at(now: i64, ttl_ms: Option<i64>) -> Option<i64> {
    ttl_ms.map(|t| now.saturating_add(t))
}

/// Why an incr changed nothing: the call fails before anything is written.
pub(crate) enum IncrRefusal {
    /// The live value is not an integer counter.
    NotInteger,
    /// Adding the step would leave the `i64` range.
    Overflow,
}

impl IncrRefusal {
    pub(crate) fn into_error(self, voice: &str, key: &str) -> Error {
        match self {
            Self::NotInteger => {
                Error::runtime(format!("{voice}: existing value is not an integer"))
            }
            Self::Overflow => Error::runtime(format!(
                "{voice}: counter {key:?} would overflow the 64-bit integer range and was left unchanged"
            )),
        }
    }
}

/// The values a counter may hold so that adding `delta` stays inside the `i64` range.
/// Computed here in exact `i64` arithmetic, because `SQLite` turns an overflowing integer
/// sum into a `REAL` rather than failing.
pub(crate) fn counter_range_for_step(delta: i64) -> std::ops::RangeInclusive<i64> {
    // The branch keeps both subtractions in range: `MAX - delta` needs `delta >= 0` and
    // `MIN - delta` needs `delta < 0`.
    if delta >= 0 {
        i64::MIN..=i64::MAX - delta
    } else {
        i64::MIN - delta..=i64::MAX
    }
}

/// The new count from the `RETURNING` row of an incr upsert.
pub(crate) fn incr_count<R>(row: &R, voice: &str) -> mlua::Result<i64>
where
    R: sqlx::Row,
    usize: sqlx::ColumnIndex<R>,
    i64: for<'r> sqlx::Decode<'r, R::Database> + sqlx::Type<R::Database>,
{
    row.try_get::<i64, usize>(0)
        .map_err(|e| Error::runtime(format!("{voice}: {e}")))
}

/// Rate-limits the expired-row sweep that piggybacks on kv writes.
#[derive(Clone, Default)]
pub(crate) struct PurgeClock(Arc<AtomicI64>);

impl PurgeClock {
    const INTERVAL_MS: i64 = 3_600_000;

    /// Starts the interval at `now` (the sweep done when the pool opened).
    pub(crate) fn started(now: i64) -> Self {
        Self(Arc::new(AtomicI64::new(now)))
    }

    /// True at most once per interval; the winner claims the slot.
    pub(crate) fn due(&self, now: i64) -> bool {
        let last = self.0.load(Ordering::Relaxed);
        now - last >= Self::INTERVAL_MS
            && self
                .0
                .compare_exchange(last, now, Ordering::Relaxed, Ordering::Relaxed)
                .is_ok()
    }
}

/// Result of a write statement.
pub(crate) struct ExecResult {
    pub rows_affected: u64,
    pub last_insert_id: i64,
}

enum StorageTarget {
    Sqlite(PathBuf),
    SqliteMemory,
    Postgres(String),
}

impl StorageTarget {
    fn resolve(path: &Path) -> mlua::Result<Self> {
        if let Some(url) = path.to_str()
            && (url.starts_with("postgres://") || url.starts_with("postgresql://"))
        {
            return Ok(StorageTarget::Postgres(url.to_owned()));
        }
        match sqlite::spelling(path) {
            Spelling::Memory => Ok(StorageTarget::SqliteMemory),
            Spelling::File => Ok(StorageTarget::Sqlite(path.to_path_buf())),
            Spelling::SharedCacheFile => Err(Error::runtime(format!(
                "lur.db: opening {}: cache=shared is not supported (a call made inside \
                 lur.db.tx would wait for that transaction for ever)",
                path.display()
            ))),
        }
    }
}

/// Generates `async fn`s that forward to whichever variant of a two-variant enum is live.
macro_rules! forward_async {
    ($enum:ident { $first:ident, $second:ident } $(
        $(#[$meta:meta])*
        fn $name:ident(&self $(, $arg:ident: $ty:ty)*) -> $ret:ty;
    )*) => {$(
        $(#[$meta])*
        pub(crate) async fn $name(&self $(, $arg: $ty)*) -> $ret {
            match self {
                $enum::$first(inner) => inner.$name($($arg),*).await,
                $enum::$second(inner) => inner.$name($($arg),*).await,
            }
        }
    )*};
}

#[derive(Clone)]
pub(crate) enum Backend {
    Sqlite(SqliteBackend),
    Postgres(PgBackend),
}

impl Backend {
    /// `asked` is the script's `foreign_keys` option, `None` when it gave none.
    pub(crate) async fn begin(&self, asked: Option<ForeignKeys>) -> mlua::Result<Transaction> {
        match self {
            Backend::Sqlite(b) => Ok(Transaction::Sqlite(
                b.begin(asked.unwrap_or_default()).await?,
            )),
            Backend::Postgres(_) if asked.is_some() => Err(Error::runtime(
                "lur.db.tx: opts.foreign_keys is only supported on SQLite",
            )),
            Backend::Postgres(b) => Ok(Transaction::Postgres(b.begin().await?)),
        }
    }

    forward_async! {
        Backend { Sqlite, Postgres }

        fn exec(&self, lua: &Lua, sql: String, params: Vec<Value>) -> mlua::Result<ExecResult>;
        fn query(&self, lua: &Lua, sql: String, params: Vec<Value>) -> mlua::Result<Table>;
        fn kv_get(&self, lua: &Lua, key: String) -> mlua::Result<Value>;
        fn kv_set(&self, key: String, value: Vec<u8>, ttl_ms: Option<i64>) -> mlua::Result<()>;
        fn kv_delete(&self, key: String) -> mlua::Result<()>;
        fn kv_add(&self, key: String, value: Vec<u8>, ttl_ms: Option<i64>) -> mlua::Result<bool>;
        fn kv_cas(
            &self,
            key: String,
            expected: Option<Vec<u8>>,
            new: Option<Vec<u8>>,
            ttl_ms: Option<i64>
        ) -> mlua::Result<bool>;
        fn kv_incr(
            &self,
            voice: &'static str,
            key: String,
            delta: i64,
            ttl: Option<Ttl>
        ) -> mlua::Result<i64>;
        /// `false` when the key is absent or already expired.
        fn kv_expire(&self, key: String, ttl_ms: i64) -> mlua::Result<bool>;
        /// `None`: absent/expired. `Some(None)`: no expiry. `Some(Some(ms))`: remaining.
        fn kv_ttl(&self, key: String) -> mlua::Result<Option<Option<i64>>>;
        fn kv_update(
            &self,
            lua: &Lua,
            key: String,
            func: Function,
            ttl_ms: Option<i64>
        ) -> mlua::Result<Value>;
    }
}

/// `ttl_ms` for `kv_incr`, with its renew mode.
#[derive(Clone, Copy)]
pub(crate) struct Ttl {
    pub ms: i64,
    /// Reset the expiry on every call, not only when the key has none.
    pub renew: bool,
}

/// When a transaction's foreign keys are checked.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum ForeignKeys {
    /// By each statement, with `ON DELETE` and `ON UPDATE` actions.
    #[default]
    Enforced,
    /// Only before the commit; no actions run. `SQLite` only.
    CheckedAtCommit,
}

/// A write transaction over some backend.
pub(crate) enum Transaction {
    Sqlite(SqliteTransaction),
    Postgres(PgTransaction),
}

impl Transaction {
    forward_async! {
        Transaction { Sqlite, Postgres }

        fn exec(&self, lua: &Lua, sql: String, params: Vec<Value>) -> mlua::Result<ExecResult>;
        fn query(&self, lua: &Lua, sql: String, params: Vec<Value>) -> mlua::Result<Table>;
        fn commit(&self) -> mlua::Result<()>;
        fn rollback(&self) -> ();
    }
}

/// Which database `lur.db` and `lur.kv` open.
pub(crate) struct StorageConfig {
    pub path: Option<PathBuf>,
    /// What a `--db` that names memory opens; shared by every VM built from one config.
    pub memory: Arc<MemoryDb>,
    /// Size limit in bytes of that database when it is created; 0 for `SQLite`'s own.
    pub memory_limit: usize,
}

/// Backend handle shared by `lur.db` and `lur.kv`, opened on first use.
#[derive(Clone)]
pub(crate) struct Shared {
    cell: Arc<OnceLock<Backend>>,
    path: Arc<Option<PathBuf>>,
    memory: Arc<MemoryDb>,
    memory_limit: usize,
}

impl Shared {
    pub(crate) fn new(config: StorageConfig) -> Self {
        Self {
            cell: Arc::new(OnceLock::new()),
            path: Arc::new(config.path),
            memory: config.memory,
            memory_limit: config.memory_limit,
        }
    }

    pub(crate) async fn ensure(&self) -> mlua::Result<Backend> {
        if let Some(b) = self.cell.get() {
            return Ok(b.clone());
        }
        let path =
            self.path.as_ref().as_ref().ok_or_else(|| {
                Error::runtime("lur.db: no database configured; pass --db <path>")
            })?;
        let backend = match StorageTarget::resolve(path)? {
            StorageTarget::Sqlite(p) => Backend::Sqlite(SqliteBackend::open(&p).await?),
            StorageTarget::SqliteMemory => {
                Backend::Sqlite(SqliteBackend::open_memory(&self.memory, self.memory_limit).await?)
            }
            StorageTarget::Postgres(url) => Backend::Postgres(PgBackend::open(&url).await?),
        };
        let _ = self.cell.set(backend);
        Ok(self.cell.get().expect("backend just set").clone())
    }
}

#[cfg(test)]
impl Shared {
    /// Wrap an already-open backend for tests that need a specific pool config.
    pub(crate) fn from_backend(backend: Backend) -> Self {
        let cell = Arc::new(OnceLock::new());
        let _ = cell.set(backend);
        Self {
            cell,
            path: Arc::new(None),
            memory: Arc::default(),
            memory_limit: 0,
        }
    }
}

/// Single-connection `SQLite` backend for `db.rs` cancellation tests.
#[cfg(test)]
pub(crate) async fn sqlite_max1_backend(dir: &std::path::Path) -> Backend {
    Backend::Sqlite(sqlite::max1_backend(dir).await)
}

#[cfg(test)]
mod tests {
    use super::counter_range_for_step;

    #[test]
    fn counter_range_admits_exactly_the_values_whose_sum_fits() {
        let edges = [
            i64::MIN,
            i64::MIN + 1,
            -1_000,
            -1,
            0,
            1,
            1_000,
            i64::MAX - 1,
            i64::MAX,
        ];
        for delta in edges {
            let range = counter_range_for_step(delta);
            for value in edges {
                assert_eq!(
                    range.contains(&value),
                    value.checked_add(delta).is_some(),
                    "{value} + {delta}"
                );
            }
        }
    }
}
