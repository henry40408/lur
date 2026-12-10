# Architecture

For developers working *on* `lur`; for usage see the [README](README.md).
Design rationale and known limitations sit next to what they explain: in the sections below
and in the `//!` docs of the `src/` modules. User-facing limits are in the README.

## Overview

One binary, two modes, one shared core:

```
                 ┌──────────────────────── src/main.rs ────────────────────────┐
                 │  CLI parse (clap) · config + policy resolution · mode select │
                 └───────────────┬─────────────────────────┬────────────────────┘
                       one-shot   │                         │  serve
                                  ▼                         ▼
                       runtime::Runtime            serve::Server
                       (1 VM, current-thread rt)   (VM pool, multi-thread rt,
                                  │                  router, cron schedulers)
                                  └───────────┬───────────┘
                                              ▼
                        runtime::build_lua  — the shared core
              sandboxed Luau VM · lur.* capabilities · deadline interrupt · memory cap
```

`src/lib.rs` is the library; `main.rs` is a thin CLI on top.

### Why Luau

- **Luau, not PUC Lua 5.4.** Untrusted scripts are in the threat model, and Luau's
  `sandbox(true)` (readonly globals, dangerous stdlib removed) is hardened at Roblox scale;
  a hand-rolled 5.4 sandbox would make every bug a lur CVE. Costs: Lua 5.1 dialect (no
  integer subtype, `goto`, `<close>`), smaller ecosystem. Revisit only if scripts become
  semi-trusted-only *and* 5.4 semantics become a hard requirement.

## Module map

