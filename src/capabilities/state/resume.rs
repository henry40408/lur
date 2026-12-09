//! `coroutine.resume`, `wrap` and `running`, replaced so that a lur call which waits
//! (`lur.async.sleep`, `lur.db.tx`, a `lur.state.fetch` with a loader that waits, ...)
//! cannot be left half-run in a coroutine the script made.
//!
//! Such a call is a host future that mlua polls from the VM's one poller. Inside a
//! coroutine from `coroutine.create` or `coroutine.wrap` nothing polls it: the call
//! yields mlua's pending marker (a light userdata) to the script, and the rest of the
//! call never runs. So the resume that gets the marker cancels the call instead:
//! [`cancel_host_call`] resets the coroutine, collects garbage (which drops the future
//! the call made, and with it what it holds, such as a connection, a lock or a `fetch`
//! flight; one collection frees one level, so a call inside a `lur.async` task below it
//! drops at a later one), and the resume fails with [`WAIT_IN_COROUTINE`]. A `wrap` function raises the message,
//! as Luau does for any failed resume. The marker is recognised by its shape (one light
//! userdata on a yielded coroutine) and then by [`awaits_host_call`]; a script cannot
//! make one, and a coroutine that yields a plain value costs one comparison.
//!
//! Resuming a coroutine that is still parked on a call is refused too: such a coroutine
//! is a `lur.async` task, and its poller owns it. A script gets hold of a task's thread
//! only through `coroutine.running()`, so that function is replaced as well (the third of
//! the set): it records that the script asked, and until then `resume` skips the frame
//! check, which cost a loop that only resumes 12 to 17%. See [`push_unresumable_message`].
//!
//! The same wrappers keep the older bookkeeping for `lur.state.fetch`. Each VM counts
//! the Lua-level resumes running on it (`VmLeads::depth`); a flight records that count
//! when it starts. When the resume at depth `d` returns, every flight started at depth
//! `>= d` sits in a coroutine nobody is running, and [`VmFlights::resumed`] removes it.
//! It runs before the cancel, so the flight is gone even if the garbage collection that
//! drops the future were to leave it alive. With nothing led inside a resume (the usual
//! case) that is one atomic load.
//!
//! `resume` and `wrap` are Luau's own (`lcorolib.cpp`, `coresumey`/`auxwrapy`
//! with `LuauCoroutineFinally` off, its default; `DebugLuauCoroutineFinally`
//! before Luau 748) re-done over
//! the public C API plus the depth bookkeeping, so error messages, error
//! values, `luaL_where` positions and stack frames match the builtins. A Lua
//! wrapper doubled the cost of a resume and added frames to tracebacks; an
//! mlua Rust function would turn error values into `mlua::Error`s.
//!
//! Safety: the functions here run as Lua C
//! functions, so a Lua error raised in them (argument checks, `lua_error`,
//! out of memory) unwinds their frames: no frame here holds a value with a
//! destructor at such a point. Rust panics never cross into Luau
//! ([`VmFlights::resumed`] runs under `catch_unwind`). The upvalue userdata
//! owns one `Arc<VmFlights>`, released by its destructor, so the pointer the
//! closures read is live for as long as they can be called.
//!
//! ## Design notes
//!
//! `tests/coroutine.rs` compares error messages, values and tracebacks with the builtins.
//! Why a leader must hand off at all: ARCHITECTURE.md, "`lur.state`" → "Why `lur.state` is
//! shaped this way".
//!
//! - **Accepted break.** A script-level scheduler that resumed a coroutine, got the pending
//!   marker and forwarded it with its own `coroutine.yield` (so the host call completed
//!   later) no longer works: the resume fails at once. That relied on mlua behaviour it does
//!   not document. A script runs such a call from its own body or from a `lur.async` task.
//! - **Why cancel, not run the call.** Finishing the call would mean polling it from inside
//!   the resume, which makes a coroutine a second kind of task next to `lur.async`'s. A
//!   clear error is the smallest rule a script can follow.
//! - **Why collect garbage.** The reset leaves the future unreferenced, and its drop frees
//!   what it holds (a connection, an SQLite write lock). Waiting for the next cycle could
//!   leave a `lur.db.tx` that never ran its body holding the lock. It costs one full
//!   collection, on this error path only.
//! - **`coroutine.status`** is not refused: it only reads, and a parked task reports
//!   `suspended` as before.
//! - **Rejected.** A Lua wrapper around the builtins: resume micro-benchmarks +112-127%,
//!   VM cold start +21%, and an extra frame in tracebacks and `debug.info`. An mlua Rust
//!   function: errors become `mlua::Error` userdata, so error values and identity change.
//!   Per-task tracking (the first design: each `lur.async` task got per-VM numbers pushed
//!   on a thread-local stack around every poll, and a flight recorded the stack it started
//!   under): +3-6% on combinator micro-benchmarks, and with no timeout it still waited
//!   forever on a leader parked inside a still-running sibling task or whose coroutine
//!   moved between sibling tasks.
//! - **Cost of the replacement**, interleaved medians of 6 rounds against the builtins
//!   (main), two independent runs: `coroutine_resume_10k` +1.5 to +4.8%,
//!   `coroutine_wrap_generator_10k` +4.4 to +6.1%, `vm_cold_start` -0.6 to +2.7%,
//!   `async_*` -2.8 to +0.8%, `state_fetch_*` -0.2/+2.6% (noise: the hit path did not
//!   change). Refusing a wait inside a coroutine added, over that (6 rounds, against main
//!   on mlua 0.12.3 / Luau 748): `coroutine_resume_10k` +2.7%, `coroutine_wrap_generator_10k`
//!   +1.2%, the rest within +4.0% (noise, 5 rounds); looking at the parked frame on every
//!   resume had cost +12 to +17%.

