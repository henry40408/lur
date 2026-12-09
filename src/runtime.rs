//! The shared execution core: a single sandboxed Luau VM.
//!
//! ## Design notes
//!
//! A timed-out run must drop its host futures at once, so three pieces keep the deadline
//! from killing a Lua thread inside mlua's async poll loop (`ASYNC_POLL_SOURCE`): the
//! interrupt skips that frame (`in_async_poll`), `with_timeout` clears the deadline before
//! dropping the call, and `reclaim` runs a full GC after a timeout or OOM. Why, and the
//! Rejected alternatives (a GC after every run, a GC loop alone): ARCHITECTURE.md,
//! "Two-layer timeout" → "Rationale".
//!
//! Tests: a unit test pins the poll chunk name, so an mlua bump that renames it fails
//! loudly. A serve test (a timed-out handler's nested `lur.async` task holding a `db.tx`
//! must release the write lock at once) is the only test that fails without the skip. The
//! other two pieces are belt-and-braces no test can catch: the memory cap failing inside
//! the poll frame cannot be forced, and with the skip mlua's terminate resume already
//! starts there. They cost nothing on a normal run.

use std::future::Future;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use mlua::chunk::{Chunk, ChunkMode};
use mlua::{Function, Lua, MultiValue, Value, VmState};
use thiserror::Error;

use crate::async_call;
use crate::capabilities::serve::Registry;
use crate::policy::Policy;

