//! The in-memory database that `--db :memory:` (or a `file:` URI selecting memory) opens, and
//! the spellings of `--db` that decide it.
//!
//! One database per [`MemoryDb`], that is per `RuntimeConfig`: every connection of every pool
//! built from it, so every VM of `lur serve`, sees the same tables. Its size is capped at
//! `--memory`, but never above [`MAX_SIZE_LIMIT`] (just under 2 GiB); with `--memory 0`
//! `SQLite`'s own limit of 1 GiB applies.
//!
//! Safety: the one call on the raw handle is made while sqlx's handle lock is held.
//!
//! ## Design notes
//!
//! - **`SQLite`'s `memdb` VFS, not `:memory:`.** A plain `:memory:` database is private to the
//!   connection that opened it, and the pool opens many, so each would start empty. `memdb`
//!   names one database that all of them open. Rejected: a pool of one connection, because the
//!   pool closes a connection that script SQL changed (see `lockdown`), and that would drop the
//!   data with it.
//! - **A shared cache is not used**, though `file::memory:?cache=shared` is the usual way to
//!   share a memory database. `SQLite` then fails a reader with `SQLITE_LOCKED` while another
//!   connection of the cache writes, and sqlx makes that call wait for the writer's transaction
//!   to end. A `lur.db.tx` body that calls `lur.db.query` waits for that call, so the two wait
//!   on each other and nothing can see it. `memdb` gives the reader `SQLITE_BUSY` instead,
//!   which `busy_timeout` bounds. Rejected: `read_uncommitted`, which only helps readers and
//!   shows them uncommitted rows.
//! - **A keeper connection.** `SQLite` frees a `memdb` database when its last connection
//!   closes, and the pool closes connections: when idle, and when script SQL changed them. The
//!   keeper, never used for SQL, keeps the data alive for as long as the [`MemoryDb`] lives.
//!   It also sets the size limit, which belongs to the database, so script SQL cannot lift it
//!   as it could `PRAGMA max_page_count`.
//! - **Every spelling of memory opens this database**, so `:memory:` and
//!   `file:m?mode=memory&cache=shared` mean the same: what the script wants is a database that
//!   lives as long as the process. A name in a URI is not kept: two URIs naming two memory
//!   databases still open one.
//! - **A shared cache on a file database is refused.** It has the same wait cycle, and no
//!   option makes it fail instead.
//! - **No concurrency between a writer and anything else.** A `memdb` database has no WAL: while
//!   one connection holds a write transaction, every other connection, readers too, waits for
//!   the 5 s busy timeout and then fails with `database is locked`. A call made while a
//!   transaction of its own script is open fails the same way. A read, `kv.set` and
//!   `kv.delete` fail after about 5 s. A write that `retry_busy` repeats (`db.exec`,
//!   `kv.incr`, `kv.add`, `kv.expire`, and beginning another transaction) fails after about
//!   25 to 27 s. A `lur.kv` call inside a `kv.update` transform is refused at once, so it does
//!   not wait.
//! - **Not through `lockdown`.** The keeper runs no script SQL, so it needs no authorizer.

#![allow(unsafe_code)]

use std::ffi::c_char;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use libsqlite3_sys as ffi;
use sqlx::ConnectOptions;
use sqlx::sqlite::{SqliteConnectOptions, SqliteConnection, SqliteJournalMode};
use tokio::sync::Mutex;

/// What a `--db` value asks `SQLite` for.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Spelling {
    /// `:memory:`, or a `file:` URI with `mode=memory`, `vfs=memdb` or the name `:memory:`.
    Memory,
    /// A `file:` URI with `cache=shared` that names a file.
    SharedCacheFile,
    /// A path, or a URI that names a file.
    File,
}

pub(crate) fn spelling(path: &Path) -> Spelling {
    let Some(name) = path.to_str() else {
        return Spelling::File;
    };
    if name == ":memory:" {
        return Spelling::Memory;
    }
    // Only a `file:` prefix makes `SQLite` read the rest as a URI.
    let Some(uri) = name.strip_prefix("file:").map(Uri::parse) else {
        return Spelling::File;
    };
    if uri.path == ":memory:" || uri.mode == "memory" || uri.vfs == "memdb" {
        return Spelling::Memory;
    }
    if uri.cache == "shared" {
        return Spelling::SharedCacheFile;
    }
    Spelling::File
}

