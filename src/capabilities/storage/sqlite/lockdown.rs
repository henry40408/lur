//! What script SQL may not do on a `SQLite` connection `lur` opens, and when such a
//! connection may be used again. `open_pool` applies this to every connection before the pool
//! hands it out.
//!
//! Refused: `ATTACH`, `DETACH`, `VACUUM INTO` a named file, the pragmas in `REFUSED_PRAGMAS`,
//! transaction statements, savepoint statements outside a `lur` transaction, and setting
//! `foreign_keys` inside one. The `fts3_tokenizer` function is removed. Defensive mode is on.
//! Plain `VACUUM` works.
//!
//! A connection returns to the pool only if no transaction is open on it and script SQL left
//! no setting or temporary object behind; otherwise the pool closes it.
//!
//! Safety: calls on the raw handle are made while sqlx's handle lock is held. The authorizer
//! reads its string arguments only during the call. Its context is owned by the connection
//! itself, and otherwise it only queries that connection's state.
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
//! - **Only `lur` begins and ends transactions.** A script's own `BEGIN` would outlive its
//!   call on a pooled connection, and its `COMMIT` inside `db.tx` would split the transaction.
//!   `VACUUM` runs its own `BEGIN`, told apart like its `ATTACH`. `FTS3`'s `optimize` function
//!   opens a savepoint named `fts3`, so that name is also allowed while a statement is running,
//!   which none is when a script's own statement is compiled. Rejected: allowing the name
//!   anywhere, which gives scripts a transaction under it.
//! - **`foreign_keys` is refused inside a transaction**, where `SQLite` silently ignores it: a
//!   script that then rebuilds a referenced table would run its `ON DELETE` actions.
//!   `db.tx`'s `foreign_keys` option sets it before the transaction begins.
//! - **Discard, don't reset.** Restoring a connection by hand would have to track every
//!   setting and kind of temporary object `SQLite` has; a new connection is clean by
//!   construction. Any pragma given an argument counts as a change, unless it is in
//!   `INSPECTION_PRAGMAS`, or in `FILE_HEADER_PRAGMAS` and not aimed at `temp`. Every
//!   temporary table, view, index and trigger is a row inserted into the `temp` schema,
//!   however the statement spells it.
//! - **Fail closed.** If setup fails, the pool closes the connection and retries until its
//!   acquire timeout.
//! - **Known limitation:** `VACUUM temp INTO …` succeeds without writing anything; `SQLite`
//!   skips the `temp` schema before it would consult the authorizer.

#![allow(unsafe_code)]

use std::ffi::{CStr, c_char, c_int, c_void};
use std::sync::Arc;

use libsqlite3_sys as ffi;
use sqlx::sqlite::SqliteConnection;

use super::session::Session;

const REFUSED_PRAGMAS: [&str; 6] = [
    "data_store_directory",
    "hard_heap_limit",
    "lock_proxy_file",
    "soft_heap_limit",
    "temp_store_directory",
    "threads",
];

/// Pragmas whose argument says what to inspect.
const INSPECTION_PRAGMAS: [&str; 10] = [
    "foreign_key_check",
    "foreign_key_list",
    "index_info",
    "index_list",
    "index_xinfo",
    "integrity_check",
    "quick_check",
    "table_info",
    "table_list",
    "table_xinfo",
];

/// Pragmas whose argument is stored in the header of a database file.
const FILE_HEADER_PRAGMAS: [&str; 2] = ["application_id", "user_version"];

/// The savepoint `FTS3` and `FTS4` open for their own `optimize` function.
const FTS_SAVEPOINT: &CStr = c"fts3";

/// Every argument count `SQLite` defines `fts3_tokenizer` for.
const TOKENIZER_FUNCTION_ARITIES: [c_int; 2] = [1, 2];

/// The name a connection keeps its `Context` under.
const CONTEXT_KEY: &CStr = c"lur.session";

/// What `authorize` works with. The connection owns it.
struct Context {
    db: *mut ffi::sqlite3,
    session: Arc<Session>,
}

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