#[derive(Debug, Error)]
pub enum RunError {
    #[error("failed to initialize the runtime: {0}")]
    Init(#[source] mlua::Error),

    #[error("script error: {0}")]
    Script(#[source] mlua::Error),

    #[error("script exceeded its time limit")]
    Timeout,

    #[error("script exceeded its memory limit")]
    OutOfMemory,

    #[error("failed to start the async runtime: {0}")]
    AsyncRuntime(#[source] std::io::Error),
}

/// Lets capability installers use `?` on mlua calls. Script-time errors must
/// build `RunError::Script` explicitly, never through this conversion.
impl From<mlua::Error> for RunError {
    fn from(e: mlua::Error) -> Self {
        Self::Init(e)
    }
}

pub const DEFAULT_MEMORY_LIMIT_BYTES: usize = 256 * 1024 * 1024;
pub const DEFAULT_MAX_HTTP_BODY_BYTES: usize = 16 * 1024 * 1024;
pub const DEFAULT_SHUTDOWN_GRACE_MS: u64 = 10_000;
pub const DEFAULT_CLIENT_TIMEOUT_MS: u64 = 30_000;

/// Fields marked *serve* are ignored in one-shot mode.
#[derive(Clone, Debug)]
pub struct RuntimeConfig {
    /// Bytes; 0 means unlimited.
    pub memory_limit: usize,
    /// Everything after the script path, exposed as `lur.args`.
    pub args: Vec<String>,
    pub policy: Arc<Policy>,
    /// Cap on a buffered `lur.http` response body.
    pub max_http_body: usize,
    /// *serve*: larger request bodies get a 413 before the handler runs.
    pub max_body: Option<usize>,
    /// `lur.db` / `lur.kv` raise when `None`.
    pub db_path: Option<PathBuf>,
    /// Shared by every VM built from this config so a `db_path` that names memory opens one
    /// database for the pool; it is capped at `memory_limit`.
    pub memory_db: Arc<crate::capabilities::db::MemoryDb>,
    /// *serve*: VM pool size, which caps concurrent handlers.
    pub pool_size: usize,
    /// *serve*: how long a request may wait for a VM, and then how long its handler
    /// may run (either gives a 503); the latter is also the default for cron jobs
    /// without their own `timeout`.
    pub per_event_timeout: Option<Duration>,
    /// *serve*: how long a client may take over a request head, pause in a body, or
    /// leave a response write blocked, before it is disconnected; `None` waits for ever.
    pub client_timeout: Option<Duration>,
    /// Shared by every VM built from this config so `lur.state` spans the pool.
    pub state: Arc<crate::capabilities::state::StateStore>,
    /// Shared by every VM built from this config so `opts.cache` spans the pool.
    pub http_cache: Arc<crate::capabilities::http::HttpCache>,
    /// Shared by every VM built from this config so `lur.text.replacer`'s
    /// `opts.key` spans the pool and the memory cap is process-wide.
    pub replacers: Arc<crate::capabilities::text::ReplacerStore>,
    /// *serve*: drain window on shutdown before remaining work is aborted.
    pub shutdown_grace: Duration,
    /// Cap on in-flight `lur.async.*` tasks per VM; `None` is unbounded.
    pub max_concurrency: Option<usize>,
    /// Chunk name in error positions (`app.lua:2:`); `None` → `script`.
    pub chunk_name: Option<String>,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            memory_limit: DEFAULT_MEMORY_LIMIT_BYTES,
            args: Vec::new(),
            policy: Arc::new(Policy::strict()),
            max_http_body: DEFAULT_MAX_HTTP_BODY_BYTES,
            max_body: None,
            db_path: None,
            memory_db: Arc::default(),
            pool_size: 1,
            per_event_timeout: None,
            client_timeout: Some(Duration::from_millis(DEFAULT_CLIENT_TIMEOUT_MS)),
            state: Arc::new(crate::capabilities::state::StateStore::default()),
            http_cache: Arc::default(),
            replacers: Arc::default(),
            shutdown_grace: Duration::from_millis(DEFAULT_SHUTDOWN_GRACE_MS),
            max_concurrency: None,
            chunk_name: None,
        }
    }
}

/// When set, the interrupt hook keeps raising past this instant so no
/// `pcall`-loop can outlive it.
pub(crate) type Deadline = Arc<Mutex<Option<Instant>>>;

/// The VM's [`Deadline`], kept in `lua` app data.
pub(crate) struct VmDeadline(Deadline);

/// When `lua`'s current run must end, if it has a time limit.
pub(crate) fn current_deadline(lua: &Lua) -> Option<Instant> {
    lua.app_data_ref::<VmDeadline>()
        .and_then(|d| *d.0.lock().expect("deadline mutex poisoned"))
}

/// Whether `lua`'s current run is past its deadline (the interrupt layer has
/// fired or is about to). `false` with no deadline set.
pub(crate) fn deadline_passed(lua: &Lua) -> bool {
    current_deadline(lua).is_some_and(|at| Instant::now() >= at)
}

/// The error a run past its deadline raises, from the interrupt or from a
/// native loop that checked.
pub(crate) fn deadline_error() -> mlua::Error {
    mlua::Error::RuntimeError("lur: deadline exceeded".into())
}

/// For native work: the interrupt only reaches running Lua code.
pub(crate) fn check_deadline(lua: &Lua) -> mlua::Result<()> {
    if deadline_passed(lua) {
        return Err(deadline_error());
    }
    Ok(())
}

/// A bare state whose deadline has already passed.
#[cfg(test)]
pub(crate) fn lua_past_deadline() -> Lua {
    let lua = Lua::new();
    let deadline = Arc::new(Mutex::new(Some(Instant::now())));
    lua.set_app_data(VmDeadline(deadline));
    lua
}

/// [`check_deadline`] for a loop whose steps are too small to take the
/// deadline lock on each one: it checks on the first step and every
/// [`Self::STRIDE`]th after it.
pub(crate) struct DeadlinePoll<'a> {
    lua: &'a Lua,
    steps: u32,
}

impl<'a> DeadlinePoll<'a> {
    const STRIDE: u32 = 64;
    const LONG: usize = 64 * 1024;

    pub(crate) fn new(lua: &'a Lua) -> Self {
        Self { lua, steps: 0 }
    }

    pub(crate) fn step(&mut self) -> mlua::Result<()> {
        let due = self.steps.is_multiple_of(Self::STRIDE);
        self.steps = self.steps.wrapping_add(1);
        if due {
            check_deadline(self.lua)?;
        }
        Ok(())
    }

