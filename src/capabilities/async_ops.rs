//! `lur.async`: `sleep` plus `all`/`race`/`settled`/`any`, mirroring
//! JS `Promise.*`, and `map` (concurrent `fn(item, index)` over an array).
//! Tasks interleave on one VM only at await points; when a combinator
//! settles early the rest are dropped (cancelled).
//!
//! Every combinator runs through [`drive`]: a `FuturesUnordered` holding at
//! most a *window* of futures (`--max-concurrency`, plus `map`'s per-call
//! `limit`), refilled as items finish. A long list therefore never parks
//! thousands of futures on the global semaphore (quadratic in list length),
//! and the first error returns immediately regardless of list length.
//!
//! A capped task holds its `--max-concurrency` permit while it runs, but not
//! while it waits for the tasks of a combinator call it made: [`drive`] hands
//! the permit back at its first wait and takes one again before the task runs
//! on. Otherwise tasks that wait for their own tasks could hold every permit
//! and leave those tasks none. See [`Lender`], and ARCHITECTURE.md, "Nested
//! combinators under `--max-concurrency`", for why this and not the
//! alternatives, and for what it does not cover.
//!
//! Error tables (`lur.validate`, `lur.serve.abort`) raised in a task reach
//! the combinator flattened to a string; [`fail`] recovers the table
//! ([`raise::recover`]) and `all`/`race`/`map` re-raise it through a
//! [`raise::raising_hot`] wrapper, so `pcall` around the combinator sees the
//! table. While tasks succeed the only extra cost is that wrapper's frame.

use std::cell::Cell;
use std::future::{Future, poll_fn};
use std::ops::ControlFlow;
use std::pin::pin;
use std::sync::Arc;
use std::task::Poll;
use std::time::Duration;

use futures_util::future::Either;
use futures_util::stream::FuturesUnordered;
use futures_util::{FutureExt, StreamExt};
use mlua::{Function, IntoLuaMulti, Lua, Table, Value};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use super::{argcheck, raise};
use crate::async_call;
use crate::host_memory::{Charge, Meter};
use crate::runtime::RunError;

/// A task's failure: the error table it raised (recovered), or any other error.
enum Failure {
    Table(Table),
    Other(mlua::Error),
}

/// Classify a task error; call it right after the task fails (see
/// [`raise::recover`]).
fn fail(lua: &Lua, e: mlua::Error) -> Failure {
    match raise::recover(lua, &e) {
        Some(t) => Failure::Table(t),
        None => Failure::Other(e),
    }
}

/// What a wrapped combinator's inner function returns on failure: the
/// sentinel carrying the error table for the wrapper to raise, or a plain `Err`.
fn outcome(sentinel: &raise::Sentinel, failure: Failure) -> mlua::Result<Value> {
    match failure {
        Failure::Table(t) => sentinel.raise(t),
        Failure::Other(e) => Err(e),
    }
}

/// Elements of a dense array table, or `None` when it has non-sequence keys.
fn array_items(t: &Table) -> mlua::Result<Option<Vec<Value>>> {
    let len = t.raw_len();
    let mut count = 0usize;
    for pair in t.clone().pairs::<Value, Value>() {
        pair?;
        count += 1;
    }
    if count != len {
        return Ok(None);
    }
    (1..=len)
        .map(|i| t.raw_get(i))
        .collect::<mlua::Result<Vec<Value>>>()
        .map(Some)
}

/// A list this short goes uncounted: it takes little beside the Luau coroutines
/// that wait for it and run it, and counting it would slow every small call.
const UNCOUNTED_ITEMS: usize = 16;
/// Host memory a listed item takes: its slot in the list and for its result.
const ITEM_BYTES: usize = 96;
/// And an item whose future exists, running or waiting for a permit.
const FUTURE_BYTES: usize = 512;

/// Charge for running `items` tasks, at most `window` at once, to be held
/// until the combinator returns.
fn charge_tasks(lua: &Lua, items: usize, window: usize) -> mlua::Result<Option<Charge>> {
    if items <= UNCOUNTED_ITEMS {
        return Ok(None);
    }
    let mut meter = Meter::new(lua);
    let futures = items.min(window.max(1));
    meter.add(
        items
            .saturating_mul(ITEM_BYTES)
            .saturating_add(futures.saturating_mul(FUTURE_BYTES)),
    )?;
    Ok(Some(meter.into_charge()))
}