| Path | Responsibility |
| --- | --- |
| `src/main.rs` | CLI, config/policy resolution, mode dispatch, exit codes. Not in the library. Writes with `report!`, never `eprintln!`/`print!`, which panic on a closed pipe. |
| `src/watchdog.rs` | Ends a script run that is still there after `--timeout` ([below](#blocking-calls-on-the-standard-streams)). Not in the library; uses `unsafe`. |
| `src/stdin.rs` | Standard input behind one buffer, with a deadline for each read. |
| `src/runtime.rs` | `build_lua`, one-shot `Runtime`, `RuntimeConfig`, `RunError`, timeout machinery. |
| `src/async_call.rs` | Every asynchronous call into Luau, [safe at the memory cap](#calls-at-the-memory-cap). |
| `src/coroutine_cap.rs` | Luau's builtins that [allocate on another coroutine](#other-coroutines-at-the-memory-cap) (`coroutine.close`, `debug.info`), made safe at the memory cap; `coroutine.close` also refuses a task's coroutine that waits for a call; uses `unsafe`. |
| `src/host_memory.rs` | Per-VM budget for memory native code holds outside the Luau heap: `Meter`, `Charge`. |
| `src/serve.rs` | Server mode: VM `Pool`, `Router`, dispatch, cron, graceful shutdown. |
| `src/client_io.rs` | *serve*: time limits on a client that stops sending a body or taking a response. |
| `src/color.rs` | `NO_COLOR`/TTY gate (`color_from_env`, `stderr_color`, `stdout_color`). |
| `src/diagnostics.rs` | `render`: rustc-style error snippet + filtered traceback, `lur: <msg>` fallback. |
| `src/docs.rs` | `render` for `lur docs` (embedded `docs/GUIDE.md`): pulldown-cmark → ANSI or plain text; `render_width` wraps table cells to a width from `terminal_width` (`COLUMNS` → `TIOCGWINSZ` → 80, no wrap when stdout is not a TTY), cell width via `unicode-width`. |
| `src/policy.rs` | `Policy`: allow/deny model (`strict()` / `loose()`) and its checks. |
| `src/config.rs` | TOML config parsing; profile/allowlist model. |
| `src/units.rs` | `parse_size` (binary, ×1024) and `parse_duration` for clap. |
| `src/capabilities/` | One submodule per `lur.*` table; `mod.rs::install` orchestrates. |
| `src/capabilities/storage/` | Backend seam: `Backend`/`Transaction` enums (`Sqlite`/`Postgres`), lazy `Shared` handle, `ExecResult`; `sqlite.rs` and `postgres.rs` own all backend-specific SQL, binding, row mapping, transactions, and kv. |
| `src/capabilities/html/{interrupt,sink,query}.rs` | HTML parsing, serializing and CSS queries that stop at the deadline; parsing and serializing also stop at the host memory budget. |
| `src/capabilities/html/cleaning.rs` | What `ammonia` copies as it cleans, added to the count of the tree `lur.html.sanitize` builds beforehand; it follows `ammonia`'s code, so recheck it when upgrading. |
| `src/capabilities/http/redirect.rs` | Follows `lur.http` redirects: policy check per hop, method rewrite, headers bound to an origin. |
| `src/capabilities/db.rs` | `lur.db` (`exec`/`query`/`tx`) over `storage::Backend`; hands `storage::Shared` to `kv`. |
| `src/capabilities/validate.rs` | `lur.validate`: schema nodes (opaque userdata), `parse`/`try`, issue collection; pure compute. |
| `src/capabilities/raise.rs` | The one way to raise a *table* as a Lua error (`raising`, or `raising_hot` + `Sentinel` on hot paths), give it a locked `__tostring` metatable (`error_meta`), and recover it after a `lur.async` task flattened it (`recover`). |
| `src/capabilities/kv.rs` | `lur.kv` over the backend's kv methods; owns the `IN_KV_UPDATE` reentrancy guard. |
| `src/capabilities/state/resume.rs` | `coroutine.resume`/`wrap`/`running` re-done as Luau C functions: they [cancel a call that waits inside a coroutine](#lurstate) with an error and count resume depth for `fetch` single-flight; uses `unsafe`. |
| `src/capabilities/storage/sqlite/lockdown.rs` | Restricts what script SQL may do on a SQLite connection (authorizer, defensive mode, removed function); uses `unsafe`. With `busy.rs`, `memory.rs`, `watchdog.rs`, `coroutine_cap.rs` and `state/resume.rs`, it holds all the crate's `unsafe` code. |
| `src/capabilities/storage/sqlite/busy.rs` | The busy handler of a pool connection: [waits for a lock](#sqlite-storagesqliters) as SQLite's own does, but gives up when the call was dropped. Uses `unsafe` to register the handler and in its two callbacks. |
| `src/capabilities/storage/sqlite/memory.rs` | The in-memory database that `--db :memory:` (or a `file:` URI naming memory) opens: SQLite's `memdb` VFS, one database per `RuntimeConfig` held open by a keeper connection, its size cap, and the classifier of `--db` spellings. Uses `unsafe` for one `sqlite3_file_control` call. |
| `src/capabilities/storage/sqlite/sqlx_defects.rs` | Refuses the two statements sqlx-sqlite cannot run before they reach it: `$0` (a panic while binding) and a NUL byte (a worker thread that spins). A text scan, not a security check. |

## Shared core: `build_lua`

Both modes build VMs via [`runtime::build_lua`](src/runtime.rs). Order is load-bearing:

1. **Strip `require`, `getfenv`, `setfenv`, `loadstring`.** They survive `sandbox(true)`:
   `require` reads `.luau` files off disk (bypassing `lur.fs`); the other three reach the
   writable global env itself, which a script could use to get around
   [per-call isolation](#per-call-isolation) on a pooled VM.
2. **`capabilities::install`** builds the `lur` table — must precede the freeze — and, as its
   last step, marks every capability table read-only (nested ones, e.g. `lur.crypto.hex`, are
   frozen by their own capability). `luaL_sandbox` only freezes one level, so without this
   `lur.json.encode = ...` would succeed and persist on a pooled VM. Capabilities must not
   keep mutable state in a lur-visible table; per-request results are created later and stay
   mutable. `every_lur_table_is_deeply_frozen` walks the tree so a new unfrozen table fails CI.
   `lur.state`'s install also replaces `coroutine.resume`, `wrap` and `running` (see
   [`lur.state`](#lurstate)), and `coroutine_cap::install`, right after, replaces
   `coroutine.close` and `debug.info` (see
   [below](#other-coroutines-at-the-memory-cap)); both only work before the freeze.
3. **`sandbox(true)`** freezes globals (`rawset` can't reopen them). Luau already lacks
   `os.execute`, `io`, `loadfile`/`dofile`, `package`.
4. **Deadline interrupt.** Reads a shared `Deadline = Arc<Mutex<Option<Instant>>>`; past the
   deadline it raises on *every* interrupt, so a `pcall` loop can't swallow it.
5. **Memory cap last**, so construction allocations don't count against it. Luau's cap sees
   only its own heap; native allocations made for a VM are charged to a second budget of
   the same size ([`host_memory`](src/host_memory.rs)), held in the VM's app data. Code
   that keeps or copies script-sized data in Rust holds a `Charge` for as long as it does,
   and charges as it allocates, holding no lock a finalizer could want.

### Sandbox rationale

- **Only `require` is a real escape** among the four stripped globals.
  `loadstring`/`getfenv`/`setfenv` can't reach `io`/`os`; they are stripped for least surface
  and to stop global bleed on pooled VMs. A policy-gated `require` via mlua's
  `create_require_function` is the natural future replacement for dropping it.
- **User scripts load as text only**, through `runtime::script_chunk`, in both modes. Luau
  does not verify bytecode, and by default mlua takes a chunk for bytecode when its first
  bytes look like it. Only chunks `lur` compiles itself load as binary (`raise.rs`).
- **Every table under `lur` is frozen, not just `lur`**, because otherwise one request could
  tamper with later ones on a pooled VM (e.g. forge `lur.validate.try`). The explicit
  per-capability freeze costs ~+2% on `vm_cold_start`. Rejected: a generic recursive walk
  (an mlua `pairs` Rust walk: +9%, from value-converting iteration, since every function
  value becomes a registry ref; a Luau walk: +24%, chunk compile). A raw `lua_next` walk
  would cost <1% but needs `unsafe`, which the crate denies.
  - Tables returned by functions are covered only by the rule in step 2 (capabilities must
    not keep mutable state in a lur-visible table), enforced in review.
  - Nothing had to move out of lur-visible tables: no capability wrote into one after install
    (state lives in Rust or closures).
  - Behaviour change: scripts can no longer monkeypatch or extend `lur.*`; use a local table.

### Two-layer timeout

- The **deadline interrupt** aborts CPU-bound Lua.
- **`tokio::time::timeout`** kills code parked on async I/O, where the interrupt never fires.

Applied in `Runtime::guarded` (one-shot) and `call_handler` (server), both through
`runtime::with_timeout` (which the app.lua top level also goes through, without a timeout,
for its end-of-run cleanup). Errors are classified as out-of-memory → `RunError::OutOfMemory`,
past-deadline → `Timeout`, else `Script`.

Neither layer reaches into a long native call, so one whose cost can grow far faster than
its input checks the deadline itself (`runtime::check_deadline` / `DeadlinePoll`): HTML
parsing, serializing and CSS queries, JSON encoding and `lur.validate` (shared tables and
schemas describe far more work than they hold), and each step of an XML path. In server
mode `call_handler` also covers reading the returned response table, which can run script
code through `__index`. The checks sit between pieces of work (a read of input, a candidate
element, a value), so each such piece still runs to its end.

Neither layer reaches a statement that `SQLite` runs on a connection's worker thread, which
a dropped call leaves running. A dropped `lur.db`/`lur.kv` call marks its connection
abandoned instead, and the connection stops its own statement: while it works, while it
waits for a lock, and before it commits (see [SQLite](#sqlite-storagesqliters)).

Cancelling a Lua call must run its host futures' drop guards *now* (a `fetch` leader hands off
in its `Drop`; pooled VMs are reused, not dropped). mlua runs every async host call from a
small Lua poll loop (`=__mlua_async_poll`); if that loop raises, the Lua thread dies with the
pending futures still on its stack and only a GC frees them. Three rules keep that from
happening:

- The interrupt never raises inside the poll loop (`in_async_poll`); past the deadline it
  raises in the user code the loop returns to, and parked code is left to the wall clock.
- `with_timeout` clears the deadline before dropping the call (on expiry or when its own
  future is dropped): mlua cancels a parked call by resuming it once with a terminate
  signal, which the interrupt would otherwise abort.
- After a run that timed out or ran out of memory, `runtime::reclaim` does a full GC as a
  backstop (the memory cap can also fail inside the poll loop). Only those endings pay for it.

#### Rationale

- **The deadline interrupt must keep raising.** Its error is an ordinary catchable Lua
  error; a fire-once abort would be swallowed by `while true do pcall(...) end`. The one
  exception is mlua's async poll loop (below); it still raises in every user frame.
- **Why the poll loop is exempt.** The tokio timer and the deadline expire together; the timer
  wakes the loop first, the interrupt raises in it, and the thread dies with the pending host
  futures on its stack. Nothing drops them until a GC, which an idle pooled VM may not run for
  a long time. Observed: a timed-out run on a reused VM left its `fetch` leader's flight in
  place, so later callers of that key waited until their own timeouts. With the skip, every
  other drop guard on a timed-out run (e.g. a cancelled `db.tx`) also runs promptly.
- **What the tests pin.** A unit test pins the poll loop's chunk name, so an mlua bump that
  renames it fails loudly. A serve test pins the skip itself: a timed-out handler's nested
  `lur.async` task holding a `db.tx` must release the write lock at once; only it fails
  without the skip. The other two rules (clearing the deadline, the backstop GC) are
  belt-and-braces no test can catch: with the skip, mlua's terminate resume already starts in
  the poll frame, and the memory cap failing inside that frame needs an allocation at exactly
  that point, which cannot be forced. They cost nothing on a normal run.
- **Why native calls poll.** Rejected: capping input sizes, which refuses honest large
  documents and says nothing about shared tables, and running the call on another thread
  to abandon it, since nothing could stop that thread.
- **Why `scraper`'s walks are written out.** Its parser, serializer and selector iterators
  take no hook, so `lur.html` feeds the parser a piece at a time into a sink of its own and
  the serializer into a writer, both of which check the time and count what is built, and
  walks the tree itself for queries, matching with `selectors`. Unit tests compare each
  against `scraper`'s own result.
- **Rejected:** a GC after every run (hot-path cost); a GC loop alone (one collection only
  frees one level of nested `lur.async` tasks).

#### Calls at the memory cap

mlua runs `Function::call_async` on a coroutine of its own and resets it (`lua_resetthread`)
when the future is dropped. After a failure or a cancellation that reset makes Luau allocate
smaller blocks, and mlua leaves it unprotected: when the memory cap refuses them, the Luau
exception unwinds into Rust and the process aborts, a server with every request on it. So all
such calls go through [`async_call`](src/async_call.rs), which drops them with the cap lifted:

- A call that ended is dropped by `call` itself.
- A pending call is dropped by whatever cancels it: `with_timeout` through `owned` (expiry,
  or its own future dropped), a combinator that settles early through `uncapped`. New code
  that can drop a pending call must do the same.
- `call` has no drop guard of its own. Its future often lives inside one Lua owns, which a GC
  can drop, and touching the state then panics; mlua resets nothing in that case.
- `clippy.toml` refuses mlua's async call methods elsewhere.

**Rationale.** No script code runs while the cap is lifted, and a reset takes the same small
amount whatever the coroutine ran. `call` is not an `async fn`, because a combinator keeps one
such future per running or waiting task. Rejected: collecting garbage before the reset (it
guarantees nothing, and costs a full GC per failed call), and a larger cap for the duration
(any fixed headroom is the same guess with a second number).

#### Other coroutines at the memory cap

Outside a protected call on it, no coroutine but the running one can raise an error. A refused
allocation there fails an assertion that release builds keep, and the process dies. Besides the
dropped calls above, four paths can allocate that way;
[`coroutine_cap`](src/coroutine_cap.rs) and `state/resume.rs` cover them:

| Path | Handling |
|---|---|
| `coroutine.close` resets the coroutine | Replaced: runs Luau's own with the cap lifted, once its arguments are known to be accepted. |
| `debug.info(co, ...)` reserves a stack slot on `co` | Replaced: reserves it first, protected and under the cap; if refused, the caller gets the memory error. |
| A resume nested too deeply stores `"C stack overflow"` on the coroutine | The string is held from the start, so Luau, which interns strings, allocates none. |
| `coroutine.resume` cancels a coroutine that waits for a lur call (reset, then a collection) | Both run with the cap lifted, as a dropped call does. |

Lifting the cap for `close` leaves the heap no larger: a reset only shrinks, holding both
sizes (about 1 KB more) for a moment. `debug.info` could grow it, one coroutine's stack at a
time, which is why it does not lift the cap. So it also reports the memory error for a
coroutine whose top frame already holds a million values, where Luau's own would not.
A Luau upgrade has to look for new paths (the version test in `state/resume.rs`).
The cancel runs the garbage collection that drops futures, so no future Lua can reach may
lock the VM or call `async_call::uncapped`/`owned` in its `Drop`: during a collection the
first panics and the second is forbidden.

#### Blocking calls on the standard streams

A read or write that waits for the other end is a syscall neither layer can interrupt.

- **Reads of stdin** (`stdin.rs`) wait in `poll` until the run's deadline. All of them go
  through one buffer of our own, because `poll` cannot see what `std::io::stdin` has
  buffered.
- **Everything else**, writes and the flush on the way out included, is left to a thread that
  watches a script run from outside (`watchdog.rs`). One second past `--timeout` it tries
  to write out what is buffered and to say why, waiting at most another second, then ends
  the process with `_exit`, since `exit` would flush the very stream that may be stuck.
  A run that ends by itself closes its VM with `Runtime::shutdown`, which leaves Tokio's
  blocking pool behind: a name lookup still running there would otherwise hold the process,
  and could turn a finished run into a `124`.
- **Rejected: `poll` before each write too.** It needs a replacement for Luau's `print`
  (C stdio cannot be waited on) and writes of at most `PIPE_BUF`; measured on a pipe,
  printing many lines and writing large strings became about seven times slower.
- **Rejected: `O_NONBLOCK`.** It is a property of the open file, shared with the parent
  process, and large writes to a terminal then fail part way.

## Capability layer

[`capabilities::install`](src/capabilities/mod.rs) fills the flat `lur` table in fixed order:

```
null · log · json · base64 · crypto · cookie · time · url · charset · html · xml · feed · validate · io · fs · http · env · db · kv · async · args · serve · state · text
```

`fs`/`http`/`env` get an `Arc<Policy>`; `db` gets the `--db` target, the config's shared
`MemoryDb` and the `--memory` cap, and passes the shared handle to `kv`; `async` gets the concurrency cap; `serve` gets a `Registry` only under
`lur serve` (`None` in one-shot, so `lur.serve.*` raises).

Scalar arguments go through `argcheck::arg` (keeps mlua coercion, raises
`lur.<cap>.<fn>: argument #<n> must be <type>, got <type>`) and `argcheck::integer_arg`
(rejects fractional numbers). Table/closure-taking APIs (`http`, `serve`, `db`, `async`)
validate their own arguments.

### Policy enforcement

[`Policy`](src/policy.rs) is deny-by-default, shared into callbacks via `Arc`. `strict()`
grants nothing; `loose()` grants everything. Enforced at each capability:

- **`lur.fs`** canonicalizes to pick the granting root (defeating `..` and symlink escapes),
  then opens the file beneath that root's `cap-std` directory handle, so a symlink swapped in
  after the check cannot lead out of the root. A file root's handle is on the parent
  directory, which also holds files outside the grant, so opening a file root follows no
  symlink. Known limitation: hard links are not detected, so a file linked into a granted
  place is granted. Rejected: refusing files with more than one link, which also refuses
  files that are hard-linked on purpose (package stores, deduplicated trees).
  The open passes `O_NONBLOCK` and `fstat` then decides: `read` takes only a regular file of
  at most `memory_limit` bytes (checked on the size and again on the bytes read, since a file
  can grow); `write` takes a regular file or a character device, and clears the flag before
  writing, because a terminal honours it and would fail partway. These calls block in a
  syscall, so neither timeout layer can interrupt them, and a FIFO's open or a device's read
  would wait for good. Rejected: running the call on a thread so the timeout can abandon it,
  which leaves the thread and the file open for as long as the wait lasts.
- **`lur.http`** checks every request and redirect hop against the net allowlist, uses a DNS
  resolver rejecting loopback/private/link-local IPs unless `--allow-private` (SSRF guard),
  caps a call at 10 requests (redirects included) and the buffered body (`--max-http-body`),
  and always verifies TLS. Redirects are followed by `http/redirect.rs`, not reqwest: each
  hop is built from the one before, so credentials and `Host` dropped on leaving an origin
  stay dropped. IP literals bypass the resolver, so `url_allowed` is their sole private-IP check; system
  proxy env vars (`HTTP_PROXY`, `HTTPS_PROXY`, `ALL_PROXY`) are ignored on purpose: through a
  proxy the name is resolved remotely and bypasses the resolver.
- **`lur.env`** returns `nil` for both denied and unset, so it isn't an existence oracle.
  `Policy::allows_env` refuses any name containing `=`, even under allow-all: macOS
  `getenv` stops there and would read a variable other than the one granted. Under strict,
  an allowlist entry containing `=` is a startup error.
- **Net rules** are validated when the policy is built, not when a request is made. A rule
  that cannot be read, or whose host `url::Host::parse` would spell differently, letter case
  aside (so no request could match it), fails startup instead of widening or doing nothing.

## One-shot mode

[`Runtime`](src/runtime.rs) owns one VM and a current-thread tokio runtime.
`main.rs::run_one_shot` builds a `RuntimeConfig` and calls `run_to_exit_code`, which maps the
chunk's top-level `return` to an exit code: number → that code, `nil`/`false` → 1,
anything else or no return → 0.

## Server mode

[`Server::load`](src/serve.rs) builds a multi-thread runtime and `pool_size` pre-warmed VMs.
Each VM runs `app.lua` once to *collect registrations* (`lur.serve.http`/`cron` push into a
per-VM `Registry`). Handler closures stay in each VM, indexed by id; the host keeps only
metadata. All VMs must register identical routes and jobs in the same order, or `load` rejects
the app (ids wouldn't line up).

### VM pool

```
Pool { available: Mutex<Vec<Vm>>, permits: Semaphore }
```

`checkout()` acquires a permit, pops a VM and restores its globals (see
[Per-call isolation](#per-call-isolation)). The `CheckedOut` guard pushes the VM back on
`Drop` *before* releasing the permit, so a woken waiter always finds a VM. Exclusive ownership
per call is what makes restoring the globals safe; pool size caps concurrent handlers.

A request waits for a permit for at most the per-event timeout (`checkout_within`, **503**),
and its handler then gets the whole timeout. One budget for both was measured and rejected:
the permit queue is first-in, first-out, so under sustained overload nearly every request got
a VM with little time left and was cut off part-way through (1 success in 25 with one VM, a
0.8 s handler, a 1 s timeout and a request every 0.4 s; 13 with separate limits).

**Rationale.**

- **`app.lua` top level runs once per pooled VM**, so it must be idempotent
  (`CREATE TABLE IF NOT EXISTS`, etc.).

### Routing

[`Router`](src/serve.rs) parses paths into `Static` / `Param` (`:name`, or trailing `:name?`)
segments. `resolve` picks the most specific match regardless of registration order: static
beats param at the same position; a concrete method beats `ANY` as tiebreak. Two routes of
the same method and the same static/param shape (counting every length an optional param
allows) are rejected at load; `/u/:id` and `/u/me` coexist, `/u/:id?` and `/u` do not.
Params are percent-decoded to raw bytes as `req.params`.

### Request lifecycle

A connection that cannot be accepted is logged and retried after a pause, which shutdown
interrupts; it never ends the accept loop. `--client-timeout` bounds a client that stalls:
hyper's header-read timeout covers the whole request head, including the wait for it on an
idle connection; [`collect_body`](src/client_io.rs) bounds each pause in the body (**408**);
and `WriteLimited` fails a response write that stays blocked, which also cuts off a very slow
reader (see its module docs). The stream's reads are not timed, because hyper keeps one
pending while a handler runs.

`handle` (hyper adapter) → `dispatch_async`:

1. Body over `--max-body` → **413** before routing; the VM never sees it. `handle` reads the
   body through `http_body_util::Limited`, so reading stops at the cap instead of buffering
   an oversized (or chunked, length-less) body first.
2. No route → **404**.
3. `checkout_within()`, `build_req` (`method`, `path`, `params`, `query`/`query_all`, `headers`,
   `cookies`, `body`, streaming `read`, `json()`), then `call_handler` under the two-layer
   timeout.
4. Returned table → `response_from`, still under that timeout (`status` default 200, must be 100–599; `headers`
   expanded to validated pairs, CR/LF and framing headers rejected; `body` default
   empty); timeout → **503**; uncaught `lur.serve.abort` → its status with a JSON body;
   other Lua error or bad return → logged, **500**. Handler errors never bring the server
   down.

Chunks are named from the CLI path (`script` if unnamed), so errors read `app.lua:2:`.
Handler and cron errors go through the same `diagnostics::render` as one-shot.

The body is a one-shot cursor (`BodyStream`): once `req.read(n)` streams it, `req.body` and
`req.json()` / `req.form()` / `req.form_all()` / `req.valid_body` raise instead of
returning a partial body.

### Per-call isolation

All script code in a VM shares one writable globals table over the frozen builtins.
`LoadedGlobals` records its entries once `app.lua` has run, and `checkout()` puts them back
before anything runs: globals a previous run added are gone, and ones it changed or removed
return. Together with stripping `getfenv`/`setfenv`/`loadstring` (no script can hold the
table itself), this prevents cross-request global bleed.

**Rationale.**

- **One table, restored, because every function must agree on what a global is.** A
  throwaway environment set on the handler alone reaches neither the functions `app.lua`
  defined at load, which keep writing to the shared table, nor closures kept from an earlier
  run, which keep that run's environment.
- **Rejected:** a proxy environment forwarding to a per-run table (every global access goes
  through metatables, and Luau drops its import and fastcall optimisations); re-running
  `app.lua` for every call (repeats its load-time side effects).
- **Restore on checkout, not on return**, so a run that was dropped midway needs no cleanup
  of its own, and a failed restore fails that call instead of passing unnoticed.
- **Restoring and building `req` retry once after a full GC** if they run out of memory.
  Luau does not collect when an allocation fails, so garbage left under the `--memory` cap by
  a run that ended normally would otherwise fail every later call on that VM.
- **Host code does not read the globals during a run.** It takes the builtins it needs at
  install, or while building `req`, since a run may shadow `lur` or `string`.
- **Only global bindings are restored.** What a run writes into a table or upvalue created
  at load persists on that VM and can't be prevented. Rule: never stash request data there;
  use `lur.state`/`lur.kv`.

### Cron

Each job runs a `cron_loop`: a `Ticker` finds the next fire from the 6-field spec, the loop
sleeps (or stops on shutdown) and asks the ticker again, and runs on a pooled VM once the
ticker says the tick is due. Single-flight by default (an `AtomicBool` skips a tick while the
previous run is in flight; `overlap = true` allows concurrency). Missed ticks are never
replayed. A per-job `timeout` overrides the per-event timeout. Errors and timeouts are logged
with the job name, never propagated.

Ticks are decided by the wall clock, but the sleep is a monotonic timer, so it can return
before the wall clock reaches the tick (clock slew, or a clock stepped back). A wake therefore
never fires by itself: the ticker compares the wall clock with the scheduled instant and the
loop sleeps the remainder if it is early. A tick at or before the last one fired is never
scheduled, so one scheduled instant runs at most once, unless the clock is set back past the
tolerance below.

- **Sleep cap.** No sleep is longer than 60 s (`MAX_SLEEP`); the loop re-reads the clock and
  asks the ticker again. A clock step or a host suspend during a long sleep is therefore seen
  within a minute, not when the original sleep would have ended. A re-poll that is still early
  sleeps again and never fires.
- **Step back detection** compares two consecutive readings of the wall clock, and readings are
  as far apart as the sleep in progress (up to 60 s). A step back of S during a sleep of W
  shows as W - S, so it is noticed only when S is more than W plus the 5 s tolerance
  (`CLOCK_STEP_TOLERANCE`): about 65 s for a job that runs every minute or less often, about
  15 s for one that runs every 10 s, about 6 s for one that runs every second.
- **Small step back** (a leap second, slew, or any step under that threshold) keeps the
  schedule's place. A tick that already fired does not fire again; the next run is only
  delayed. Nothing is logged.
- **Larger step back** is a clock being set right (for example an RTC read 8 h ahead at boot,
  then corrected by NTP). The ticker drops the tick it was waiting for and the last tick fired,
  logs `cron[<name>]: wall clock moved back by <step>; rescheduling` at warn level, and
  schedules from the new time. Holding on to the old state would silence the job for as long
  as the step. The price: ticks the clock re-reads after such a step run again, because they
  are on the new timeline, and a tick that fell inside the sleep where the correction happened
  is lost (at most one tick per correction; missed ticks are never replayed). Many small steps
  in quick succession add up and can also trigger a reset.
- **Forward jump or late wake** fires the overdue tick once; the ticks it skipped are not
  replayed (unchanged). If the clock is then corrected back, the rule above applies.

**Known limitations.**

- UTC only (no timezone setting), in-memory schedule, no `@every` interval syntax.

### Graceful shutdown

`run_with_shutdown` fans one shutdown future (SIGTERM/SIGINT, or any future in tests) out to
the accept loop and cron loops via a `watch` channel. Connections are wrapped by hyper-util's
`GracefulShutdown`, which tells idle keep-alive ones to close and lets in-flight requests
finish; cron runs are tracked by a tokio-util `TaskTracker`. After accept stops, both are
awaited, bounded by `--shutdown-grace`. Stragglers are aborted when the runtime drops.

## State & storage

- **Seam.** `db.rs`/`kv.rs` call the backend-neutral `Backend` enum;
  `StorageTarget::resolve` picks the backend from `--db` (`postgres://`/`postgresql://` →
  Postgres; `:memory:` or a `file:` URI naming memory → the in-memory SQLite database;
  `cache=shared` on a file → an error; else a SQLite path) and `Shared::ensure` opens it on
  first use. The kv value
  model (opaque bytes vs. integer counter) is defined at the seam.
- **SQL safety.** Dynamic SQL is wrapped in `sqlx::AssertSqlSafe` at the statement-building
  sites in `storage/sqlite.rs` and `storage/postgres.rs`; user values stay in bind params.
- **`lur.kv`.** `add`/`cas`/`incr`/`decr` are single statements; `update` (read-modify-write)
  uses the backend's `kv_update` transaction. `get` always returns bytes (counters as
  decimal strings). A counter is an `i64`: a step that would leave that range raises and
  writes nothing. SQLite would store the sum as a `REAL`, so the upsert's `WHERE` admits only
  a value inside the range `counter_range_for_step` computes in Rust (and `typeof` integer);
  a refused call then reads the row to word its error (best effort, it may be stale). Postgres
  `BIGINT` addition fails the statement itself (SQLSTATE 22003), and the `WHERE` also refuses
  a counter row without a number, so no refused call writes.
- **Expiry.** Every `lur_kv` row has a nullable `expires_at` (epoch ms; `NULL` = never). A row
  with `expires_at <= now` is absent for every op, and `now` is read in Rust (`now_ms`), never
  from the database clock, so SQLite and Postgres agree. Expired rows are deleted when the pool
  opens and, at most hourly (`PurgeClock`), after a `set`/`add`/`incr`; reads don't delete.
  `open` adds the column to older tables (SQLite: `pragma table_info` check, tolerating a lost
  race; Postgres: `ADD COLUMN IF NOT EXISTS`). `incr` is one upsert that restarts an expired
  row and sets the expiry only if the row has none (or `renew_ttl`).
- **`lur.http` cache** is an in-memory `HttpCache` (`http.rs`) held in `RuntimeConfig` and
  shared by every pooled VM like `lur.state`, so it works without `--db`. This is the one
  Rust-side shared state besides `StateStore`; it is never exposed to VMs except through
  `opts.cache` and `lur.http.cache_clear()`. Policy check → build request → key → lookup; the
  key is a SHA-256 of method, final URL and all request headers. Entries are `Arc`s with an
  `Instant` expiry; expired ones are dropped on lookup and swept at most once a minute on
  insert. Size is bounded by `--http-cache-max-entries` / `--http-cache-max-bytes` (`0` =
  unlimited): a `BTreeMap<tick, key>` recency index (no new dependency) gives LRU order, a
  hit re-stamps the entry, and an insert over either cap drops expired entries (free) and
  then pops the oldest; a single entry larger than the byte cap is not stored. Sizes count
  body + headers + key, not allocator overhead.
- **`lur.text.replacer`** (`capabilities/text.rs`): an immutable byte trie (`Arc<Matcher>`),
  one per `replacer` call. `match` only changes which candidate on the walk wins (lowest
  pair index vs deepest), so both modes share one structure. `ReplacerStore` (in
  `RuntimeConfig`, shared by the pool) keeps `Weak` handles by `opts.key`; the matcher
  lives while some VM holds a userdata. Each matcher charges its estimated size to a
  counter (per VM in app data, or the store's for keyed) and releases it on drop; over
  `--replacer-max-bytes` it runs a GC and, if still over, raises. No shared mutable state
  is reachable from a script besides this keyed registry.
- **Invariants:** kv counters are integers and never leave the `i64` range; `kv.get` returns
  bytes; `db.tx`/`kv.update` are write transactions; integer steps (`kv.incr`/`decr`,
  `state.incr`/`decr`) reject fractions.

### SQLite (`storage/sqlite.rs`)

- `SqliteBackend` owns a lazily opened `sqlx` pool (WAL, file auto-created) and
  `lur_kv(key TEXT PRIMARY KEY, value BLOB, expires_at INTEGER)` — counters are stored as
  SQLite integers.
- Write transactions (`db.tx`, `kv.update`) use `BEGIN IMMEDIATE`.
- **In-memory database** (`storage/sqlite/memory.rs`). `RuntimeConfig.memory_db` holds one
  `MemoryDb` that every VM built from the config shares, like `state` and `http_cache`, so
  `lur serve` has one database for all its pools. It is SQLite's `memdb` VFS under a name of its
  own (`/lur-memory-<n>`, journal in memory), opened by `SqliteBackend::open_memory` through the
  same `open_pool_with` and pool options as a file. Rationale and the rejected alternatives are
  in the module docs; the points that bind other code:
  - **Never open a memory database with a shared cache.** A reader that the cache's table lock
    fails waits, in sqlx's `unlock_notify`, for the writer's transaction to end, and the
    `db.tx` body that is the writer is waiting for that reader. `memdb` gives the reader
    `SQLITE_BUSY` instead, and the 5 s `busy_timeout` bounds it. A shared cache on a file has
    the same cycle, so `resolve` refuses it.
  - **A keeper connection holds the database.** `SQLite` frees a `memdb` database with its
    last connection, and the pool closes connections (idle, or changed by script SQL), so
    `MemoryDb` keeps one connection that runs no SQL. It is why the data outlives the pool.
  - **The size limit is the database's own** (`SQLITE_FCNTL_SIZE_LIMIT` through the keeper),
    set when the database is created from `memory_limit`; a script's `PRAGMA max_page_count`
    changes only its connection. With `--memory 0` the `memdb` default of 1 GiB stands. The
    limit is clamped to `MAX_SIZE_LIMIT` (2147483391, `SQLITE_MAX_ALLOCATION_SIZE`): `memdb`
    grows the store to twice what a write needs, up to the limit, and a request above that
    size fails with `disk I/O error`, not `database or disk is full`.
  - **A writer excludes every other connection**, since `memdb` has no WAL: while one holds a
    write transaction, the others, readers too, wait for the busy timeout and then fail with
    `database is locked`. A call made outside `tx` while a `db.tx` of the same script is open
    fails that way. A read, `kv.set` and `kv.delete` fail after about 5 s, and a write that
    `retry_busy` repeats (`db.exec`, `kv.add`, `kv.incr`, `kv.expire`, `begin`) after about 25
    to 27 s. A `lur.kv` call inside a `kv.update` transform does not wait: `reject_kv_reentry`
    refuses it. The nested call is not detected earlier, because a statement of another
    `lur.async` task has to wait for the transaction, not fail, and from the call alone the
    two look alike.
- Lock contention has two complementary layers: a 5 s `busy_timeout` waits out ordinary
  write-lock contention; `retry_busy` (5 attempts, full-jitter backoff) covers locks the busy
  handler can't wait on — the WAL pragma on a fresh connection and fail-fast lock upgrades.
  `retry_busy` wraps single-statement writes (`db.exec`, `kv.add`/`cas`/`incr`/`decr`),
  `begin`, and `open_pool` (connect + `lur_kv` DDL), i.e. only where no user code has run, so a
  retry never duplicates a side effect.
- The `busy_timeout` wait is `storage/sqlite/busy.rs`: the same pauses and total as SQLite's
  own handler, but in 5 ms slices that look for the abandoned mark (see the cancellation
  invariant below). `prepare_connection` installs it on every pool connection, and not on the
  keeper connection of an in-memory database, which runs no SQL.
- **Invariant: every connection is restricted before use** (`storage/sqlite/lockdown.rs`,
  installed by the pool's `after_connect`), so script SQL stays within the `--db` database:
  `ATTACH`, `DETACH`, `VACUUM INTO` a named file and pragmas with a process-wide or
  filesystem effect are refused, the `fts3_tokenizer` function is removed, and defensive mode
  is on. A connection that cannot be restricted is never used. Open any new connection to that
  database with the same pool options. The module docs give the reasons and limits.
- **Invariant: only `lur` begins and ends transactions.** The authorizer refuses transaction
  statements, and savepoints outside a `lur` transaction (but for the one `FTS3`'s
  `optimize` function opens while it runs). `lur` runs its own through
  `Session::run_control` (`storage/sqlite/session.rs`) and `sqlx::raw_sql`, which is never
  cached: the authorizer is asked only when a statement is compiled, so a cached statement
  runs unchecked. For the same reason `db.tx` keeps script SQL that may hold a savepoint
  statement out of the cache (`transaction::may_be_cached`).
- **Invariant: a changed connection is not reused.** The pool's `after_release`
  (`lockdown::is_reusable`) closes a connection that is mid-transaction, or on which script
  SQL used a settings pragma or created something in `temp`.
- **Invariant: a cancelled call's statement commits nothing** (`storage/sqlite/cancel.rs`).
  Dropping a query future leaves the connection's worker thread running the statement, so
  dropping it marks the connection abandoned, and the connection looks for the mark in three
  places: a progress handler (every 10 instructions) interrupts a statement between its
  instructions, a commit hook refuses to commit, and the busy handler (`busy.rs`) stops
  waiting for a lock, so a statement that waits for the write lock fails at once with
  `database is locked` instead of holding its connection for the rest of the `busy_timeout`.
  Autocommit statements go through
  `cancel::execute`/`fetch_all`/`fetch_optional`, a script's statements in `db.tx` through
  `Session::watch`, the statements that open a transaction (`PinnedTransaction::begin`) through
  `Session::watch` as well, and an unended `PinnedTransaction` abandons its connection when
  dropped. A statement run straight on the pool escapes this, as the expired-key sweep does on
  purpose.
  `lockdown::is_reusable` takes the mark back once the worker has finished, and keeps the
  connection if nothing else is left on it. The pool's ping before each use is off, since
  asking a connection for its session is already a round trip.
  - **Why not `sqlite3_interrupt`.** SQLite looks at it only where it looks at the progress
    handler, and not while a busy handler sleeps, so it reaches nothing the mark does not,
    and it does nothing to a statement that has not begun.
  - **Why a handler of our own.** SQLite's `busy_timeout` handler sleeps for the whole
    timeout without looking at anything, so a waiter dropped meanwhile kept its connection for
    up to 5 s and ten of them left the pool empty. Rejected: a shorter `busy_timeout`, which
    makes writers that have to wait fail. The handler copies SQLite's pauses and total, so
    contention between writers is as before. `busy.rs` holds the `unsafe` code this takes: the
    FFI registration and its two callbacks.
  - **The progress interval is 10 instructions**, not 1000. A statement that calls a slow
    function for each row is stopped after about that many instructions' worth of rows, and
    at 1000 that kept a connection busy for over a second. The price is small: on a CPU-bound
    scan of 5 million rows, 10 is about 2% slower than 1000, and 1 is about 13% slower.
  - **Known limits.** Neither handler is looked at inside one SQL function call, so a call
    that builds one huge value (`randomblob(n)`, `replace` over hundreds of MB) runs to its
    end, bounded by SQLite's value size limit (`SQLITE_MAX_LENGTH`, 1e9 bytes). A script that
    runs `PRAGMA busy_timeout = n` puts SQLite's handler back on its connection, so a call
    dropped while it waits for a lock goes on waiting for up to `n` ms. `n` can be as large as
    2147483647 (about 24.8 days): one call can then hold its connection until the other writer
    releases the lock, and ten such calls exhaust the pool.
- **Invariant: a transaction that leaves foreign keys unchecked checks them before commit.**
  `db.tx(fn, { foreign_keys = false })` turns `foreign_keys` off before `BEGIN IMMEDIATE`, the
  only time SQLite takes the change, marking the connection changed so that it is closed.
  `commit_checked` then runs `PRAGMA foreign_key_check` and rolls back on any row. Inside a
  transaction, setting the pragma is refused, since SQLite would ignore it. Rejected:
  `PRAGMA defer_foreign_keys`, which still runs `ON DELETE` actions and fails the commit of a
  create-copy-drop-rename rebuild. The check covers the whole database, so its cost grows with
  the data and an older violation also stops the commit.
- **Rolled-back transactions.** Some errors make SQLite roll back by itself, and statements
  after that would commit one by one. After a failed statement, `SqliteTransaction` asks
  whether the transaction is still open; if not, it refuses all further work. After a
  cancelled one (`lur.async.race`/`all`) it drops the transaction without asking: whether the
  statement took effect depends on timing.

### Postgres (`storage/postgres.rs`)

- `PgBackend` owns the `PgPool`, `$n` binding, row→Lua mapping (core scalar types only; other
  columns raise a cast-to-text error), and `lur_kv(key TEXT PRIMARY KEY, kind SMALLINT,
  bytes BYTEA, num BIGINT, expires_at BIGINT)` — `kind = 0` opaque bytes, `kind = 1` integer
  counter in `num`.
- **Invariant: script SQL goes through `script_query`**, which puts the parameter types into
  the statement cache key. `sqlx` keys that cache by SQL text alone, so a plain
  `sqlx::query` would send a later call's bytes under the first call's types.
- **Invariant: only `lur` begins and ends transactions.** `script_query` refuses SQL whose
  first words would (`storage/postgres/statement.rs`); the extended protocol carries one
  statement per call, so no later one can follow.
- **Invariant: a connection's session lasts one call.** The pool resets every connection it
  gets back, and pings only those idle for a while, so one lost sooner fails one call
  (`storage/postgres/session.rs`); build pools with `session::pool_options`.
- **A connection left busy is closed.** A dropped call returns its connection while the
  statement still runs. A release that outlasts a limit closes it, and
  `client_connection_check_interval`, set on every connection over any configured value,
  makes the server stop the statement. So an autocommit statement that ends within the limit
  still commits. Where the server rejects the setting, the release waits, since closing would
  leave a backend running outside the pool's limit. Known limit: a statement that turns the
  setting off, or waits where the server does not check, does run on outside that limit.
  Rejected: closing on every drop, which needs a guard at each call site and reconnects even
  after a quick statement; a cancel request or `pg_cancel_backend`, which need the backend
  key or process id `sqlx` hides; wrapping autocommit statements in a transaction, two more
  round trips each.
- **Aborted transactions:** Postgres answers `COMMIT` of an aborted transaction with a silent
  rollback. After a failed statement, `db.tx` runs a probe first and raises if the server
  refuses it; a transaction recovered through a savepoint commits.
- **Isolation:** single statements run at `READ COMMITTED` (atomic, no retry). `db.tx` and
  `kv.update` use `SERIALIZABLE` on a pinned connection; conflicts abort with SQLSTATE
  `40001`, surfaced with a stable, locale-independent message (`map_pg_error`) rather than
  retried, since the body may have had side effects. The abort hits an in-transaction
  statement about as often as `COMMIT` (~50/50) — don't assume commit-only. No
  `retry_busy`/`busy_timeout` layer. `db.tx` opens with a `SELECT`, which fixes the level
  (and takes the snapshot) before the script runs.
- **Trusted URL:** the `--db` URL comes from the operator, not scripts, so it's exempt from
  the net allowlist and SSRF guard (as the SQLite path is exempt from `lur.fs`).

### Cancellation-safe transactions

`db.tx`/`kv.update` pin a connection and run `BEGIN IMMEDIATE` on SQLite (`PinnedTransaction`,
`storage/sqlite/transaction.rs`) or `BEGIN ISOLATION LEVEL SERIALIZABLE` on Postgres
(`sqlx::Transaction` via `Pool::begin_with`). If the wall-clock timeout drops the future
mid-body, the connection is never reused mid-transaction (on Postgres it would sit
idle-in-transaction holding locks): the SQLite pool stops what it is running and closes it,
which rolls back, and dropping the Postgres `Transaction` queues a ROLLBACK. Explicit
commit/rollback consumes the transaction.

A statement cancelled inside a transaction the script still holds ends that transaction on
both backends: SQLite sees at the next call that the statement never reported back, and a
Postgres statement takes the transaction with it, handing it back only once it has ended.

**Rationale.**

- **SQLite does not use `sqlx::Transaction`**: `sqlx` runs its `BEGIN`/`COMMIT`/`ROLLBACK`
  inside its worker, where the authorizer cannot tell them from a script's, and the rollback
  it queues on drop runs where `lur` cannot mark it as its own. `lur` runs its own through
  `Session::run_control`, and discarding the connection needs no rollback statement.
- **Postgres relies on sqlx's rollback-on-drop**, via `Pool::begin_with` so the `BEGIN`
  statement stays ours. Rejected: Postgres server-side timeouts (Postgres-only, and would kill
  legitimately slow transforms). The cancel tests (single-connection pool) cover both
  backends.
- `db.tx` closures hold `Weak` refs so cancellation drops the transaction immediately instead
  of waiting for Luau GC.

### `lur.state`

[`capabilities/state.rs`](src/capabilities/state.rs): a process-wide host-side `StateStore`
shared by all pooled VMs (via `RuntimeConfig::state`), **primitives only**. Each write takes
a fresh version from one store-wide counter that only goes up, so a key deleted and recreated
never reuses a version a reader might hold (prevents ABA) and deleted keys leave no entry
behind (an absent key is version 0). `update` is an optimistic CAS loop whose user function
runs with no host lock held; conflicts retry.

Entries carry an optional expiry (`Instant`, lazily filtered plus a once-a-minute sweep on
write) and an `evictable` flag. Only evictable entries are in the recency index
(`order: tick → key`), so `--state-max-entries`/`--state-max-bytes` can never drop a counter
or a lock: a write that does not fit after dropping expired and then least-recently-used
evictable entries raises and changes nothing. An entry past `expires` but inside `stale_until`
is *stale*: it reads as absent (version 0) everywhere except `fetch`, which falls back to it
when its loader raises. `fetch` is the one async function here; like `update`, its function
runs with no lock held, but unlike `update` it is never retried (it has side effects).

`fetch` is single-flight per key across the pool. The hit path is unchanged (one `lookup`);
on a miss, `StateStore::join` re-checks for a value and, under the same lock, either creates
a `Flight` (`flights: key → { id, watch::Sender, wait edges }`) and returns a `LeadGuard`, or
subscribes to the existing flight's `watch` channel. Lifecycle:

1. The leader runs the loader with no lock held, inside a task-local `LEADING` link
   (store, key, flight id, parent link).
2. Outcome (value, raised error, or a non-primitive rejection): `LeadGuard::finish`, under
   one lock, stores the value (CAS on version 0; one that does not fit stays uncached),
   publishes `Arc<Shared>` and removes the flight. Waiters turn it into their result:
   value → `"hit"`; error → the stale fallback, else raise.
3. No outcome (the leader's own deadline fired in the loader, or its future was dropped):
   the `LeadGuard` drop removes the flight, which drops the sender and closes the channel.
   Each waiter sees the close and calls `join` again: the first one in becomes the new
   leader, the rest subscribe to it.

Invariants:

- **A flight is removed on every exit** of its leader — finish, error, deadline, drop,
  panic — by its `LeadGuard` (matching the flight id, so a stale guard cannot remove a
  successor's flight). This relies on cancellation dropping host futures promptly; see
  [Two-layer timeout](#two-layer-timeout).
- **No flight outlives its run.** A leader can also be left where nothing polls or drops it
  (a thread an error killed inside mlua's poll loop, an `AsyncThread` that is garbage). Each
  flight records its VM (`VmLeads`, a per-VM count), and `with_timeout` calls
  `state::end_run` after every run on every ending, removing whatever that VM still leads.
  A VM runs one request or cron job at a time, so anything left is orphaned. With no flights
  led (the usual case) this is one atomic load. `end_run` is the backstop: the next rule
  removes a leader in a coroutine of the script's own long before.
- **No Lua value crosses VMs.** Outcomes are `Prim` or `mlua::Error` (its text, as an
  error raised in another VM would be); each waiter builds its own Lua values.
- **No lock is held while waiting or while the loader runs**; waiters await the channel
  and stay under their own two-layer timeout.
- **No deadlock on re-entry.** A waiter inside a loader records a wait edge (its leading
  key → the key it waits on); before waiting, `join` follows the edges from the target and,
  if they lead back to one of the caller's own leading keys (same key, or a cycle across
  keys or VMs), returns `Inline`: the loader runs without single-flight, like the pre-
  single-flight `fetch`. `WaitGuard` removes the edges on every exit.
- **No run waits on a leader it parked itself.** `state::install` replaces
  `coroutine.resume`, `wrap` and `running` (before `sandbox(true)` freezes `coroutine`) with
  C functions (`state/resume.rs`) identical to Luau's (bar debugger breakpoints and the
  two refusals below) except that they count the Lua-level resumes running on the VM
  (`VmLeads::depth`). A flight records that depth when it starts.
  A call that waits cannot be left in a coroutine the script made: mlua polls a host
  future from the VM's one poller, and in a coroutine from `coroutine.create`/`wrap`
  nothing does, so the call yields mlua's pending marker (a light userdata) to the script
  and the rest of it never runs. The resume that gets the marker cancels the call: it
  resets the coroutine and collects garbage (so the future the call made, and a leader's
  `LeadGuard` with it, drops then), then fails with "a lur call that waits cannot run inside
  a coroutine…". One collection frees one level only: a call inside a `lur.async` task below
  the coroutine drops at a later collection, as everywhere else. A `wrap` function raises
  that message. A `fetch` that has to wait for another caller's loader (a sibling task, or
  another VM) fails the same way, so whether a call waits can depend on other traffic. The marker is recognised by its
  shape and then by the wrapper frame it yielded from (`coroutine_cap::awaits_host_call`:
  mlua's async wrapper has the chunk name `=__mlua_async_poll`), so a plain yielded value
  costs one comparison.
  The poller's own tasks are protected too: a `lur.async` task's thread, parked on a call,
  is refused by `coroutine.resume` and `coroutine.close`. Another task resuming it would
  steal the call's completion (the resume hangs to the time limit), and closing it would
  fail the run with "coroutine is non-resumable". The marker cannot find these: mlua pops
  it off the thread's stack once it has polled it, so the frame check is the test. The
  frame check made a loop that only resumes 12 to 17% slower, so `resume` makes it only
  after the script has called `coroutine.running()`, the one way it can hold a task's
  thread (`state::install` replaces that function too, as `corunning` plus a per-VM flag
  that is set once and never cleared). `close` always checks. Not covered: a task whose
  thread stopped on its own `coroutine.yield()` has the task's frame on top, not the poll
  loop's, so a sibling's resume of it is not refused up front and fails with another error.
  When the resume at depth `d` returns, every flight the VM started at depth `>= d` is in
  a coroutine nobody runs: it is removed, handing off, before the cancel. A leader is
  therefore waited on only while it can still run; a leader at depth 0 is the run's top
  level or a `lur.async` task, which the run is polling. The
  cost is one atomic load per resume while the VM leads nothing inside a coroutine. The
  one leader left is on a thread an error killed inside mlua's poll loop (a memory error or
  the deadline) or an `AsyncThread` dropped during GC (garbage, its guard dropped at the
  next GC, or `end_run`); a caller waiting on a leader of its own VM collects
  garbage every second (`wait_same_vm`, at most once a second per VM) until it hands off.

#### Why `lur.state` is shaped this way

- **No `lur.cache`: `state` gains TTL, an opt-in eviction cap and `fetch`.** A second
  in-memory store next to `state` and `kv` makes users pick between three; the honest axis is
  persistence (`kv` needs `--db`, `state` does not), so `state` is "`kv` in memory" with the
  same `ttl_ms` rules.
  - Eviction is the hazard (a counter or an `add`-as-lock silently dropped is a correctness
    bug), so only `evictable = true` entries and everything `fetch` stores are ever dropped; a
    write that cannot fit raises (`state is full`) and changes nothing. Caps default to
    unlimited, so existing scripts are unaffected.
  - `fetch` (Rails' name, not `get_or_set`: the rest of the API is short Redis-style verbs) is separate from
    `update` because its function has side effects and cannot be retried. `stale_ms` keeps an
    expired value only for the loader-failed fallback; every other operation sees it as absent.
  - The LRU is a separate small index, not a core shared with `HttpCache`: they differ
    (non-evictable entries, stale windows, versions) and sharing would have changed a hot path
    for no behavioural gain. Counters (`hits`/`misses`/`stale`/`evictions`) are kept for a
    future `/metrics`.
  - Rejected: a separate `lur.cache`, named cache instances (handle lifetime across the VM
    pool), a global LRU over every entry, negative caching of loader errors, `kv.fetch` for now
    (needs `--db`, which a cache should not).

- **`fetch` is single-flight per key, pool-wide, with no new API.** Without it, N concurrent
  misses ran the loader N times (a stampede on the slow upstream the cache protects). What
  waiters get depends on how the leader's run ends:

  | Leader ends with | Waiters get | Loader runs again? |
  | --- | --- | --- |
  | a value (incl. `nil`, or one too big to cache) | the value, status `"hit"` | no |
  | an error the loader raised (incl. its own `lur.http` timing out, OOM) | the stale value as `"stale"`, else the same error | no, and the failure is not remembered |
  | no outcome: its own deadline/timeout, or its future dropped (client gone, lost a `race`, shutdown, cron skip) | nothing yet: one waiter becomes the new leader | yes, once |

  - Waiters report `"hit"` ("your loader did not run"); a new `"shared"` status would break
    scripts that branch on the three existing ones.
  - `nil` is shared but not cached, so the next miss loads again. A non-primitive return is
    raised to every waiter (the loader's verdict, so no stale fallback).
  - Error identity is not kept across VMs: waiters get the same `mlua::Error` text, so a
    `lur.validate`/`lur.serve.abort` error table raised in a loader arrives as a plain error
    (a 500, not the abort's status). Known limitation.
  - OOM in the loader counts as the loader failing (shared as plain text, so waiters are not
    themselves classified as OOM).
  - The first loader to finish stores (normally the leader; an inline caller can beat it), so
    the leader's `ttl_ms`/`stale_ms` win. The stale fallback uses the window stored with the
    old value.
  - Re-entry runs inline instead of raising, because raising would have broken loaders that
    worked.
  - Replacing `coroutine.resume`/`wrap` exists because a call that waits, run in a coroutine
    the script made, never finished: `lur.db.tx` did not run its body and `fetch` with a loader
    that waits returned a userdata and left a leader parked. Waiting on that leader would wait
    on itself, forever without a timeout and, in serve, for every later caller of the key
    (`end_run` never comes). Cancelling the call with an error ends all of it, and a script
    sees what went wrong. The same functions refuse to touch a task's parked thread, which a
    sibling task could resume (a hang) or close (a failed run).
  - Accepted break: a script-level scheduler that resumed a coroutine and forwarded the
    pending marker with its own `coroutine.yield` (so the call completed later) no longer
    works; the resume fails at once. That relied on mlua behaviour it does not document.
  - The cancel collects garbage once (a full collection, on this error path only) so that what
    the call holds is free when the resume returns, not at the next cycle: a `lur.db.tx` that
    never ran its body would otherwise keep its SQLite write lock until then.
  - `coroutine.status` is not refused (it only reads; a parked task still reports
    `suspended`). Rejected: finishing the call by polling it from inside the resume, which
    would make a coroutine a second kind of task next to `lur.async`'s.
  - `state/resume.rs` now also depends on mlua: the wrapper's chunk name and the light
    userdata marker. The version test pins `mlua` with `luau0-src` and `mlua-sys`.
  - The replacements are Luau's `lcorolib.cpp` functions (`coresumey`/`auxresume`/`auxwrapy`)
    over the public C API in `state/resume.rs`, which needs `unsafe`; `tests/coroutine.rs`
    compares error messages, `luaL_where` prefixes, `debug.info` names and tracebacks with the
    builtins.
  - Rejected: a Lua wrapper around the builtins (resume micro-benchmarks +112–127%, VM cold
    start +21%, an extra frame in tracebacks and `debug.info`); an mlua Rust function (errors
    become `mlua::Error` userdata, changing error values and identity); per-task tracking, the
    first design (per-VM numbers on a thread-local stack around every poll: +3–6% on
    combinator micro-benchmarks, and with no timeout it still waited forever on a leader
    parked in a still-running sibling task or whose coroutine moved between sibling tasks).
  - Cost vs the builtins (interleaved medians of 6 rounds, two runs): `coroutine_resume_10k`
    +1.5 to +4.8%, `coroutine_wrap_generator_10k` +4.4 to +6.1%, `vm_cold_start` −0.6 to
    +2.7%, `async_*` −2.8 to +0.8%, `state_fetch_*` −0.2/+2.6% (noise: the hit path did not
    change).
  - Cost of refusing a wait inside a coroutine, over that replacement (interleaved medians of 6
    rounds, against main on mlua 0.12.3 / Luau 748): `coroutine_resume_10k` +2.7%,
    `coroutine_wrap_generator_10k` +1.2%, everything else within +4.0% (noise, 5 rounds). The
    first version looked at the parked frame on every resume of
    a suspended coroutine and cost +12 to +17%; now the frame is looked at only after the
    script has called `coroutine.running()`, and after a resume only when the coroutine
    yielded exactly one light userdata (one `lua_type` call).
  - Gap: a memory error inside mlua's poll loop kills a leader's thread with its guard still on
    the stack, dropped only at a GC a waiting-only VM may never start. A same-VM waiter
    therefore runs a full GC every second (`wait_same_vm`) until it hands off, even while a
    sibling waits on a slow live leader (accepted: same-VM waits are rare); another VM waits
    for that VM's GC, its `end_run`, or its own timeout. A unit test leaks a guard into
    garbage, since the memory error cannot be raised on demand.
  - Rejected: a per-key `Mutex` held across the loader (a lock across an `await`, and a waiter
    could not tell success from a dead leader); retrying on failure (the loader has side
    effects and N waiters would retry N times: the stampede again); remembering failures
    (negative caching, rejected for `fetch` before); a chain of `oneshot`s per waiter (`watch`
    gives late subscribers the outcome and a close signal for free); passing Lua values
    between VMs (unsound: a VM's values belong to its own state).

## Validation & structured errors

[`capabilities/validate.rs`](src/capabilities/validate.rs) is installed after `feed` (pure
group, no `Policy`, no registry). A schema is an opaque userdata holding an immutable
`Node` tree built bottom-up (never cyclic; depth capped at 64, so cyclic *input* is safe);
a Lua function is a `Node::Func`. `check` is an async recursive walk (validators may call
async `lur.*`) that builds a fresh result and records `Issue`s (cap 100) instead of
stopping at the first.

Raising a table: a Rust callback's `Err` reaches Lua as userdata, so
[`capabilities/raise.rs`](src/capabilities/raise.rs) splits it: a Rust function returns
`(ok, value | error_table)` and a tiny Lua wrapper (made from one compiled factory chunk)
does `error(tbl, 0)`. The factory is compiled once per process and loaded once per VM by
`capabilities::install`, which hands it to every capability that raises tables.
`pcall` therefore sees the real table, whose metatable
(`error_meta`) is read-only with `__metatable = false`, so scripts cannot rewrite it for a
pooled VM. Uncaught, the error's `__tostring` (its `message`) is what the CLI prints.
`lur.serve.abort` reuses `raising`/`error_meta` (below).

### Validation rationale

- **A toolkit of functions, not a route DSL:** small composable schemas called *inside*
  handler code (`parse`/`try`), Nitro/h3 style. It works the same in one-shot scripts, cron
  jobs and handlers and needs no server hooks; `req.valid_*` and `lur.serve.abort` build on
  it (below).
- **Coercion is deliberately narrow** (inputs are mostly query-string text):
  - `int`: a number with an integral value or a string strictly `-?%d+` (`1.5`, `1e3`,
    `0x10`, `+1` and whitespace are rejected, not "helpfully" parsed). `number`: finite
    decimal floats. `bool`: only `"true"`/`"false"`. `str` never coerces from a number.
  - `""` is *missing* for `int`/`number`/`bool` (so `?limit=` takes the default; a blank form
    field is not an input) but a valid `str`.
  - Luau numbers are f64: integers beyond 2^53 are rejected rather than silently rounded;
    keep larger ids as strings.
- **Objects:** unknown keys are dropped (mass-assignment safe, result is always a fresh
  table) unless `strict = true` makes them an error. All issues are collected
  (`issues = { { path, message } }`, paths `a.b[2].c`, root `""`, capped at 100) so a client
  fixes a form in one round trip; failure raises a table (`kind = "validation"`).
- **No `date`/`uuid`/`email`/`url` builtins:** each has many defensible definitions; a plain
  function validator (`function(v) ... return v end`, raising to reject) plus
  `lur.time`/`lur.url` covers them without freezing one in the API.
- **`pattern`** is a Lua pattern run by Luau's `string.find`, not a regex: no new dependency,
  the matcher scripts already know; limits (no alternation, not implicitly anchored) are
  documented.
- **`lur.null`** is absent for object fields and the root (normalized in `check_object` / the
  entry point, so `optional`/`default` see `nil` and a required field says "is required", not
  a type error), but deliberately *not* for list items (dropping a `null` would change the
  list); function validators see the raw value. This is what lets `req.valid_body` accept JSON
  clients that send `{"x": null}`.
- **Edge rules:** `optional` only waives "required" (an inner `default` still fills);
  `default` values are not checked against `min`/`max`/`pattern`; a function validator's
  returned table is not copied, so it may alias its input.
- **Rejected:** raising a Rust error (scripts would get opaque userdata), a global `pcall`, a
  regex crate. **Not done:** coercion defaults beyond the above, async schemas cached by name,
  localized messages. Errors across `lur.async` tasks:
  [below](#error-tables-across-lurasync-tasks).

### `lur.serve.abort` and `req.valid_*`

mlua flattens a table error to a string once it crosses `call_async`, so `call_handler`
cannot read `status` off the failing error. Instead `abort` records its response in an
`AbortSlot` (`Arc<Mutex<AbortState>>`, created with the `Registry`, shared by the VM's
`abort` closure and the pooled `Vm`):

- `abort` checks `status` (400–599) and `message`, JSON-encodes `{error, data?}` right away
  (so non-encodable `data` is an ordinary error at the call site), stores
  `PendingAbort { status, message, body }`, and returns the error table to the `error(tbl, 0)`
  wrapper. It refuses unless `in_request` is set.
- `call_handler(.., in_request)` resets the slot (`in_request`, `pending = None`) before every
  run and takes `pending` after it. A `pcall`-caught abort therefore cannot leak into a later
  request or cron run on the same VM, and a handler that swallows one and returns normally
  gets its normal response (`pending` is only consulted on `Err`).
- On `Err`, if `pending.message` equals the error text (`RuntimeError` message, optionally
  followed by a traceback; looked through `CallbackError`/`WithContext`), the result is
  `CallError::Aborted` and `dispatch_async` answers `status` with a
  `Content-Type: application/json` body (logged at `info`, `warn` for 5xx). Anything else —
  including a timeout, which is checked first — is the usual 500/503. The happy path pays two
  uncontended mutex locks per run and nothing else.
- Cron runs and one-shot scripts have `in_request = false` (one-shot installs a stub like
  `lur.serve.http`), so `abort` is an ordinary runtime error there.

`req.valid_query` / `req.valid_params` are produced lazily by the request metatable's
`__index` (like `req.body`), so a request that never validates pays nothing. Each builds an
async Rust function over `lur.validate.try` plus the same `raising` wrapper; on `(false, err)`
it calls the same `abort_table` with `fail_status` and `data = err.issues`. For an object
schema, `validate::list_field_names` tells it which fields to feed from `query_all`.
Errors from `try` itself (bad schema, timeout, OOM) propagate untouched.

`req.form` / `req.form_all` / `req.valid_body` are lazy `__index` products the same way.
They share the query path's pieces: `parse_query` (one decoder for query strings and
urlencoded bodies; the body is first `from_utf8_lossy`'d), `last_table` / `all_table` (the
`query` / `query_all` builders) and `feed_lists` (list fields from the all-values table,
built only when the schema has list fields). The media type is read from the lowered
`req.headers` table at call time. `valid_body` does all synchronous work (stream check,
content-type dispatch, JSON decode or form parse) before awaiting `try`, so the body mutex
is never held across an await. Decode errors map to `abort(400, "invalid JSON body")`
(memory errors propagate); an empty JSON body is handed to `try` as `nil` and, if that
fails, answered with the same 400 rather than the validation message.

#### Rationale: abort and form bodies

- **`abort` and `req.valid_*`** wire `lur.validate` into handlers as plain calls (h3
  `createError` style), not route metadata.
  - *Naming*: `abort`, not `error`, so a call site reads as "stop here" and a status can't be
    mistaken for success; only `400..=599` is accepted (`abort(200, …)` is an argument error),
    so it can't produce a success or redirect. `fail_status` (not `status`/`error_status`) is
    the validation-failure status: default 400, `404` for path params.
  - *Body*: `{"error": message, "data": data}` JSON, `data` omitted when `nil`: one fixed
    machine-readable shape; a handler that wants another returns a normal response.
  - *No rollback*: there is no transaction around a handler, and pretending otherwise would
    be worse than saying so.
  - *Bare `lur.validate.parse`* failing uncaught stays a **500** on purpose: it signals a bug
    (or an unchecked assumption) in the script, while client input goes through `req.valid_*`.
  - *Async*: an uncaught abort inside a `lur.async` task is honored, nested combinators
    included. Since error tables survive `lur.async`, `pcall` around a combinator also sees
    `.status`; the slot stays the source of truth for the uncaught response.
  - *Rejected*: an `xpcall` trampoline per handler/task (+24% async cost, see
    [Error tables across `lur.async` tasks](#error-tables-across-lurasync-tasks)); encoding
    the status in the error string (spoofable by any `error("...")`, visible in logs).
    Not done: custom error renderers.
  - *Message-match limit*: matching is by message (`error("xy")` does not match an abort
    `"x"`), so a script that catches an abort and re-raises a string with the identical
    message is treated as that abort (status the script chose earlier, body the earlier
    abort's), and a later plain `error()` with a swallowed abort's text in the same run
    returns that abort's `data`. Script-only.
- **Form bodies and `req.valid_body`:**
  - `req.form()`/`req.form_all()` raise on a non-urlencoded Content-Type instead of returning
    `{}`: the caller is deciding how to read the body, and silently yielding nothing for a
    JSON post hides the bug.
  - `valid_body` dispatches (JSON / urlencoded / 415) because that is where a 4xx rather than
    a 500 is right, reusing the query decoder and list feeding so `valid_query` and
    `valid_body` cannot drift (`+` is a space, bad `%` stays literal). Multipart is
    unsupported (415).
  - Malformed JSON is always 400 `invalid JSON body`, independent of `fail_status` (for schema
    issues, e.g. 422). An empty JSON body is invalid unless the schema accepts `nil` (decided
    by running `try` on `nil`, not by sniffing the schema): `v.optional(...)` bodies work,
    everything else gets a 400 instead of "expected object, got nil".
  - Content-Type is read from `req.headers` at call time; a script that rewrites that table
    changes only its own request's dispatch.

### Error tables across `lur.async` tasks

`lur.async` runs each task in its own thread via `call_async`. When the thread fails, mlua
renders the error value with `luaL_tolstring` plus a traceback and keeps only that text
(`Error::RuntimeError`), so the combinator never sees the table. The rendering does call the
table's `__tostring`, and for error tables that is `error_meta`'s Rust function: besides
returning `message`, it records `(table, message)` in the VM's `raise::Flattened` slot
(`lua` app data). Right after a task fails (synchronously, in `drive`'s `on_result`, before
any other Lua runs) the combinator calls `raise::recover`, which *takes* the slot and returns
the table if the error text is that `message`, alone or followed by a newline (where mlua
appends the traceback): any string starting with `message` + `"\n"` matches. Only the script
can produce such a string, and a match only hands it back a table it already held, so this
cannot forge an error.
`all`/`race`/`map` are `raising_hot` wrappers (the inner function returns one value, or a
private per-VM sentinel table carrying the error, which the wrapper empties before raising;
cheaper than `raising`'s `(ok, value)` pair), so a recovered table is re-raised with
`error(tbl, 0)` and `pcall` around the combinator gets the same table (`.status`, `.issues`);
`settled` puts it in `err`; `any` still aggregates failures as text. Other errors, including
plain script tables without `error_meta`, pass through as before. Nesting works because the
re-raise is flattened (and recorded) again by the outer task. Nothing runs while tasks
succeed; the cost is one Lua wrapper frame per `all`/`race`/`map` call and a slot reset at the
start and end of every run (`Runtime::guarded`, `call_handler`), so a table never outlives its
run, nor stays alive on an idle pooled VM.
The `AbortSlot` match above still decides the HTTP response for an uncaught abort.

**Rationale.**

- **Cost.** Nothing per task on success; one Lua wrapper frame per `all`/`race`/`map` call.
  Returning `(true, value)` instead of one value plus a private sentinel (`raising_hot`)
  measured ~700 extra instructions per `all` call (~+4% on `async_all_small`, vs ~+2.5%);
  `async_race_small` is ~+5% (about 0.8 µs per call, the wrapper frame being a larger share
  of a cheap call).
- **Rejected:** an `xpcall` trampoline around every task (+24–49% on `vm_cold_start`,
  `async_map` and `async.all`, budget 5%); recording the table at raise time (wrong after a
  task catches one error and later re-raises it while another task raised in between).
- **Accepted limits** (beyond those above): only `error_meta` tables are recovered, so a
  script's own `error({...})` in a task still arrives as text (a plain table has no hook); a
  string error raised in the same run that begins with the text of an error table rendered
  earlier and not yet consumed comes back as that table (script-only; same match as the abort
  slot).

## Async core

[`capabilities/async_ops.rs`](src/capabilities/async_ops.rs): `lur.async.sleep` and
combinators `all`/`race`/`any`/`settled` over arrays of zero-arg functions. `--max-concurrency`
is an `Arc<Semaphore>`; each task takes an owned permit before running and holds it until it
settles, except while it waits for a combinator call of its own (see "Nested combinators under
`--max-concurrency`"). Lua still runs one step at a time — tasks interleave only at I/O awaits;
`race`/`any` drop (cancel) the remaining futures on settlement. Error tables raised in a task
keep their identity (see "Error tables across `lur.async` tasks").

Every combinator goes through one `drive` helper: a `FuturesUnordered` holding at most a
*window* of futures (`--max-concurrency`, and for `map` also `opts.limit`), refilled as items
finish, with results placed by index. The first error (or `race`/`any` winner) returns at once
and drops the rest. Bounding the window keeps a long list from parking thousands of futures
on the semaphore, which was quadratic in list length. `map(list, fn, opts?)` runs
`fn(item, index)` per element.

**Rationale.**

- **Sliding window for every combinator** (`all`/`settled`/`race`/`any`/`map` share `drive`).
  - `try_join_all` is not an option: above 30 futures it silently becomes `FuturesOrdered`, so
    an early error waited behind earlier items and queued items kept starting.
  - Creating every future up front parked thousands on the semaphore and each wake-up
    rescheduled the lot (profiled: 80k items under `limit` took ~500 ms, 20x the unbounded
    run; windowed it is linear).
  - The window is `--max-concurrency`, narrowed by `map`'s `opts.limit`. `limit` is a per-call
    bound, so there is no per-call semaphore; only the global permit is acquired inside each
    task, since it is shared across calls.
- **`limit`** must be an integer >= 1 (`math.huge`, floats and strings raise naming
  `opts.limit`); values above the item count are harmless.
- **`drop_errors`** compacts the result in input order (failed items vanish, later indexes
  shift) and discards error messages; use `settled` when they matter. A `nil` return still
  leaves a hole, as in `all`.
- **The list must be a pure array** (non-sequence keys raise) so a typo'd dict is not silently
  ignored.

### Nested combinators under `--max-concurrency`

A task that calls a combinator waits for that call's tasks, and they need permits too. If every
task kept its permit to the end, `N` parents waiting for their children would hold all `N`
permits and the children could never start: the script hung until `--timeout`, or for ever
without one (`--max-concurrency 1` with an `all` inside an `all` task).

The rule: **a capped task holds a permit while it runs, and not while it waits for a combinator
call of its own.** So at most `N` tasks run at once at any depth, and no task that holds a
permit ever waits for one.

- A capped task (`run_capped`) keeps the permit it took in a `Held` slot and sets it as the task local `HELD` for
  the task's future. `drive` checks for `HELD` once, as a `Lender`, and polls its tasks through
  it: at the first poll that stays pending the `Lender` takes the permit out of the slot, which
  gives it back to the semaphore. When the loop ends (a result, an error, or the losers of
  `race`/`any`/a failure dropped), the `Lender` puts a permit in the slot again and only then
  returns to the task's Lua code.
- **The calling task takes the permit of the task that ended the call.** `run_capped` hands its
  permit out with the result, `drive` frees the permit of every task as it finishes, except
  the one that ends the call (the `race`/`any` winner, the first failure, or the last task of
  the list), and the `Lender` puts that one in the slot. Only if the call lent and no task
  handed one over does it queue for a new permit. Without the handoff the permit would go back
  to the semaphore and to the longest waiter, which can be a task that waits for the result of
  this very call (a `fetch` follower of the key the task is loading), and the call would not
  return.
- Outside a capped task (the script's own calls) `HELD` is unset and the `Lender` does nothing;
  on an uncapped VM `drive` does not even look (`Window::lends`), as the call is hot. A task
  local, as `LEADING` in `state.rs`, because it follows the task's future and is seen by the
  calls the task makes and by nothing else.
- **Cancelling stays simple.** The slot is empty while the task waits for its children and while
  it waits for a permit, so dropping the task frees at most the permit it holds, never one
  twice and never one it lent; a permit being acquired is dropped with the future. `race` and
  `any` drop their losers before the calling task takes a permit again.
- A call that settles at its first poll never lends: no permit round trip, no requeue. Cost: a
  capped task's future is boxed, one allocation per started capped task, and holds the `Held`
  slot; an uncapped task is as before (the boxing keeps its future, the hot one, from growing by
  the capped state: measured, that growth alone cost about 4% on a small `race`).
- A task that ends with no permit in its slot (see the coroutine limit below) hands none over,
  and the call queues for a new one behind the tasks already waiting.

**Rejected.**

- *Nested calls bypass the cap* (only the outermost combinator takes permits): total
  concurrency would then grow with depth, up to `N` per level, so `N` would no longer mean
  anything for a script that nests.
- *An error for a nested call under a cap*: breaks scripts that run uncapped, for a flag whose
  job is to limit load, not to restrict how a script is structured.
- *Lending at the start of every call*: a permit round trip for calls that never wait, such as
  `all` over cheap tasks.
- *Returning the permit with `add_permits` and taking one back with `forget`*, with no slot: a
  task cancelled while it has lent would leave the semaphore one permit too large for good,
  since no permit can be taken back when all are in use.
- *Reserving permits for children*: sizes the cap by depth, and deadlocks again once the reserve
  is used.

**Known limits.**

- Only a combinator call lends. A task that waits on anything else (a sleep, I/O, a `fetch`
  waiting for its leader, a transaction lock) keeps its permit. So tasks that wait for one
  another in some other way can still use up every permit, for example followers of a `fetch`
  key whose loader needs one for a combinator call of its own, or tasks that wait for a
  transaction lock held by a task that needs a permit.
- A combinator call that has to wait where Lua cannot yield is cancelled with an error, after it
  has lent the permit. That is a call made inside a coroutine made by `coroutine.create` or
  `coroutine.wrap` (see [`lur.state`](#lurstate)), or inside a function that Luau calls
  from native code, such as a `table.sort` comparator. A task that catches that error runs on
  without a permit until a later combinator call that waits returns, or until its end, so the
  cap can be exceeded by that task meanwhile. The call's tasks keep their permits until a
  garbage collection frees them, and for some calls none comes (one made more than a level down
  in a coroutine, or in a `table.sort` comparator), so the cap can also shrink: at
  `--max-concurrency 1` the rest of the run then waits until `--timeout`. These need a script
  that waits inside a coroutine or a comparator, which the error above already rejects.

## Diagnostics & docs rendering

- **Diagnostics**: chunk name is the CLI path as typed (not canonicalized or
  basenamed). Exit codes deliberately not split per error kind.
- **`lur docs`**: hand-rolled ANSI renderer over `pulldown-cmark` (no default features);
  `termimad` rejected for its dependency weight. 16-color SGR only. Terminal size comes from
  a positive `COLUMNS`, else `TIOCGWINSZ` via `rustix::termios` (unix, no `unsafe`); pipes get
  full-width tables. Cell width uses `unicode-width` rather than a hand range table, which got
  emoji (✅) and ZWJ sequences (👨‍👩‍👧) wrong. Known limitation: nested quotes / lists inside a
  quote remain unwrapped.

## Configuration resolution

`main` peeks `argv[1]`: `serve` → server mode, `docs` → print the guide, else one-shot.
`load_config` finds the TOML config (`--config`, else `$XDG_CONFIG_HOME/lur/config` →
`~/.config/lur/config`; skipped with `--no-config`). `build_policy` picks the profile by
precedence `-A`/`--loose` > `--strict` > config `default_profile` > strict; under strict,
allowlists are the union of config and flag grants.

`HOME` and `XDG_CONFIG_HOME` are used only when absolute (`base_dir`), both for finding the
config and for expanding `~` in it: a relative base would let whoever can write the working
directory choose the policy. A `~` with no usable `HOME` is a startup error rather than a
literal path.

`Config::parse` refuses a known `[allow]` key of the wrong type, because dropping it would
hide the mistake, and a relative fs path, which would grant a different place in each
working directory. It also refuses an unknown key (top level or `[allow]`): a typo would
drop its grant, and the config is a policy file, so a restriction added by a newer `lur`
must not be silently ignored by an older one. The error names the keys, never the values. Flag paths are relative to the working directory, as the user typing
them expects.

## Tests & CI

Integration tests: one file per surface in `tests/`; unit tests inline. `tests/pg.rs` needs
Postgres (`LUR_TEST_PG_URL`, default matches `docker compose up -d`): skipped locally if
unreachable, a hard failure when `CI` is set. Benchmarks: `benches/runtime.rs`.

CI ([`.github/workflows/ci.yml`](.github/workflows/ci.yml)): fmt, clippy (`-D warnings`),
nextest (with a Postgres service), `cargo deny check`, plus informational coverage
(`cargo-llvm-cov` → Codecov) and benchmark report. All actions are pinned to commit SHAs.