#![allow(unsafe_code)]

use std::ffi::{c_int, c_void};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::Ordering;

use mlua::{Function, Lua, Table, ffi};

use super::VmFlights;
use crate::async_call;
use crate::coroutine_cap::awaits_host_call;

/// Luau's `LUAI_MAXCSTACK` as mlua builds it (`mlua-sys`'s vendored build).
const MAX_CSTACK: c_int = 1_000_000;

/// What a script gets when a coroutine it made waits for a lur call.
const WAIT_IN_COROUTINE: &std::ffi::CStr = c"a lur call that waits cannot run inside a coroutine made by coroutine.create or coroutine.wrap; call it from the script or a lur.async task";

/// Replace `coroutine.resume`, `coroutine.wrap` and `coroutine.running`. Must run
/// before `sandbox(true)` freezes the `coroutine` table.
pub(super) fn install(lua: &Lua, vm: &Arc<VmFlights>) -> mlua::Result<()> {
    let coroutine: Table = lua.globals().get("coroutine")?;
    let owned = Arc::into_raw(Arc::clone(vm));
    // SAFETY: `owned` moves into a userdata whose destructor releases it;
    // nothing else reads it. Every push is balanced by `exec_raw`, which
    // returns the three closures left on the stack.
    let (resume, wrap, running): (Function, Function, Function) = unsafe {
        lua.exec_raw((), |l| {
            let slot = ffi::lua_newuserdatadtor(l, size_of::<*const VmFlights>(), release)
                .cast::<*const VmFlights>();
            slot.write(owned);
            ffi::lua_pushvalue(l, -1);
            ffi::lua_pushcclosurek(l, co_resume, c"resume".as_ptr(), 1, None);
            ffi::lua_insert(l, -2);
            ffi::lua_pushvalue(l, -1);
            ffi::lua_pushcclosurek(l, co_wrap, c"wrap".as_ptr(), 1, None);
            ffi::lua_insert(l, -2);
            ffi::lua_pushcclosurek(l, co_running, c"running".as_ptr(), 1, None);
        })
    }?;
    coroutine.raw_set("resume", resume)?;
    coroutine.raw_set("wrap", wrap)?;
    coroutine.raw_set("running", running)?;
    Ok(())
}