/// The VM a combinator runs on, and the most futures it keeps alive at once.
#[derive(Clone, Copy)]
struct Window<'a> {
    lua: &'a Lua,
    size: usize,
    /// The VM is capped, so a task that makes the call may hold a permit to
    /// lend. An uncapped VM, the hot path, never looks for one.
    lends: bool,
}

/// The `max_concurrency` permit of a running task, where the combinator calls
/// the task makes can reach it, so that a call can hand it back while it waits.
struct Held {
    sem: Arc<Semaphore>,
    /// Empty while the task has lent it.
    permit: Cell<Option<OwnedSemaphorePermit>>,
}

tokio::task_local! {
    /// The permit of the capped task being polled. A task local, not a thread
    /// local, for the reason `LEADING` in `state.rs` gives: it follows the
    /// task's future, so the combinator calls the task makes see it and nothing
    /// else does, e.g. a sibling task or the script's own calls.
    static HELD: Held;
}

async fn acquire(sem: &Arc<Semaphore>) -> OwnedSemaphorePermit {
    Arc::clone(sem)
        .acquire_owned()
        .await
        .expect("semaphore never closed")
}

/// A task that has ended: its result, and the permit it still held.
struct Finished {
    result: mlua::Result<Value>,
    /// Always `None` on an uncapped VM.
    permit: Option<OwnedSemaphorePermit>,
}

/// What a combinator call does with the permit of the capped task that made
/// it, if it was made by one: the call's own tasks may need that permit, so the
/// call hands it back at its first wait. When the call ends, the task gets a
/// permit again before its code runs on, whatever the result: the permit of
/// the task that ended the call if there is one, so that it does not queue
/// behind tasks that wait for the result of this call (see [`drive`]), else a
/// new one. A call that settles at once never touches the permit.
///
/// A task that is cancelled while it waits has no permit to free, and one
/// cancelled while it waits for a new permit has not got it yet, so no
/// cancellation can free a permit twice or lose one.
struct Lender {
    /// False outside a capped task: the script's own calls, an uncapped VM.
    capped: bool,
    lent: bool,
}

impl Lender {
    fn new(lends: bool) -> Self {
        // `lends` first: an uncapped VM does not even look.
        let capped = lends && HELD.try_with(|_| ()).is_ok();
        Self {
            capped,
            lent: false,
        }
    }

    /// Passes `polled` on, lending the permit if it is the call's first wait.
    fn after_poll<T>(&mut self, polled: Poll<T>) -> Poll<T> {
        if !self.capped || self.lent || polled.is_ready() {
            return polled;
        }
        // Dropping the permit gives it back to the semaphore.
        self.lent = HELD.try_with(|held| drop(held.permit.take())).is_ok();
        polled
    }

    /// Gives the task a permit again if the call lent its own. `spare` is
    /// freed if the call did not.
    async fn reclaim(&self, spare: Option<OwnedSemaphorePermit>) {
        if !self.lent {
            return;
        }
        let Some(permit) = spare_or_queue(spare).await else {
            return;
        };
        // Without the task's scope (it is always there) the permit just drops.
        let _ = HELD.try_with(|held| held.permit.set(Some(permit)));
    }
}

/// `spare` if there is one, else a permit taken behind those already queued.
async fn spare_or_queue(spare: Option<OwnedSemaphorePermit>) -> Option<OwnedSemaphorePermit> {
    if spare.is_some() {
        return spare;
    }
    let sem = HELD.try_with(|held| Arc::clone(&held.sem)).ok()?;
    Some(acquire(&sem).await)
}