    /// For a step about to go through `bytes` bytes: a long one is checked on
    /// its own, since a stride of them adds up.
    pub(crate) fn check_before_long(&self, bytes: usize) -> mlua::Result<()> {
        if bytes >= Self::LONG {
            check_deadline(self.lua)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod deadline_poll_tests {
    use super::*;

    #[test]
    fn long_work_is_checked_between_strides() {
        let lua = lua_past_deadline();
        let mut poll = DeadlinePoll::new(&lua);
        assert!(poll.step().is_err(), "the first step checks");
        assert!(poll.step().is_ok(), "the next one is within the stride");
        assert!(poll.check_before_long(16).is_ok());
        assert!(poll.check_before_long(DeadlinePoll::LONG).is_err());
    }
}

/// Chunk name of the Lua loop through which mlua drives every async host call
/// (`mlua::state::raw`); a test pins it so an mlua bump that renames it fails.
pub(crate) const ASYNC_POLL_SOURCE: &str = "=__mlua_async_poll";

/// Whether the interrupted frame is mlua's async poll loop. Only consulted
/// past a deadline.
fn in_async_poll(lua: &Lua) -> bool {
    lua.inspect_stack(0, |d| {
        d.source().source.as_deref() == Some(ASYNC_POLL_SOURCE)
    })
    .unwrap_or(false)
}

/// The interrupt past the deadline. Raise on every such interrupt, so a
/// pcall can swallow one but never escape, except in mlua's own poll loop:
/// raising there would kill the thread with its pending host futures still
/// on the stack, skipping their drop guards. That loop only polls and yields,
/// so the user code it returns to (CPU-bound) or the wall-clock layer
/// (parked) still ends the run. Kept out of line so the per-interrupt check
/// stays as small as it was before this path existed.
#[cold]
#[inline(never)]
fn past_deadline(lua: &Lua) -> mlua::Result<VmState> {
    if in_async_poll(lua) {
        Ok(VmState::Continue)
    } else {
        Err(deadline_error())
    }
}

/// Build a sandboxed VM for one-shot and the server pool. The step order is
/// load-bearing: strip globals → install capabilities → freeze → interrupt →
/// memory cap.
pub(crate) fn build_lua(
    config: &RuntimeConfig,
    serve: Option<&Registry>,
) -> Result<(Lua, Deadline), RunError> {
    let lua = Lua::new();
    // These survive `sandbox(true)`: `require` reads files bypassing lur.fs;
    // `getfenv`/`setfenv`/`loadstring` reach the writable global env itself,
    // which could be used to get around the per-call isolation of server mode.
    for name in ["require", "getfenv", "setfenv", "loadstring"] {
        lua.globals().set(name, mlua::Value::Nil)?;
    }

    crate::host_memory::install(&lua, config.memory_limit);
    crate::capabilities::install(&lua, config, serve)?;
    crate::coroutine_cap::install(&lua)?;

    lua.sandbox(true)?;

    let deadline: Deadline = Arc::new(Mutex::new(None));
    // Read back only by `lur.state.fetch` to tell its leader's own timeout
    // apart from an error its loader raised.
    lua.set_app_data(VmDeadline(Arc::clone(&deadline)));
    let hook_deadline = Arc::clone(&deadline);
    lua.set_interrupt(
        move |lua| match *hook_deadline.lock().expect("deadline mutex poisoned") {
            Some(at) if Instant::now() >= at => past_deadline(lua),
            _ => Ok(VmState::Continue),
        },
    );

    // Last, so construction/sandbox/injection do not count against the cap.
    lua.set_memory_limit(config.memory_limit)?;

    Ok((lua, deadline))
}

/// The only way a user script is loaded: as text. Luau does not verify
/// bytecode, and mlua would otherwise take a chunk for bytecode when its first
/// bytes look like it.
pub(crate) fn script_chunk<'a>(lua: &Lua, source: &'a str, name: &str) -> Chunk<'a> {
    lua.load(source).set_name(name).set_mode(ChunkMode::Text)
}

/// A single sandboxed Luau VM (one-shot mode).
pub struct Runtime {
    lua: Lua,
    deadline: Deadline,
    /// Drives async host calls and the wall-clock timeout layer.
    rt: tokio::runtime::Runtime,
    /// `@`-prefixed.
    chunk_name: String,
}

impl Runtime {
    pub fn new() -> Result<Self, RunError> {
        Self::with_config(RuntimeConfig::default())
    }

    /// `memory_limit` of 0 means unlimited.
    pub fn with_memory_limit(memory_limit: usize) -> Result<Self, RunError> {
        Self::with_config(RuntimeConfig {
            memory_limit,
            ..Default::default()
        })
    }