/// The session state of a connection `apply` restricted.
pub(super) async fn session(conn: &mut SqliteConnection) -> sqlx::Result<Arc<Session>> {
    let mut handle = conn.lock_handle().await?;
    // SAFETY: the handle is open, and `handle` keeps sqlx off it during the call.
    unsafe { stored_session(handle.as_raw_handle().as_ptr()) }
}

/// Whether no transaction is open on the connection.
pub(super) async fn is_autocommit(conn: &mut SqliteConnection) -> sqlx::Result<bool> {
    let mut handle = conn.lock_handle().await?;
    // SAFETY: as in `session`.
    Ok(unsafe { ffi::sqlite3_get_autocommit(handle.as_raw_handle().as_ptr()) } != 0)
}

/// Whether the pool may give the connection to another call.
pub(super) async fn is_reusable(conn: &mut SqliteConnection) -> sqlx::Result<bool> {
    // Taking the handle waits for any statement still running on the connection.
    let mut handle = conn.lock_handle().await?;
    let db = handle.as_raw_handle().as_ptr();
    // SAFETY: as in `session`.
    let (autocommit, session) =
        unsafe { (ffi::sqlite3_get_autocommit(db) != 0, stored_session(db)?) };
    if !autocommit {
        return Ok(false);
    }
    // The worker is idle, so the mark a dropped statement left has done its work.
    session.reclaim();
    Ok(session.is_clean())
}

/// # Safety
/// `db` must be an open connection that nothing else is using.
unsafe fn stored_session(db: *mut ffi::sqlite3) -> sqlx::Result<Arc<Session>> {
    // SAFETY: the caller's contract. What is stored under `CONTEXT_KEY` is the `Context` from
    // `install_authorizer`, alive as long as the connection.
    let context = unsafe {
        ffi::sqlite3_get_clientdata(db, CONTEXT_KEY.as_ptr())
            .cast::<Context>()
            .as_ref()
    };
    context
        .map(|context| context.session.clone())
        .ok_or_else(|| sqlx::Error::Configuration("SQLite connection was not restricted".into()))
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
    let session = Arc::default();
    let context = Box::into_raw(Box::new(Context { db, session })).cast::<c_void>();
    // SAFETY: the caller's contract. `SQLite` takes ownership of `context`: it frees it with
    // `free_context` when the connection closes, or at once if it cannot store it.
    let rc = unsafe {
        ffi::sqlite3_set_clientdata(db, CONTEXT_KEY.as_ptr(), context, Some(free_context))
    };
    if rc != ffi::SQLITE_OK {
        return Err(setup_error("the session state"));
    }
    // SAFETY: the caller's contract. `SQLite` calls `authorize` only while compiling a
    // statement for this connection, so never after `context` is freed.
    let rc = unsafe { ffi::sqlite3_set_authorizer(db, Some(authorize), context) };
    if rc != ffi::SQLITE_OK {
        return Err(setup_error("the authorizer"));
    }
    Ok(())
}

