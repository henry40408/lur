//! What script SQL may not do on a `SQLite` connection `lur` opens. `open_pool` applies this
//! to every connection before the pool hands it out.
//!
//! Refused: `ATTACH`, `DETACH`, `VACUUM INTO` a named file and the pragmas in
//! `REFUSED_PRAGMAS`. The `fts3_tokenizer` function is removed. Defensive mode is on. Plain
//! `VACUUM` works.
//!
//! Safety: setup calls go to the connection's raw handle while sqlx's handle lock is held.
//! The authorizer reads its arguments only during the call, and otherwise only queries the
//! calling connection's state.
//!
//! ## Design notes
//!
//! - **An authorizer, not SQL text checks.** `SQLite` consults it while compiling each
//!   statement, including those reached through views, triggers and `pragma_*` table-valued
//!   functions, so spelling, comments and bound parameters make no difference. A refused
//!   pragma is refused by name, reads too.
//! - **`fts3_tokenizer` is removed, not refused by the authorizer**, which is not consulted
//!   about every expression (a column default, for one). FTS3 and FTS4 tables do not use the
//!   SQL function.
//! - **`VACUUM` attaches a scratch database.** It runs its own `ATTACH` with an empty file name
//!   and defensive mode lifted, which no script statement can have; that is how it is told
//!   apart. This rests on `SQLite` internals; `tests/db_restrictions.rs` catches an upgrade
//!   that changes them. Rejected: an attached-database limit of zero, which also stops plain
//!   `VACUUM`.
//! - **`VACUUM INTO ''` is allowed.** It copies into a temporary database that `SQLite` names
//!   itself and deletes at once. Rejected: telling it apart from plain `VACUUM`, which needs
//!   the scratch database's schema name and transaction state, both private to `SQLite`.
//! - **Which pragmas.** Refused are those that act on the whole process or name a place on the
//!   filesystem: `temp_store_directory` and `data_store_directory` (a process-wide directory;
//!   the latter exists in Windows builds only), `lock_proxy_file` (a lock file at any path;
//!   Apple builds), `soft_heap_limit` and `hard_heap_limit` (process-wide memory limits), and
//!   `threads` (lets a connection start OS threads in the host process). The rest stay: they
//!   act on the connection or on the `--db` database itself. Defensive mode already ignores
//!   writes to `writable_schema` and `schema_version`, and `journal_mode = OFF`.
//! - **Fail closed.** If setup fails, the pool closes the connection and retries until its
//!   acquire timeout.
//! - **Known limitation:** `VACUUM temp INTO …` succeeds without writing anything; `SQLite`
//!   skips the `temp` schema before it would consult the authorizer.

#![allow(unsafe_code)]

use std::ffi::{CStr, c_char, c_int, c_void};

use libsqlite3_sys as ffi;
use sqlx::sqlite::SqliteConnection;

const REFUSED_PRAGMAS: [&str; 6] = [
    "data_store_directory",
    "hard_heap_limit",
    "lock_proxy_file",
    "soft_heap_limit",
    "temp_store_directory",
    "threads",
];

/// Every argument count `SQLite` defines `fts3_tokenizer` for.
const TOKENIZER_FUNCTION_ARITIES: [c_int; 2] = [1, 2];

/// Restrict a freshly opened connection. On error the connection must not be used.
pub(super) async fn apply(conn: &mut SqliteConnection) -> sqlx::Result<()> {
    let mut handle = conn.lock_handle().await?;
    let db = handle.as_raw_handle().as_ptr();
    // SAFETY: `db` is this connection's open handle, and `handle` keeps sqlx off it until
    // these calls have returned.
    unsafe {
        enable_defensive_mode(db)?;
        remove_tokenizer_function(db)?;
        install_authorizer(db)
    }
}

/// # Safety
/// `db` must be an open connection.
unsafe fn enable_defensive_mode(db: *mut ffi::sqlite3) -> sqlx::Result<()> {
    // SAFETY: the caller's contract.
    match unsafe { defensive_mode(db, 1) } {
        Some(true) => Ok(()),
        _ => Err(setup_error("defensive mode")),
    }
}