/// Destructor of the upvalue userdata: release its `Arc<VmFlights>`.
unsafe extern "C" fn release(_: *mut ffi::lua_State, ud: *mut c_void) {
    // SAFETY: written once by `install` from `Arc::into_raw`.
    unsafe { drop(Arc::from_raw(ud.cast::<*const VmFlights>().read())) };
}

/// The `VmFlights` behind the userdata at `idx` (an upvalue).
unsafe fn vm<'a>(l: *mut ffi::lua_State, idx: c_int) -> &'a VmFlights {
    // SAFETY: only our closures carry this userdata, and it keeps the
    // `VmFlights` alive while they can run.
    unsafe {
        &*ffi::lua_touserdata(l, idx)
            .cast::<*const VmFlights>()
            .read()
    }
}

/// `coroutine.resume(co, ...)`: as Luau's `coresumey`.
unsafe extern "C-unwind" fn co_resume(l: *mut ffi::lua_State) -> c_int {
    unsafe {
        let co = ffi::lua_tothread(l, 1);
        if co.is_null() {
            ffi::luaL_typeerror(l, 1, c"thread".as_ptr());
        }
        let narg = ffi::lua_gettop(l) - 1;
        if let Some(nres) = resume(l, co, narg, vm(l, ffi::lua_upvalueindex(1))) {
            ffi::lua_pushboolean(l, 1);
            ffi::lua_insert(l, -(nres + 1));
            nres + 1
        } else {
            ffi::lua_pushboolean(l, 0);
            ffi::lua_insert(l, -2);
            2
        }
    }
}

/// `coroutine.running()`: as Luau's `corunning`, and notes that the script can now hold
/// the thread of a `lur.async` task, which [`resume`] then has to look for.
unsafe extern "C-unwind" fn co_running(l: *mut ffi::lua_State) -> c_int {
    unsafe {
        if ffi::lua_pushthread(l) != 0 {
            ffi::lua_pushnil(l);
        } else {
            vm(l, ffi::lua_upvalueindex(1))
                .leads
                .asked_for_thread
                .store(true, Ordering::Relaxed);
        }
        1
    }
}

/// `coroutine.wrap(f)`: as Luau's `cowrap`, returning [`wrapped`].
unsafe extern "C-unwind" fn co_wrap(l: *mut ffi::lua_State) -> c_int {
    unsafe {
        if ffi::lua_type(l, 1) != ffi::LUA_TFUNCTION {
            ffi::luaL_typeerror(l, 1, c"function".as_ptr());
        }
        let co = ffi::lua_newthread(l);
        ffi::lua_xpush(l, co, 1);
        ffi::lua_pushvalue(l, ffi::lua_upvalueindex(1));
        ffi::lua_pushcclosurek(l, wrapped, std::ptr::null(), 2, None);
        1
    }
}

/// A function made by `coroutine.wrap`: as Luau's `auxwrapy`.
unsafe extern "C-unwind" fn wrapped(l: *mut ffi::lua_State) -> c_int {
    unsafe {
        let co = ffi::lua_tothread(l, ffi::lua_upvalueindex(1));
        let narg = ffi::lua_gettop(l);
        if let Some(nres) = resume(l, co, narg, vm(l, ffi::lua_upvalueindex(2))) {
            return nres;
        }
        if ffi::lua_isstring(l, -1) != 0 {
            ffi::luaL_where(l, 1);
            ffi::lua_insert(l, -2);
            ffi::lua_concat(l, 2);
        }
        ffi::lua_error(l)
    }
}