/// # Safety
/// `context` must come from `Box::into_raw` of a `Context` and not be used again.
unsafe extern "C" fn free_context(context: *mut c_void) {
    // SAFETY: the caller's contract.
    drop(unsafe { Box::from_raw(context.cast::<Context>()) });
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
    second: *const c_char,
    schema: *const c_char,
    _view_or_trigger: *const c_char,
) -> c_int {
    // SAFETY: `context` is the `Context` of the connection making this call (see
    // `install_authorizer`), and the strings are null or NUL-terminated and outlive the call.
    let (context, first, second, schema) = unsafe {
        let context = &*context.cast::<Context>();
        (context, text(first), text(second), text(schema))
    };
    let Context { db, session } = context;
    let permitted = match action {
        // SAFETY: `db` is the open connection making this call.
        ffi::SQLITE_ATTACH => unsafe { is_vacuum_scratch(*db, first) },
        ffi::SQLITE_DETACH => false,
        ffi::SQLITE_PRAGMA => {
            first.is_some_and(|name| permit_pragma(session, name, second, schema))
        }
        // SAFETY: as above.
        ffi::SQLITE_TRANSACTION => session.is_running_control() || unsafe { is_vacuuming(*db) },
        // SAFETY: as above.
        ffi::SQLITE_SAVEPOINT => {
            session.is_in_transaction() || unsafe { is_fts_optimize(*db, second) }
        }
        ffi::SQLITE_INSERT => {
            note_insert(session, schema);
            true
        }
        _ => true,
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

/// Whether the pragma may run, noting one that may change the connection.
fn permit_pragma(
    session: &Session,
    name: &CStr,
    argument: Option<&CStr>,
    schema: Option<&CStr>,
) -> bool {
    if is_one_of(name, &REFUSED_PRAGMAS) {
        return false;
    }
    if argument.is_some() && session.is_in_transaction() && is_one_of(name, &["foreign_keys"]) {
        return false;
    }
    if argument.is_some() && !leaves_connection_as_is(name, schema) {
        session.mark_altered();
    }
    true
}

/// Whether the pragma, given an argument, changes nothing on the connection.
fn leaves_connection_as_is(name: &CStr, schema: Option<&CStr>) -> bool {
    is_one_of(name, &INSPECTION_PRAGMAS)
        || (is_one_of(name, &FILE_HEADER_PRAGMAS) && !is_temp(schema))
}

/// Note an insert that leaves something behind on the connection.
fn note_insert(session: &Session, schema: Option<&CStr>) {
    if is_temp(schema) {
        session.mark_altered();
    }
}

/// Whether `schema` is the database that lives and dies with the connection.
fn is_temp(schema: Option<&CStr>) -> bool {
    schema.is_some_and(|schema| schema.to_bytes().eq_ignore_ascii_case(b"temp"))
}

/// Whether `name` is in `names`, ignoring ASCII case as `SQLite` does.
fn is_one_of(name: &CStr, names: &[&str]) -> bool {
    names
        .iter()
        .any(|candidate| name.to_bytes().eq_ignore_ascii_case(candidate.as_bytes()))
}

/// Whether an `ATTACH` of `file` is `VACUUM`'s own. `file` is `None` when the statement
/// computes or binds the name instead of spelling it out.
///
/// # Safety
/// `db` must be an open connection.
unsafe fn is_vacuum_scratch(db: *mut ffi::sqlite3, file: Option<&CStr>) -> bool {
    // SAFETY: the caller's contract.
    file.is_some_and(CStr::is_empty) && unsafe { is_vacuuming(db) }
}

/// Whether the statement being compiled is one `VACUUM` runs itself: it lifts defensive mode,
/// which no script statement can.
///
/// # Safety
/// `db` must be an open connection.
unsafe fn is_vacuuming(db: *mut ffi::sqlite3) -> bool {
    // SAFETY: the caller's contract.
    unsafe { defensive_mode(db, -1) == Some(false) }
}

/// Whether the savepoint statement being compiled is one `FTS3`'s `optimize` function runs.
/// It does so while the statement calling it runs; a script's own statement is compiled with
/// no other one running.
///
/// # Safety
/// `db` must be an open connection.
unsafe fn is_fts_optimize(db: *mut ffi::sqlite3, savepoint: Option<&CStr>) -> bool {
    // SAFETY: the caller's contract.
    savepoint == Some(FTS_SAVEPOINT) && unsafe { has_running_statement(db) }
}

/// # Safety
/// `db` must be an open connection.
unsafe fn has_running_statement(db: *mut ffi::sqlite3) -> bool {
    let mut statement = std::ptr::null_mut();
    loop {
        // SAFETY: the caller's contract; `statement` is null or came from the previous call,
        // and nothing finalizes statements in between.
        statement = unsafe { ffi::sqlite3_next_stmt(db, statement) };
        if statement.is_null() {
            return false;
        }
        // SAFETY: `statement` is one of this connection's statements.
        if unsafe { ffi::sqlite3_stmt_busy(statement) } != 0 {
            return true;
        }
    }
}