/// Turn defensive mode on (`request` 1) or only read it (-1). Returns the resulting state,
/// or `None` if `SQLite` rejects the call.
///
/// # Safety
/// `db` must be an open connection.
unsafe fn defensive_mode(db: *mut ffi::sqlite3, request: c_int) -> Option<bool> {
    let mut enabled: c_int = 0;
    // SAFETY: the caller's contract; this option takes an `int` and an `int *`.
    let rc = unsafe {
        ffi::sqlite3_db_config(
            db,
            ffi::SQLITE_DBCONFIG_DEFENSIVE,
            request,
            &raw mut enabled,
        )
    };
    (rc == ffi::SQLITE_OK).then_some(enabled != 0)
}

/// # Safety
/// `db` must be an open connection with no statement running.
unsafe fn remove_tokenizer_function(db: *mut ffi::sqlite3) -> sqlx::Result<()> {
    for arity in TOKENIZER_FUNCTION_ARITIES {
        // SAFETY: the caller's contract; the name is NUL-terminated. Registering a function
        // without any callback deletes it, and then no pointer is kept.
        let rc = unsafe {
            ffi::sqlite3_create_function_v2(
                db,
                c"fts3_tokenizer".as_ptr(),
                arity,
                ffi::SQLITE_UTF8,
                std::ptr::null_mut(),
                None,
                None,
                None,
                None,
            )
        };
        if rc != ffi::SQLITE_OK {
            return Err(setup_error("the removal of fts3_tokenizer"));
        }
    }
    Ok(())
}

/// # Safety
/// `db` must be an open connection.
unsafe fn install_authorizer(db: *mut ffi::sqlite3) -> sqlx::Result<()> {
    // SAFETY: the caller's contract. `authorize` gets `db` back as its context, and `SQLite`
    // calls it only on behalf of that connection, so never after it is closed.
    let rc = unsafe { ffi::sqlite3_set_authorizer(db, Some(authorize), db.cast()) };
    if rc != ffi::SQLITE_OK {
        return Err(setup_error("the authorizer"));
    }
    Ok(())
}

fn setup_error(what: &str) -> sqlx::Error {
    sqlx::Error::Configuration(format!("SQLite did not accept {what}").into())
}

/// Allow or deny one action of a statement being compiled. `SQLite`'s C API fixes the
/// signature. Must not panic: it is called from C.
unsafe extern "C" fn authorize(
    context: *mut c_void,
    action: c_int,
    first: *const c_char,
    _second: *const c_char,
    _schema: *const c_char,
    _view_or_trigger: *const c_char,
) -> c_int {
    let db = context.cast::<ffi::sqlite3>();
    // SAFETY: `db` is the open connection making this call (see `install_authorizer`), and
    // `first` is null or a NUL-terminated string that outlives the call.
    let permitted = unsafe {
        match action {
            ffi::SQLITE_ATTACH => is_vacuum_scratch(db, text(first)),
            ffi::SQLITE_DETACH => false,
            ffi::SQLITE_PRAGMA => text(first).is_some_and(is_permitted_pragma),
            _ => true,
        }
    };
    if permitted {
        ffi::SQLITE_OK
    } else {
        ffi::SQLITE_DENY
    }
}

/// # Safety
/// `ptr` must be null or a NUL-terminated string that outlives `'a`.
unsafe fn text<'a>(ptr: *const c_char) -> Option<&'a CStr> {
    // SAFETY: non-null here; the rest is the caller's contract.
    (!ptr.is_null()).then(|| unsafe { CStr::from_ptr(ptr) })
}

fn is_permitted_pragma(name: &CStr) -> bool {
    !REFUSED_PRAGMAS
        .iter()
        .any(|refused| name.to_bytes().eq_ignore_ascii_case(refused.as_bytes()))
}

/// Whether an `ATTACH` of `file` is `VACUUM`'s own. `file` is `None` when the statement
/// computes or binds the name instead of spelling it out.
///
/// # Safety
/// `db` must be an open connection.
unsafe fn is_vacuum_scratch(db: *mut ffi::sqlite3, file: Option<&CStr>) -> bool {
    // SAFETY: the caller's contract.
    file.is_some_and(CStr::is_empty) && unsafe { defensive_mode(db, -1) } == Some(false)
}