/// Poll `items` within `window`, creating the next future only when one
/// finishes. `on_result(index, result)` sees results in completion order;
/// `Break(b)` stops early, dropping (cancelling) everything in flight and
/// queued. Returns the break value, or `None` once every item finished.
/// The task that called the combinator does not hold its permit while this
/// waits (see [`Lender`]). Each finished task gives its permit back at once,
/// except the one that ends the call, a `Break` or the last of the list, whose
/// permit goes to the caller: keeping any other would starve the tasks still to
/// run, and returning it to the semaphore would let the tasks that queued
/// behind it take it, while some of them may be waiting for this very call.
async fn drive<T, F, B>(
    items: Vec<T>,
    window: Window<'_>,
    mut make: impl FnMut(usize, T) -> F,
    mut on_result: impl FnMut(usize, mlua::Result<Value>) -> ControlFlow<B>,
) -> Option<B>
where
    F: Future<Output = Finished>,
{
    let size = window.size.max(1);
    let mut queue = items.into_iter().enumerate();
    let mut pending = FuturesUnordered::new();
    let mut lender = Lender::new(window.lends);
    let mut spare = None;
    let outcome = loop {
        while pending.len() < size {
            let Some((i, item)) = queue.next() else { break };
            // `map`, not an async block, which would hold the future twice over.
            pending.push(make(i, item).map(move |finished| (i, finished)));
        }
        let next = poll_fn(|cx| lender.after_poll(pending.poll_next_unpin(cx))).await;
        let Some((i, Finished { result, permit })) = next else {
            break None;
        };
        let last = pending.is_empty() && queue.len() == 0;
        if let ControlFlow::Break(b) = on_result(i, result) {
            // Cancels pending calls; a poll is running, so no GC is.
            async_call::uncapped(window.lua, || drop(pending));
            spare = permit;
            break Some(b);
        }
        if last {
            spare = permit;
        }
    };
    lender.reclaim(spare).await;
    outcome
}

fn task_list(tasks: &Table) -> mlua::Result<Vec<Function>> {
    tasks.clone().sequence_values::<Function>().collect()
}

/// Run one task, holding a `max_concurrency` permit (if capped) until it
/// settles, except while it waits for a combinator call of its own. A `map`
/// call's `limit` is enforced by its window, so only this global permit is
/// taken here. The permit leaves with the result, for [`drive`] to place.
///
/// The capped path is boxed so that the future of an uncapped task, the hot
/// one, does not grow by the state of a capped one.
fn run_task(
    lua: &Lua,
    f: Function,
    args: impl IntoLuaMulti,
    sem: Option<Arc<Semaphore>>,
) -> impl Future<Output = Finished> {
    match sem {
        None => Either::Left(run_uncapped(lua, f, args)),
        Some(sem) => Either::Right(Box::pin(run_capped(lua, f, args, sem))),
    }
}

async fn run_uncapped(lua: &Lua, f: Function, args: impl IntoLuaMulti) -> Finished {
    let result = async_call::call(lua, &f, args).await;
    Finished {
        result,
        permit: None,
    }
}

async fn run_capped(
    lua: &Lua,
    f: Function,
    args: impl IntoLuaMulti,
    sem: Arc<Semaphore>,
) -> Finished {
    let permit = Cell::new(Some(acquire(&sem).await));
    let held = Held { sem, permit };
    let mut call = pin!(HELD.scope(held, async_call::call(lua, &f, args)));
    let result = call.as_mut().await;
    // The slot is empty at the end of the task, but for the permit it holds.
    let permit = call.take_value().and_then(|held| held.permit.take());
    Finished { result, permit }
}

/// Concurrency limits shared by every combinator.
#[derive(Clone)]
struct Limits {
    /// `max_concurrency` permits, when capped.
    sem: Option<Arc<Semaphore>>,
    /// A call can never run more than `max_concurrency` tasks, so that is also
    /// the most futures worth keeping alive for it.
    cap: usize,
}

/// `max_concurrency` caps concurrently running combinator tasks per VM; a task
/// waiting for the tasks of a combinator call of its own is not running.
/// `factory` is the VM's [`raise::factory`].
pub fn install(
    lua: &Lua,
    lur: &Table,
    factory: &Function,
    max_concurrency: Option<usize>,
) -> Result<(), RunError> {
    let async_tbl = build(lua, factory, max_concurrency)?;
    lur.set("async", async_tbl).map_err(RunError::from)
}