/// The parts of a `file:` URI that decide [`Spelling`]. `SQLite` takes the last of a
/// parameter given twice. A part that is not given is empty.
#[derive(Default)]
struct Uri {
    path: String,
    mode: String,
    vfs: String,
    cache: String,
}

impl Uri {
    /// `rest` is what follows `file:`.
    fn parse(rest: &str) -> Self {
        let path_end = rest.find(['?', '#']).unwrap_or(rest.len());
        let (path, tail) = rest.split_at(path_end);
        let query = tail
            .strip_prefix('?')
            .and_then(|query| query.split('#').next())
            .unwrap_or_default();
        let mut uri = Self {
            path: percent_decode(path),
            ..Self::default()
        };
        for parameter in query.split('&') {
            let (key, value) = parameter.split_once('=').unwrap_or((parameter, ""));
            let value = percent_decode(value);
            match percent_decode(key).as_str() {
                "mode" => uri.mode = value,
                "vfs" => uri.vfs = value,
                "cache" => uri.cache = value,
                _ => {}
            }
        }
        uri
    }
}

/// Decode `%XX` as `SQLite` does: a malformed escape stays as it is, and `%00` ends the text.
fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let escaped = match bytes.get(i..i + 3) {
            Some([b'%', high, low]) => hex_digit(*high).zip(hex_digit(*low)),
            _ => None,
        };
        let Some((high, low)) = escaped else {
            decoded.push(bytes[i]);
            i += 1;
            continue;
        };
        if high == 0 && low == 0 {
            break;
        }
        decoded.push(high << 4 | low);
        i += 3;
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

fn hex_digit(digit: u8) -> Option<u8> {
    char::from(digit)
        .to_digit(16)
        .and_then(|value| u8::try_from(value).ok())
}

/// Gives each [`MemoryDb`] a name of its own, as `memdb` names are shared by the process.
static NEXT_DATABASE: AtomicU64 = AtomicU64::new(0);

/// The in-memory database of one `RuntimeConfig`. It lives until the last handle is dropped.
#[derive(Debug)]
pub struct MemoryDb {
    /// `memdb` shares a database by name only when the name begins with `/`.
    name: String,
    keeper: Mutex<Option<SqliteConnection>>,
}

impl Default for MemoryDb {
    fn default() -> Self {
        let number = NEXT_DATABASE.fetch_add(1, Ordering::Relaxed);
        Self {
            name: format!("/lur-memory-{number}"),
            keeper: Mutex::new(None),
        }
    }
}

impl MemoryDb {
    /// Options for a connection to the database. The first call creates it, with a size
    /// limit of `limit` bytes (0: `SQLite`'s own).
    pub(crate) async fn connect_options(&self, limit: usize) -> sqlx::Result<SqliteConnectOptions> {
        let options = SqliteConnectOptions::new()
            .filename(&self.name)
            .vfs("memdb")
            .create_if_missing(true)
            // `memdb` has no WAL, and its journal is not worth a file.
            .journal_mode(SqliteJournalMode::Memory);
        let mut keeper = self.keeper.lock().await;
        if keeper.is_none() {
            let mut connection = options.connect().await?;
            limit_size(&mut connection, limit).await?;
            *keeper = Some(connection);
        }
        Ok(options)
    }
}

/// The largest size limit that works: `SQLite` grows the store to twice what a write needs, up
/// to the limit, and its allocator refuses a request above this (`SQLITE_MAX_ALLOCATION_SIZE`).
/// Past it, a database that nears 1 GiB fails with `disk I/O error`, not `database or disk is
/// full`.
const MAX_SIZE_LIMIT: i64 = 2_147_483_391;

/// The limit to give `SQLite` for a cap of `limit` bytes.
fn size_limit(limit: usize) -> i64 {
    i64::try_from(limit).map_or(MAX_SIZE_LIMIT, |bytes| bytes.min(MAX_SIZE_LIMIT))
}