    pub fn with_config(config: RuntimeConfig) -> Result<Self, RunError> {
        let (lua, deadline) = build_lua(&config, None)?;
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(RunError::AsyncRuntime)?;
        let chunk_name = format!("@{}", config.chunk_name.as_deref().unwrap_or("script"));
        Ok(Self {
            lua,
            deadline,
            rt,
            chunk_name,
        })
    }

    /// Ends the VM without waiting for work left on Tokio's blocking pool, as dropping it
    /// would: a name lookup there can outlast the run, and its time limit, by seconds.
    pub fn shutdown(self) {
        let Self { lua, rt, .. } = self;
        drop(lua);
        rt.shutdown_background();
    }

    pub fn run(&self, source: &str) -> Result<(), RunError> {
        self.guarded(None, async_call::exec(&self.lua, self.chunk(source)))
    }

    pub fn run_with_timeout(&self, source: &str, timeout: Duration) -> Result<(), RunError> {
        self.guarded(
            Some(timeout),
            async_call::exec(&self.lua, self.chunk(source)),
        )
    }

    /// Map the top-level `return` to an exit code: a number → that
    /// code, `nil`/`false` → 1, anything else (including no `return`) → 0.
    pub fn run_to_exit_code(
        &self,
        source: &str,
        timeout: Option<Duration>,
    ) -> Result<i32, RunError> {
        // `eval` first tries `return <source>`, and Luau stops reading at a NUL,
        // so a file starting with one would exit 0. Loading it as it is refuses it.
        if source.starts_with('\0') {
            self.chunk(source)
                .into_function()
                .map_err(RunError::Script)?;
        }
        let run = async {
            let main = self.expression_or_block(source)?;
            async_call::call::<MultiValue>(&self.lua, &main, ()).await
        };
        let values = self.guarded(timeout, run)?;
        Ok(exit_code_of(values))
    }

    /// The function [`Chunk::eval_async`] would run: the source as an expression
    /// when it parses as one, else as it is.
    fn expression_or_block(&self, source: &str) -> mlua::Result<Function> {
        self.chunk(&format!("return {source}"))
            .into_function()
            .or_else(|_| self.chunk(source).into_function())
    }

    fn chunk<'a>(&self, source: &'a str) -> Chunk<'a> {
        script_chunk(&self.lua, source, &self.chunk_name)
    }

    /// Drive `fut` under both timeout layers: the interrupt kills
    /// CPU-bound code, `tokio::time::timeout` kills code parked on async I/O.
    fn guarded<T>(
        &self,
        timeout: Option<Duration>,
        fut: impl Future<Output = mlua::Result<T>>,
    ) -> Result<T, RunError> {
        let at = timeout.map(|d| Instant::now() + d);
        *self.deadline.lock().expect("deadline mutex poisoned") = at;
        crate::capabilities::raise::reset(&self.lua);

        // Outer Err = the tokio wall-clock layer fired (I/O-parked code).
        let outcome: Result<mlua::Result<T>, ()> =
            self.rt
                .block_on(with_timeout(&self.lua, &self.deadline, timeout, fut));

        *self.deadline.lock().expect("deadline mutex poisoned") = None;
        // Don't keep a rendered error table alive between runs.
        crate::capabilities::raise::reset(&self.lua);

        let result = match outcome {
            Err(()) => Err(RunError::Timeout),
            Ok(Ok(value)) => Ok(value),
            Ok(Err(e)) => Err(if is_memory_error(&e) {
                RunError::OutOfMemory
            } else if matches!(at, Some(at) if Instant::now() >= at) {
                RunError::Timeout
            } else {
                RunError::Script(e)
            }),
        };
        if matches!(result, Err(RunError::Timeout | RunError::OutOfMemory)) {
            reclaim(&self.lua);
        }
        result
    }
}