/// Resume `co` with the top `narg` values of `l`, as Luau's `auxresume`.
/// `Some(n)`: it yielded or returned `n` values, now on `l`. `None`: the
/// error value is on top of `l`. Counts the resume in the VM's depth and
/// tells the VM when it returns.
unsafe fn resume(
    l: *mut ffi::lua_State,
    co: *mut ffi::lua_State,
    narg: c_int,
    vm: &VmFlights,
) -> Option<c_int> {
    unsafe {
        if !push_unresumable_message(l, co, vm) {
            return None;
        }
        move_args(l, co, narg);
        let status = run_counted(l, co, narg, vm);
        collect_outcome(l, co, status)
    }
}

/// Whether `co`, which yielded `nres` values, is waiting for a host call. Such a
/// coroutine yields one light userdata (mlua's pending sentinel), which no script can
/// make; the frame check then makes sure of it.
unsafe fn yielded_host_marker(co: *mut ffi::lua_State, nres: c_int) -> bool {
    unsafe { nres == 1 && ffi::lua_type(co, -1) == ffi::LUA_TLIGHTUSERDATA && awaits_host_call(co) }
}

/// Cancel the host call `co` is parked on: reset the coroutine, then collect
/// garbage, which drops the call's future (it is a userdata nothing refers to now),
/// so what the call holds (a connection, a lock) is free again then. One collection
/// frees one level: calls inside `lur.async` tasks below drop at later ones. Both with
/// the memory cap lifted, as [`crate::async_call`] drops a call. Nothing a future
/// drops here may lock the VM: mlua's `lock` panics during a collection.
unsafe fn cancel_host_call(l: *mut ffi::lua_State, co: *mut ffi::lua_State) {
    unsafe {
        async_call::uncapped(Lua::get_or_init_from_ptr(l), || {
            ffi::lua_resetthread(co);
            ffi::lua_gc(l, ffi::LUA_GCCOLLECT, 0);
        });
    }
}

/// Push the reason `co` cannot be resumed onto `l`. `false`: it cannot be.
///
/// A coroutine parked on a host call is a `lur.async` task, and a script gets hold of
/// one only through `coroutine.running()`. Asking for its frame made a loop that only
/// resumes 12 to 17% slower, so a script that never called it does not pay.
unsafe fn push_unresumable_message(
    l: *mut ffi::lua_State,
    co: *mut ffi::lua_State,
    vm: &VmFlights,
) -> bool {
    const STATUS: [&std::ffi::CStr; 5] = [
        c"cannot resume running coroutine",
        c"cannot resume suspended coroutine",
        c"cannot resume normal coroutine",
        c"cannot resume dead coroutine",
        c"cannot resume dead coroutine",
    ];
    unsafe {
        if ffi::lua_status(co) == ffi::LUA_YIELD {
            if vm.leads.asked_for_thread.load(Ordering::Relaxed) && awaits_host_call(co) {
                ffi::lua_pushstring(
                    l,
                    c"cannot resume a coroutine that is waiting for a lur call".as_ptr(),
                );
                return false;
            }
            return true;
        }
        let status = ffi::lua_costatus(l, co);
        if status == ffi::LUA_COSUS {
            return true;
        }
        let msg = usize::try_from(status)
            .ok()
            .and_then(|i| STATUS.get(i).copied())
            .unwrap_or(STATUS[3]);
        ffi::lua_pushstring(l, msg.as_ptr());
        false
    }
}

/// Move the top `narg` values of `l` onto `co`, raising on overflow.
unsafe fn move_args(l: *mut ffi::lua_State, co: *mut ffi::lua_State, narg: c_int) {
    unsafe {
        if narg == 0 {
            if ffi::lua_gettop(co) > MAX_CSTACK {
                ffi::luaL_error(l, c"too many arguments to resume".as_ptr());
            }
            return;
        }
        if ffi::lua_checkstack(co, narg) == 0 {
            ffi::luaL_error(l, c"too many arguments to resume".as_ptr());
        }
        ffi::lua_xmove(l, co, narg);
    }
}