fn build(lua: &Lua, factory: &Function, max_concurrency: Option<usize>) -> mlua::Result<Table> {
    // Zero would park every task until the timeout; clamp for library callers
    // (the CLI rejects it earlier). A semaphore panics above `MAX_PERMITS`, a
    // limit no run can reach, so the clamp changes nothing observable.
    let max_concurrency = max_concurrency.map(|n| n.clamp(1, Semaphore::MAX_PERMITS));
    let limits = Limits {
        sem: max_concurrency.map(|n| Arc::new(Semaphore::new(n))),
        cap: max_concurrency.unwrap_or(usize::MAX),
    };
    // Arc: cloned into every call, and a `Table` clone is a registry ref.
    let sentinel = Arc::new(raise::Sentinel::new(lua)?);

    let async_tbl = lua.create_table()?;
    async_tbl.set("sleep", sleep_fn(lua)?)?;
    let all = all_fn(lua, &limits, &sentinel)?;
    async_tbl.set("all", raise::raising_hot(factory, all, &sentinel)?)?;
    async_tbl.set("settled", settled_fn(lua, &limits)?)?;
    let race = race_fn(lua, &limits, &sentinel)?;
    async_tbl.set("race", raise::raising_hot(factory, race, &sentinel)?)?;
    async_tbl.set("any", any_fn(lua, &limits)?)?;
    let map = map_fn(lua, &limits, &sentinel)?;
    async_tbl.set("map", raise::raising_hot(factory, map, &sentinel)?)?;
    Ok(async_tbl)
}

/// No Lua runs while parked, so only the wall-clock timeout (not the
/// interrupt) can cut this short.
fn sleep_fn(lua: &Lua) -> mlua::Result<Function> {
    lua.create_async_function(|_, ms: u64| async move {
        tokio::time::sleep(Duration::from_millis(ms)).await;
        Ok(())
    })
}

/// all: results in order; the first error re-raises and cancels the rest.
fn all_fn(lua: &Lua, limits: &Limits, sentinel: &Arc<raise::Sentinel>) -> mlua::Result<Function> {
    let limits = limits.clone();
    let sentinel = Arc::clone(sentinel);
    lua.create_async_function(move |lua, tasks: Table| {
        let sem = limits.sem.clone();
        let cap = limits.cap;
        let sentinel = sentinel.clone();
        async move {
            let funcs = task_list(&tasks)?;
            let _held = charge_tasks(&lua, funcs.len(), cap)?;
            let mut slots = vec![Value::Nil; funcs.len()];
            let failed = drive(
                funcs,
                Window {
                    lua: &lua,
                    size: cap,
                    lends: sem.is_some(),
                },
                |_, f| run_task(&lua, f, (), sem.clone()),
                |i, result| match result {
                    Ok(v) => {
                        slots[i] = v;
                        ControlFlow::Continue(())
                    }
                    Err(e) => ControlFlow::Break(fail(&lua, e)),
                },
            )
            .await;
            if let Some(f) = failed {
                return outcome(&sentinel, f);
            }
            let arr = lua.create_table()?;
            for (i, v) in slots.into_iter().enumerate() {
                arr.set(i + 1, v)?;
            }
            Ok(Value::Table(arr))
        }
    })
}

/// settled: { ok = true, value } / { ok = false, err } per task; a failing
/// task does not raise.
fn settled_fn(lua: &Lua, limits: &Limits) -> mlua::Result<Function> {
    let limits = limits.clone();
    lua.create_async_function(move |lua, tasks: Table| {
        let sem = limits.sem.clone();
        let cap = limits.cap;
        async move {
            let funcs = task_list(&tasks)?;
            let _held = charge_tasks(&lua, funcs.len(), cap)?;
            let mut slots: Vec<Option<Result<Value, Failure>>> =
                std::iter::repeat_with(|| None).take(funcs.len()).collect();
            // Not written to the result table yet: filling the Luau heap while
            // tasks still run would fail them for what `settled` holds.
            let mut kept = Meter::new(&lua);
            let refused = drive(
                funcs,
                Window {
                    lua: &lua,
                    size: cap,
                    lends: sem.is_some(),
                },
                |_, f| run_task(&lua, f, (), sem.clone()),
                |i, result| {
                    let result = result.map_err(|e| fail(&lua, e));
                    match count_message(&mut kept, &result) {
                        Ok(()) => {
                            slots[i] = Some(result);
                            ControlFlow::Continue(())
                        }
                        Err(refused) => ControlFlow::Break(refused),
                    }
                },
            )
            .await;
            if let Some(refused) = refused {
                return Err(refused);
            }
            let arr = lua.create_table()?;
            for (i, slot) in slots.into_iter().enumerate() {
                let entry = settled_entry(&lua, slot.expect("every task settles"))?;
                arr.set(i + 1, entry)?;
            }
            Ok(arr)
        }
    })
}