/// The wall-clock layer: await `fut` (a Lua call) for at most `timeout`
/// (`Err(())` once it elapses).
///
/// However this ends (completion, expiry, or this future being dropped), the
/// deadline is cleared *before* `fut` is dropped: mlua cancels a parked Lua
/// call by resuming it once with a terminate signal, and an interrupt still
/// raising past the deadline would abort that resume, orphaning the call's
/// pending host futures (and their drop guards, e.g. a `lur.state.fetch`
/// leader's) until the next GC. See [`reclaim`] for the other half.
///
/// After `fut` is dropped, [`state::end_run`](crate::capabilities::state::end_run)
/// removes any `lur.state.fetch` flight the run still leads (a leader parked
/// in a suspended coroutine), on every ending including cancellation.
pub(crate) async fn with_timeout<F: Future>(
    lua: &Lua,
    deadline: &Deadline,
    timeout: Option<Duration>,
    fut: F,
) -> Result<F::Output, ()> {
    // Drop order is the reverse of declaration: `_clear`, then `fut`, then
    // `_end`.
    let _end = EndRun(lua);
    let mut fut = std::pin::pin!(async_call::owned(lua, fut));
    let _clear = ClearDeadline(deadline);
    match timeout {
        Some(d) => tokio::time::timeout(d, fut.as_mut())
            .await
            .map_err(|_elapsed| ()),
        None => Ok(fut.as_mut().await),
    }
}

struct EndRun<'a>(&'a Lua);

impl Drop for EndRun<'_> {
    fn drop(&mut self) {
        crate::capabilities::state::end_run(self.0);
    }
}

struct ClearDeadline<'a>(&'a Deadline);

impl Drop for ClearDeadline<'_> {
    fn drop(&mut self) {
        if let Ok(mut d) = self.0.lock() {
            *d = None;
        }
    }
}

/// Call after a run that ended in a timeout or out of memory (with the
/// deadline cleared). The interrupt and the memory cap can raise inside
/// mlua's own async poll loop, killing the Lua thread with its pending host
/// futures still on its stack: nothing polls or drops them until a GC, and an
/// idle pooled VM may not collect for a long time. Their drop guards (a
/// `lur.state.fetch` leader handing off to its waiters) must run now. Only
/// these rare endings pay for the full collection.
pub(crate) fn reclaim(lua: &Lua) {
    let _ = lua.gc_collect();
}

pub(crate) fn is_memory_error(e: &mlua::Error) -> bool {
    match e {
        mlua::Error::MemoryError(_) => true,
        mlua::Error::CallbackError { cause, .. } => is_memory_error(cause),
        _ => false,
    }
}

fn exit_code_of(values: MultiValue) -> i32 {
    match values.into_iter().next() {
        Some(Value::Integer(n)) => n as i32,
        Some(Value::Number(f)) => f as i32,
        Some(Value::Nil | Value::Boolean(false)) => 1,
        None | Some(_) => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shutdown_does_not_wait_for_blocking_work() {
        let runtime = Runtime::new().unwrap();
        let (started, running) = std::sync::mpsc::channel();
        let (release, held) = std::sync::mpsc::channel::<()>();
        runtime.rt.spawn_blocking(move || {
            started.send(()).unwrap();
            let _ = held.recv_timeout(Duration::from_secs(30));
        });
        running.recv().unwrap();
        let asked = Instant::now();
        runtime.shutdown();
        assert!(asked.elapsed() < Duration::from_secs(10));
        drop(release);
    }

    /// The interrupt spares mlua's poll loop by its chunk name; an mlua bump
    /// that renames it must fail here, not silently strand drop guards.
    #[test]
    #[allow(clippy::disallowed_methods)] // No memory cap here.
    fn the_async_poll_loop_has_the_pinned_chunk_name() {
        let lua = Lua::new();
        let seen = Arc::new(Mutex::new(false));
        let hook_seen = Arc::clone(&seen);
        lua.set_interrupt(move |lua| {
            if in_async_poll(lua) {
                *hook_seen.lock().unwrap() = true;
            }
            Ok(VmState::Continue)
        });
        let pause = lua
            .create_async_function(|_, ()| async {
                tokio::task::yield_now().await;
                Ok(())
            })
            .unwrap();
        lua.globals().set("pause", pause).unwrap();
        let rt = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        rt.block_on(lua.load("for _ = 1, 3 do pause() end").exec_async())
            .unwrap();
        assert!(
            *seen.lock().unwrap(),
            "no interrupt ran in {ASYNC_POLL_SOURCE}"
        );
    }
}
