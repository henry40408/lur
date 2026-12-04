//! `lur.fs` — filesystem access gated by the [`Policy`] allowlists: paths are
//! canonicalized to pick a root, then opened confined beneath that root's
//! directory handle. Data and paths are raw bytes.
//!
//! ## Design notes
//!
//! - Files are opened beneath a root's directory handle (`cap-std`) instead of
//!   canonicalize-then-`std::fs::open`, which had a TOCTOU window (a symlink swapped in after
//!   the check). Canonicalizing still picks the granting root, but the OS confines the open to
//!   that root, so losing the race can only reach files inside it. Cost: +17 KB binary.
//! - Rejected: hand-rolled `openat2` (`unsafe`, no macOS equivalent).
//! - A file root is a handle on its parent plus the one allowed name. The parent also holds
//!   files outside the grant, so that open follows no symlink. The option comes from
//!   `cap-fs-ext`; `O_NOFOLLOW` as a custom flag is not enough, because `cap-std` follows
//!   links itself where it cannot use `openat2` (macOS, and Linux without that call).
//! - Consequences: `--loose` is a handle on `/` (one code path); under a directory root, a
//!   dangling symlink pointing inside the root can be written through, one pointing out is
//!   refused at open time.

use std::path::PathBuf;
use std::sync::Arc;

use mlua::{Error, Lua, Table, Value};

use crate::capabilities::argcheck;
use crate::policy::Policy;
use crate::runtime::RunError;

/// `memory_limit` (0 = unlimited) bounds what `read` returns: a longer file could not be held as
/// a Lua string anyway.
pub fn install(
    lua: &Lua,
    lur: &Table,
    policy: Arc<Policy>,
    memory_limit: usize,
) -> Result<(), RunError> {
    let fs = lua.create_table()?;

    let max_read = (memory_limit > 0).then_some(memory_limit);
    let read = read_fn(lua, policy.clone(), max_read)?;
    fs.set("read", read)?;

    let write = write_fn(lua, policy)?;
    fs.set("write", write)?;

    lur.set("fs", fs)?;
    Ok(())
}

fn string_arg(
    lua: &Lua,
    value: Value,
    fname: &'static str,
    n: usize,
) -> mlua::Result<mlua::LuaString> {
    argcheck::arg(
        lua,
        value,
        argcheck::ArgSpec {
            fname,
            n,
            expected: "string",
        },
    )
}

fn read_fn(
    lua: &Lua,
    policy: Arc<Policy>,
    max_read: Option<usize>,
) -> mlua::Result<mlua::Function> {
    lua.create_function(move |lua, path: Value| {
        let path = string_arg(lua, path, "lur.fs.read", 1)?;
        let requested = bytes_to_path(&path.as_bytes());
        let file = policy
            .open_read(&requested)
            .map_err(|e| Error::runtime(e.to_string()))?;
        let data = file
            .read(max_read)
            .map_err(|e| Error::runtime(format!("lur.fs.read: {e}")))?;
        lua.create_string(&data)
    })
}

fn write_fn(lua: &Lua, policy: Arc<Policy>) -> mlua::Result<mlua::Function> {
    lua.create_function(move |lua, (path, data): (Value, Value)| {
        let path = string_arg(lua, path, "lur.fs.write", 1)?;
        let data = string_arg(lua, data, "lur.fs.write", 2)?;
        let requested = bytes_to_path(&path.as_bytes());
        let file = policy
            .open_write(&requested)
            .map_err(|e| Error::runtime(e.to_string()))?;
        file.write(&data.as_bytes())
            .map_err(|e| Error::runtime(format!("lur.fs.write: {e}")))?;
        Ok(())
    })
}

#[cfg(unix)]
fn bytes_to_path(bytes: &[u8]) -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    PathBuf::from(std::ffi::OsStr::from_bytes(bytes))
}

#[cfg(not(unix))]
fn bytes_to_path(bytes: &[u8]) -> PathBuf {
    PathBuf::from(String::from_utf8_lossy(bytes).into_owned())
}