/// Count the message of a failure held outside the Luau heap; it can be as long
/// as the script likes.
fn count_message(kept: &mut Meter<'_>, settled: &Result<Value, Failure>) -> mlua::Result<()> {
    match settled {
        Err(Failure::Other(e)) => kept.add(e.to_string().len()),
        Ok(_) | Err(Failure::Table(_)) => Ok(()),
    }
}

fn settled_entry(lua: &Lua, settled: Result<Value, Failure>) -> mlua::Result<Table> {
    let entry = lua.create_table()?;
    match settled {
        Ok(value) => {
            entry.set("ok", true)?;
            entry.set("value", value)?;
        }
        Err(Failure::Table(t)) => {
            entry.set("ok", false)?;
            entry.set("err", t)?;
        }
        Err(Failure::Other(e)) => {
            entry.set("ok", false)?;
            entry.set("err", e.to_string())?;
        }
    }
    Ok(entry)
}

/// race: the first task to settle wins, success or failure.
fn race_fn(lua: &Lua, limits: &Limits, sentinel: &Arc<raise::Sentinel>) -> mlua::Result<Function> {
    let limits = limits.clone();
    let sentinel = Arc::clone(sentinel);
    lua.create_async_function(move |lua, tasks: Table| {
        let sem = limits.sem.clone();
        let cap = limits.cap;
        let sentinel = sentinel.clone();
        async move {
            let funcs = task_list(&tasks)?;
            if funcs.is_empty() {
                return Err(mlua::Error::RuntimeError("lur.async.race: no tasks".into()));
            }
            let _held = charge_tasks(&lua, funcs.len(), cap)?;
            let first = drive(
                funcs,
                Window {
                    lua: &lua,
                    size: cap,
                    lends: sem.is_some(),
                },
                |_, f| run_task(&lua, f, (), sem.clone()),
                |_, result| ControlFlow::Break(result.map_err(|e| fail(&lua, e))),
            )
            .await;
            match first.expect("a non-empty race settles") {
                Ok(v) => Ok(v),
                Err(f) => outcome(&sentinel, f),
            }
        }
    })
}

/// any: the first success wins; raises an aggregate error if all fail.
fn any_fn(lua: &Lua, limits: &Limits) -> mlua::Result<Function> {
    let limits = limits.clone();
    lua.create_async_function(move |lua, tasks: Table| {
        let sem = limits.sem.clone();
        let cap = limits.cap;
        async move {
            let funcs = task_list(&tasks)?;
            if funcs.is_empty() {
                return Err(mlua::Error::RuntimeError("lur.async.any: no tasks".into()));
            }
            let _held = charge_tasks(&lua, funcs.len(), cap)?;
            let mut errors: Vec<String> = Vec::new();
            // A message can be as long as the script likes.
            let mut kept = Meter::new(&lua);
            let ended_early = drive(
                funcs,
                Window {
                    lua: &lua,
                    size: cap,
                    lends: sem.is_some(),
                },
                |_, f| run_task(&lua, f, (), sem.clone()),
                |_, result| match result {
                    Ok(value) => ControlFlow::Break(Ok(value)),
                    Err(e) => {
                        // Aggregated as text; still empty the slot.
                        raise::recover(&lua, &e);
                        let message = e.to_string();
                        // Listed here, and copied into the aggregate.
                        match kept.add(2 * message.len()) {
                            Ok(()) => {
                                errors.push(message);
                                ControlFlow::Continue(())
                            }
                            Err(refused) => ControlFlow::Break(Err(refused)),
                        }
                    }
                },
            )
            .await;
            match ended_early {
                Some(result) => result,
                None => Err(mlua::Error::RuntimeError(format!(
                    "lur.async.any: all {} tasks failed: {}",
                    errors.len(),
                    errors.join("; ")
                ))),
            }
        }
    })
}

const MAP: &str = "lur.async.map";

/// `map`'s third argument.
struct MapOpts {
    /// Bounds this call's in-flight tasks.
    limit: Option<i64>,
    /// Omit failed items instead of failing fast.
    drop_errors: bool,
}

