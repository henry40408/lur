//! Luau's builtins that allocate on a coroutine other than the running one, made
//! safe at the memory cap.
//!
//! Outside a protected call on it, no coroutine but the running one can raise an
//! error: a refused allocation there fails an assertion, which release builds
//! keep, so the process dies (`pcall` does not help). Three builtins can get
//! there:
//!
//! - `coroutine.close` resets the coroutine, which allocates its smallest blocks
//!   before it frees the larger ones. [`close`] runs that with the cap lifted.
//! - `debug.info` reserves a stack slot on the coroutine it looks at. [`info`]
//!   reserves it first, in protected mode and under the cap, and if refused
//!   raises the memory error on the running coroutine.
//! - A resume nested too deeply stores its message, "C stack overflow", on the
//!   coroutine. Luau interns strings, so while [`install`] holds that one, none is
//!   allocated.
//!
//! Both replacements end in Luau's own function, called in their frame, so
//! arguments, error messages and positions stay the builtin's. One difference:
//! the protected reservation also refuses a frame that already holds as many
//! values as the C API allows (a million), and `debug.info` on such a coroutine
//! reports the memory error. Accepting it would mean lifting the cap to grow
//! that stack.
//!
//! Safety: these are Lua C functions, so a Lua error raised in them unwinds their
//! frames: no frame here holds a value with a destructor where one can be raised
//! ([`close`] holds one only while the cap is lifted, when nothing raises).

#![allow(unsafe_code)]

use std::ffi::{CStr, c_int};

use mlua::{Function, Lua, Table, ffi};

use crate::async_call;

/// Luau's `MAX_STACK_SIZE` (`ldo.cpp`).
const LARGEST_STACK: c_int = 64 * 1024 * 1024;

/// Replace `coroutine.close` and `debug.info`, and hold the resume message. Must
/// run before `sandbox(true)` freezes the libraries.
pub(crate) fn install(lua: &Lua) -> mlua::Result<()> {
    lua.set_named_registry_value("lur.c_stack_overflow", "C stack overflow")?;
    replace(lua, "coroutine", c"close", close)?;
    replace(lua, "debug", c"info", info)
}

/// Replace `library.name`, a C function, with `replacement`, which gets the
/// original as its upvalue.
fn replace(
    lua: &Lua,
    library: &str,
    name: &'static CStr,
    replacement: ffi::lua_CFunction,
) -> mlua::Result<()> {
    let library: Table = lua.globals().get(library)?;
    let key = name.to_string_lossy();
    let original: Function = library.raw_get(&*key)?;
    // SAFETY: `exec_raw` pushes `original`; the closure takes it as its upvalue
    // and is the one value left.
    let replaced: Function = unsafe {
        lua.exec_raw(original, |l| {
            ffi::lua_pushcclosurek(l, replacement, name.as_ptr(), 1, None);
        })
    }?;
    library.raw_set(&*key, replaced)
}

/// The C function of the builtin a replacement keeps as its upvalue.
unsafe fn original(l: *mut ffi::lua_State) -> ffi::lua_CFunction {
    // SAFETY: only `replace` makes these closures, over a C function.
    unsafe { ffi::lua_tocfunction(l, ffi::lua_upvalueindex(1)).unwrap_unchecked() }
}

/// `coroutine.close(co)`.
unsafe extern "C-unwind" fn close(l: *mut ffi::lua_State) -> c_int {
    unsafe {
        let builtin = original(l);
        if !will_reset(l) {
            return builtin(l);
        }
        // Raises nothing: it accepted `co`, and nothing can refuse it memory.
        async_call::uncapped(Lua::get_or_init_from_ptr(l), || builtin(l))
    }
}

/// Whether `coroutine.close` accepts its argument, and so resets it.
unsafe fn will_reset(l: *mut ffi::lua_State) -> bool {
    unsafe {
        let co = ffi::lua_tothread(l, 1);
        !co.is_null()
            && matches!(
                ffi::lua_costatus(l, co),
                ffi::LUA_COSUS | ffi::LUA_COFIN | ffi::LUA_COERR
            )
    }
}

/// `debug.info(...)`.
unsafe extern "C-unwind" fn info(l: *mut ffi::lua_State) -> c_int {
    unsafe {
        let co = ffi::lua_tothread(l, 1);
        // The slot the builtin would reserve, unprotected, on `co`.
        if !co.is_null() && co != l && ffi::lua_checkstack(co, 1) == 0 {
            raise_memory_error(l);
        }
        original(l)(l)
    }
}

/// Raise Luau's memory error on `l`: it refuses a stack past its largest without
/// allocating anything.
unsafe fn raise_memory_error(l: *mut ffi::lua_State) -> ! {
    unsafe { ffi::lua_rawcheckstack(l, LARGEST_STACK) };
    unreachable!("Luau grants no stack past its largest")
}