/// Run `lua_resume_` with the VM's depth raised, then tell the VM.
unsafe fn run_counted(
    l: *mut ffi::lua_State,
    co: *mut ffi::lua_State,
    narg: c_int,
    vm: &VmFlights,
) -> c_int {
    unsafe {
        let depth = vm.leads.depth.load(Ordering::Relaxed) + 1;
        vm.leads.depth.store(depth, Ordering::Relaxed);
        let status = ffi::lua_resume_(co, l, narg);
        vm.leads.depth.store(depth - 1, Ordering::Relaxed);
        // A panic here would leave the flights to `end_run`; it must not
        // unwind into Luau.
        let _ = catch_unwind(AssertUnwindSafe(|| vm.resumed(depth)));
        status
    }
}

/// Move what `co` produced onto `l` for resume `status`: `Some(n)` results,
/// or `None` with the error value on top (also when `co` yielded to wait for a host
/// call: it is cancelled, as [`cancel_host_call`] says).
unsafe fn collect_outcome(
    l: *mut ffi::lua_State,
    co: *mut ffi::lua_State,
    status: c_int,
) -> Option<c_int> {
    unsafe {
        if status == ffi::LUA_OK || status == ffi::LUA_YIELD {
            let nres = ffi::lua_gettop(co);
            if status == ffi::LUA_YIELD && yielded_host_marker(co, nres) {
                cancel_host_call(l, co);
                ffi::lua_pushstring(l, WAIT_IN_COROUTINE.as_ptr());
                return None;
            }
            if nres + 1 > ffi::LUA_MINSTACK && ffi::lua_checkstack(l, nres + 1) == 0 {
                ffi::luaL_error(l, c"too many results to resume".as_ptr());
            }
            ffi::lua_xmove(co, l, nres);
            return Some(nres);
        }
        if status == ffi::LUA_BREAK {
            // Only a debugger breaks a coroutine; `lur` installs none.
            ffi::lua_pushstring(
                l,
                c"cannot resume a coroutine stopped at a breakpoint".as_ptr(),
            );
            return None;
        }
        ffi::lua_xmove(co, l, 1);
        None
    }
}

#[cfg(test)]
mod tests {
    /// Version of `name` in `Cargo.lock`.
    fn locked(name: &str) -> String {
        let lock = include_str!("../../../Cargo.lock");
        let header = format!("name = \"{name}\"\nversion = \"");
        let rest = lock
            .split_once(&header)
            .unwrap_or_else(|| panic!("{name} not in Cargo.lock"))
            .1;
        rest.split('"').next().unwrap().to_string()
    }

    /// `resume.rs` re-implements `lcorolib.cpp` and copies `LUAI_MAXCSTACK`, so a Luau or
    /// `mlua-sys` upgrade must be checked by hand. When this fails: diff `lcorolib.cpp`
    /// (`auxresume`, `coresumey`, `auxwrapy`, `cowrap`) between the two versions, re-check
    /// `MAX_CSTACK` against `mlua-sys`'s vendored build (`set_max_cstack_size`) and the
    /// header of this file, re-check what `src/coroutine_cap.rs` relies on (`coclose`,
    /// `db_info`, `resume_error`, `MAX_STACK_SIZE`, and which code allocates on another
    /// thread unprotected), and whether `LuauCoroutineFinally` is still off by default
    /// (Luau drops a flag once it is on for good, which changes the paths copied here),
    /// then update the versions below. An `mlua` upgrade also has to keep two facts
    /// `awaits_host_call` and `yielded_host_marker` rest on: an async host function runs
    /// inside a Lua function whose chunk name is `=__mlua_async_poll`, and that function
    /// yields a light userdata while the future is pending. `tests/coroutine.rs` still has
    /// to pass: it diffs both modules against the builtins and checks the refusal.
    #[test]
    fn luau_and_mlua_versions_are_the_ones_resume_was_checked_against() {
        assert_eq!(locked("luau0-src"), "0.24.1+luau748");
        assert_eq!(locked("mlua-sys"), "0.14.0");
        assert_eq!(locked("mlua"), "0.12.3");
    }
}