fn map_opts(opts: Value) -> mlua::Result<MapOpts> {
    let o = match opts {
        Value::Nil => {
            return Ok(MapOpts {
                limit: None,
                drop_errors: false,
            });
        }
        Value::Table(o) => o,
        other => {
            return Err(mlua::Error::RuntimeError(format!(
                "{MAP}: argument #3 must be table, got {}",
                other.type_name()
            )));
        }
    };
    let raw: Value = o.get("limit")?;
    let got = raw.type_name();
    let limit = argcheck::integer_arg(raw, MAP, 3).map_err(|_e| {
        mlua::Error::RuntimeError(format!(
            "{MAP}: argument #3 opts.limit must be an integer >= 1, got {got}"
        ))
    })?;
    if let Some(n) = limit
        && n < 1
    {
        return Err(mlua::Error::RuntimeError(format!(
            "{MAP}: argument #3 opts.limit must be >= 1, got {n}"
        )));
    }
    let drop_errors = match o.get::<Value>("drop_errors")? {
        Value::Nil => false,
        Value::Boolean(b) => b,
        other => {
            return Err(mlua::Error::RuntimeError(format!(
                "{MAP}: argument #3 opts.drop_errors must be boolean, got {}",
                other.type_name()
            )));
        }
    };
    Ok(MapOpts { limit, drop_errors })
}

/// map: fn(item, index) over an array, results in input order.
fn map_fn(lua: &Lua, limits: &Limits, sentinel: &Arc<raise::Sentinel>) -> mlua::Result<Function> {
    let limits = limits.clone();
    let sentinel = Arc::clone(sentinel);
    lua.create_async_function(move |lua, args: (Value, Value, Value)| {
        let limits = limits.clone();
        let sentinel = sentinel.clone();
        async move { run_map(&lua, &limits, &sentinel, args).await }
    })
}

/// A checked `map` call: the array's items, the mapper and the options.
struct MapCall {
    items: Vec<Value>,
    func: Function,
    opts: MapOpts,
}

fn map_call(lua: &Lua, args: (Value, Value, Value)) -> mlua::Result<MapCall> {
    let (list, func, opts) = args;
    let list: Table = argcheck::arg(
        lua,
        list,
        argcheck::ArgSpec {
            fname: MAP,
            n: 1,
            expected: "table",
        },
    )?;
    let func: Function = argcheck::arg(
        lua,
        func,
        argcheck::ArgSpec {
            fname: MAP,
            n: 2,
            expected: "function",
        },
    )?;
    let opts = map_opts(opts)?;
    let items = array_items(&list)?.ok_or_else(|| {
        mlua::Error::RuntimeError(format!(
            "{MAP}: argument #1 must be an array, got a table with holes or non-array keys"
        ))
    })?;
    Ok(MapCall { items, func, opts })
}

async fn run_map(
    lua: &Lua,
    limits: &Limits,
    sentinel: &raise::Sentinel,
    args: (Value, Value, Value),
) -> mlua::Result<Value> {
    let MapCall {
        items,
        func,
        opts: MapOpts { limit, drop_errors },
    } = map_call(lua, args)?;
    let window = limit
        .map_or(usize::MAX, |n| usize::try_from(n).unwrap_or(usize::MAX))
        .min(limits.cap);
    let _held = charge_tasks(lua, items.len(), window)?;
    let mut slots: Vec<Option<Value>> = vec![None; items.len()];
    let failed = drive(
        items,
        Window {
            lua,
            size: window,
            lends: limits.sem.is_some(),
        },
        |i, item| run_task(lua, func.clone(), (item, i + 1), limits.sem.clone()),
        |i, result| match result {
            Ok(v) => {
                slots[i] = Some(v);
                ControlFlow::Continue(())
            }
            Err(e) if !drop_errors => ControlFlow::Break(fail(lua, e)),
            Err(e) => {
                raise::recover(lua, &e);
                ControlFlow::Continue(())
            }
        },
    )
    .await;
    if let Some(f) = failed {
        return outcome(sentinel, f);
    }
    let arr = lua.create_table()?;
    for (n, v) in slots.into_iter().flatten().enumerate() {
        arr.set(n + 1, v)?;
    }
    Ok(Value::Table(arr))
}
