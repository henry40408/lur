//! The one way `lur` calls into Luau asynchronously.
//!
//! mlua runs such a call on a coroutine of its own and resets that coroutine when
//! the call's future is dropped. After a failure or a cancellation the reset has
//! Luau allocate smaller blocks, and mlua leaves it unprotected: if the memory cap
//! refuses them, the Luau exception unwinds into Rust and aborts the process. So
//! calls are dropped with the cap lifted. No script code runs meanwhile (mlua
//! resumes a parked coroutine only for its wrapper to drop the pending host
//! future), and the reset takes the same small amount for any coroutine.
//!
//! [`call`] drops a call that ended. A pending one is dropped by whatever cancels
//! it, which therefore uses [`uncapped`] or [`owned`]. [`call`] cannot guard that
//! itself: it often sits in a future that Lua owns, which a GC can drop, and the
//! state must not be touched then (nor does mlua reset anything).
//!
//! `clippy.toml` refuses mlua's own async calls outside this module.

use std::future::{Future, poll_fn};
use std::pin::{Pin, pin};
use std::task::{Poll, ready};

use mlua::chunk::Chunk;
use mlua::{FromLuaMulti, Function, IntoLuaMulti, Lua};

/// [`Function::call_async`], safe at the memory cap.
///
/// Not an `async fn`, which would make each of the many futures a combinator
/// holds markedly larger.
#[allow(clippy::disallowed_methods)]
pub(crate) fn call<R: FromLuaMulti>(
    lua: &Lua,
    func: &Function,
    args: impl IntoLuaMulti,
) -> impl Future<Output = mlua::Result<R>> {
    let mut running = Some(func.call_async::<R>(args));
    poll_fn(move |cx| {
        let call = running.as_mut().expect("not polled once ready");
        let result = ready!(Pin::new(call).poll(cx));
        uncapped(lua, || running = None);
        Poll::Ready(result)
    })
}

/// [`Chunk::exec_async`], safe at the memory cap.
pub(crate) async fn exec(lua: &Lua, chunk: Chunk<'_>) -> mlua::Result<()> {
    call(lua, &chunk.into_function()?, ()).await
}

/// Run `work` with the memory cap lifted. Never during GC.
pub(crate) fn uncapped<T>(lua: &Lua, work: impl FnOnce() -> T) -> T {
    let _lifted = LiftedCap {
        lua,
        // Fails only for a Lua state that takes no cap at all.
        cap: lua.set_memory_limit(0).ok(),
    };
    work()
}

/// Puts the memory cap back however the scope ends, so that a panic cannot leave
/// a pooled VM without one.
struct LiftedCap<'a> {
    lua: &'a Lua,
    cap: Option<usize>,
}

impl Drop for LiftedCap<'_> {
    fn drop(&mut self) {
        if let Some(cap) = self.cap {
            // Cannot fail: lifting it just worked.
            let _ = self.lua.set_memory_limit(cap);
        }
    }
}

/// Await `future`, dropping it with the memory cap lifted, so that cancelling it
/// cancels its pending calls safely. Only for a future that Rust owns.
pub(crate) async fn owned<F: Future>(lua: &Lua, future: F) -> F::Output {
    let future = pin!(Some(future));
    let mut guard = DropUncapped { lua, future };
    let running = guard.future.as_mut().as_pin_mut();
    running.expect("taken only on drop").await
}

struct DropUncapped<'a, F> {
    lua: &'a Lua,
    future: Pin<&'a mut Option<F>>,
}

impl<F> Drop for DropUncapped<'_, F> {
    fn drop(&mut self) {
        uncapped(self.lua, || self.future.set(None));
    }
}