/// Keep the database that `connection` has open from growing past `limit` bytes (at most
/// [`MAX_SIZE_LIMIT`]); 0 keeps `SQLite`'s own limit.
async fn limit_size(connection: &mut SqliteConnection, limit: usize) -> sqlx::Result<()> {
    if limit == 0 {
        return Ok(());
    }
    let mut size = size_limit(limit);
    let mut handle = connection.lock_handle().await?;
    // SAFETY: the handle is this connection's open handle, which `handle` keeps sqlx off.
    // `size` outlives the call; `SQLITE_FCNTL_SIZE_LIMIT` reads and writes one `i64` there.
    let result = unsafe {
        ffi::sqlite3_file_control(
            handle.as_raw_handle().as_ptr(),
            c"main".as_ptr().cast::<c_char>(),
            ffi::SQLITE_FCNTL_SIZE_LIMIT,
            (&raw mut size).cast(),
        )
    };
    if result != ffi::SQLITE_OK {
        return Err(sqlx::Error::Configuration(
            "SQLite did not accept a size limit for the in-memory database".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spell(name: &str) -> Spelling {
        spelling(Path::new(name))
    }

    #[test]
    fn memory_is_recognised_in_every_form_sqlite_accepts() {
        for name in [
            ":memory:",
            "file::memory:",
            "file::memory:?cache=shared",
            "file:%3Amemory%3A",
            "file:%3amemory%3a?cache=private",
            "file:m?mode=memory",
            "file:m?mode=memory&cache=shared",
            "file:m?cache=shared&mode=memory",
            "file:/some/dir/x.db?mode=memory",
            "file:/m?vfs=memdb",
            "file:m?mo%64e=memory",
            "file:m?mode=ro&mode=memory",
            "file:?mode=memory",
            // `%00` ends the path in `SQLite`.
            "file:%3Amemory%3A%00x.db?mode=rwc",
        ] {
            assert_eq!(spell(name), Spelling::Memory, "{name}");
        }
    }

    #[test]
    fn a_name_that_only_looks_like_memory_is_a_file() {
        for name in [
            "memory",
            "memory.db",
            "mode=memory",
            "x?mode=memory",
            ":memory",
            ":memory:x",
            "file:memory.db",
            "file:m?mode=rwc",
            "file:m?mode=memory&mode=rwc",
            "file:m?vfs=unix",
            "file:m#?mode=memory",
            "file:m?x=1#mode=memory",
            "FILE::memory:",
            "",
        ] {
            assert_eq!(spell(name), Spelling::File, "{name}");
        }
    }

    #[test]
    fn a_shared_cache_is_refused_on_a_file_only() {
        assert_eq!(spell("file:x.db?cache=shared"), Spelling::SharedCacheFile);
        assert_eq!(
            spell("file:x.db?mode=rwc&cache=shared"),
            Spelling::SharedCacheFile
        );
        assert_eq!(
            spell("file:x.db?cache=shared&cache=private"),
            Spelling::File
        );
        assert_eq!(spell("file:x.db?cache=private"), Spelling::File);
        assert_eq!(spell("file::memory:?cache=shared"), Spelling::Memory);
    }

    #[test]
    fn percent_decode_follows_sqlite() {
        assert_eq!(percent_decode("a%2Fb%2fc"), "a/b/c");
        assert_eq!(percent_decode("100%"), "100%");
        assert_eq!(percent_decode("%zz%4"), "%zz%4");
        assert_eq!(percent_decode("a%00b"), "a");
        assert_eq!(percent_decode("%e3%81%82"), "\u{3042}");
    }

    #[test]
    fn a_size_limit_is_kept_under_what_the_allocator_accepts() {
        assert_eq!(size_limit(1), 1);
        assert_eq!(size_limit(64 << 20), 64 << 20);
        assert_eq!(size_limit(1 << 30), 1 << 30);
        assert_eq!(size_limit(2_147_483_391), MAX_SIZE_LIMIT);
        assert_eq!(size_limit(2_147_483_392), MAX_SIZE_LIMIT);
        assert_eq!(size_limit(usize::MAX), MAX_SIZE_LIMIT);
    }

    #[test]
    fn each_database_has_a_name_of_its_own() {
        let first = MemoryDb::default();
        let second = MemoryDb::default();
        assert_ne!(first.name, second.name);
        assert!(first.name.starts_with('/'));
    }
}
