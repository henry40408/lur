//! `coroutine.resume`/`wrap`/`running` are replaced (to track resume depth
//! for `lur.state.fetch` single-flight and to refuse what cannot run); scripts must not be
//! able to tell, bar those refusals.
//! Each snippet runs on lur and on a plain sandboxed Luau VM, both as an
//! async chunk named `@script` (lur's top level is a coroutine too), and must
//! produce the same `out`.
//!
//! The last tests are about what the builtins cannot do: a coroutine that waits for
//! a lur call, which nothing resumes when the call is done.

use lur::runtime::Runtime;

/// `out` from `snippet` on a plain sandboxed Luau VM.
#[allow(clippy::disallowed_methods)] // Calls mlua itself, with no memory cap.
fn builtin(snippet: &str) -> String {
    let lua = mlua::Lua::new();
    lua.sandbox(true).expect("sandbox");
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    rt.block_on(
        lua.load(format!("{snippet}\nreturn out"))
            .set_name("@script")
            .eval_async::<String>(),
    )
    .unwrap_or_else(|e| panic!("builtin failed: {e}"))
}

/// Assert lur computes the same `out` (same line numbers: the check is
/// appended after the snippet).
fn same(snippet: &str) {
    let want = builtin(snippet);
    assert!(!want.contains("]==]"), "{want}");
    Runtime::new()
        .expect("runtime builds")
        .run(&format!(
            "{snippet}\nassert(out == [==[{want}]==], '\\nlur:     ' .. tostring(out) .. '\\nbuiltin: {}')",
            want.replace('\\', "\\\\").replace('\'', "\\'").replace('\n', "\\n")
        ))
        .unwrap_or_else(|e| panic!("{snippet}\n{e}"));
}

/// `pcall(f)` rendered as text.
const SHOW: &str = "local function show(...) local t = table.pack(...) \
     for i = 1, t.n do t[i] = tostring(t[i]) end return table.concat(t, '|') end";

#[test]
fn argument_errors_match() {
    for call in [
        "coroutine.resume()",
        "coroutine.resume(1)",
        "coroutine.resume(nil, 1)",
        "coroutine.wrap()",
        "coroutine.wrap('f')",
    ] {
        same(&format!(
            "{SHOW}\nlocal out = show(pcall(function() return {call} end))"
        ));
    }
}

#[test]
fn closing_a_coroutine_matches() {
    same(&format!(
        "{SHOW}\n\
         local log = {{}}\n\
         local function note(f) table.insert(log, show(pcall(f))) end\n\
         note(function() return coroutine.close() end)\n\
         note(function() return coroutine.close(1) end)\n\
         note(function() return coroutine.close(coroutine.running()) end)\n\
         local parent = coroutine.running()\n\
         coroutine.resume(coroutine.create(function() note(function() return coroutine.close(parent) end) end))\n\
         local fresh = coroutine.create(print)\n\
         local done = coroutine.create(function() end) coroutine.resume(done)\n\
         local parked = coroutine.create(coroutine.yield) coroutine.resume(parked, 'x')\n\
         local failed = coroutine.create(function() error('boom') end) coroutine.resume(failed)\n\
         local silent = coroutine.create(function() error() end) coroutine.resume(silent)\n\
         for _, co in {{ fresh, done, parked, failed, silent }} do\n\
           note(function() return coroutine.close(co) end)\n\
           table.insert(log, coroutine.status(co))\n\
           note(function() return coroutine.close(co) end)\n\
         end\n\
         local out = table.concat(log, '\\n')"
    ));
}

#[test]
fn debug_info_on_another_coroutine_matches() {
    same(&format!(
        "{SHOW}\n\
         local log = {{}}\n\
         local function note(f) table.insert(log, show(pcall(f))) end\n\
         local body = function(a, ...) coroutine.yield() end\n\
         local co = coroutine.create(body) coroutine.resume(co)\n\
         note(function() return debug.info(co, 1, 'sln') end)\n\
         note(function() return debug.info(co, 1, 'a') end)\n\
         note(function() return debug.info(co, 1, 'f') == body end)\n\
         note(function() return debug.info(co, 9, 's') end)\n\
         note(function() return debug.info(co, -1, 's') end)\n\
         note(function() return debug.info(co, 'f') end)\n\
         note(function() return debug.info(co, print, 's') end)\n\
         note(function() return debug.info(co, 1) end)\n\
         note(function() return debug.info(co, 1, 'ss') end)\n\
         note(function() return debug.info(co, 1, 'fz') end)\n\
         note(function() return debug.info(coroutine.running(), 1, 's') end)\n\
         note(function() return debug.info(1, 's') end)\n\
         note(function() return debug.info(print, 'n') end)\n\
         note(function() return debug.info() end)\n\
         local out = table.concat(log, '\\n')"
    ));
}

#[test]
fn running_matches() {
    same(&format!(
        "{SHOW}\n\
         local inside = coroutine.wrap(function()\n\
           local co = coroutine.running()\n\
           return type(co), coroutine.status(co), select('#', coroutine.running())\n\
         end)\n\
         local out = show(type(coroutine.running()), select('#', coroutine.running()), inside())"
    ));
}

#[test]
fn resume_results_and_states_match() {
    same(&format!(
        "{SHOW}\n\
         local log = {{}}\n\
         local parent\n\
         local co = coroutine.create(function(a, b)\n\
           table.insert(log, show(coroutine.running() ~= nil, coroutine.isyieldable(), coroutine.status(parent)))\n\
           table.insert(log, show(coroutine.resume(parent)))\n\
           table.insert(log, show(coroutine.resume(coroutine.running())))\n\
           local c, d = coroutine.yield(a + b, 'two')\n\
           return c .. d\n\
         end)\n\
         parent = coroutine.running()\n\
         table.insert(log, show(coroutine.isyieldable(), coroutine.status(co)))\n\
         table.insert(log, show(coroutine.resume(co, 1, 2)))\n\
         table.insert(log, show(coroutine.status(co)))\n\
         table.insert(log, show(coroutine.resume(co, 'x', 'y')))\n\
         table.insert(log, show(coroutine.status(co), coroutine.resume(co)))\n\
         table.insert(log, show(coroutine.resume(coroutine.create(function() end))))\n\
         local out = table.concat(log, '\\n')"
    ));
}

#[test]
fn errors_through_resume_and_wrap_match() {
    same(&format!(
        "{SHOW}\n\
         local log = {{}}\n\
         local t = {{}}\n\
         for _, e in ipairs({{ \"'boom'\", \"'boom', 0\", '42', 't', 'nil' }}) do\n\
           local f = function() error(e == 't' and t or e) end\n\
           local ok, err = coroutine.resume(coroutine.create(function() error(e == 't' and t or (e == 'nil' and nil or e)) end))\n\
           table.insert(log, show(ok, err == t, type(err), type(err) ~= 'table' and err or ''))\n\
           local g = coroutine.wrap(function() error(e == 't' and t or (e == 'nil' and nil or e)) end)\n\
           local ok2, err2 = pcall(function() return g() end)\n\
           table.insert(log, show(ok2, err2 == t, type(err2), type(err2) ~= 'table' and err2 or ''))\n\
         end\n\
         local g = coroutine.wrap(function() return 1 end) g()\n\
         table.insert(log, show(pcall(function() return g() end)))\n\
         table.insert(log, show(pcall(g)))\n\
         local out = table.concat(log, '\\n')"
    ));
}

#[test]
fn wrap_generators_and_yield_across_pcall_match() {
    same(&format!(
        "{SHOW}\n\
         local log = {{}}\n\
         for v in coroutine.wrap(function() for i = 1, 3 do coroutine.yield(i, i * i) end end) do\n\
           table.insert(log, v)\n\
         end\n\
         local g = coroutine.wrap(function(...)\n\
           local ok, v = pcall(function(...) return coroutine.yield(...) end, ...)\n\
           return show(ok, v, coroutine.isyieldable())\n\
         end)\n\
         table.insert(log, show(g('a', 'b')))\n\
         table.insert(log, show(g('c')))\n\
         local out = table.concat(log, '\\n')"
    ));
}

#[test]
fn tracebacks_and_debug_info_match() {
    same(&format!(
        "{SHOW}\n\
         local log = {{}}\n\
         local co = coroutine.create(function()\n\
           table.insert(log, debug.traceback('in co'))\n\
           table.insert(log, show(debug.info(1, 'sln')))\n\
           coroutine.yield()\n\
         end)\n\
         local function outer() coroutine.resume(co) end\n\
         outer()\n\
         local g = coroutine.wrap(function() table.insert(log, debug.traceback('in wrap')) end)\n\
         g()\n\
         table.insert(log, debug.traceback(co, 'of co'))\n\
         table.insert(log, show(debug.info(coroutine.resume, 'sn')))\n\
         table.insert(log, show(debug.info(coroutine.wrap, 'sn')))\n\
         table.insert(log, show(debug.info(coroutine.wrap(print), 'sn')))\n\
         local ok, e = pcall(function() local x = nil; coroutine.wrap(function() return x.y end)() end)\n\
         table.insert(log, e)\n\
         local out = table.concat(log, '\\n')"
    ));
}

/// Run `script` on lur, which asserts what it needs.
fn run(script: &str) {
    Runtime::new()
        .expect("runtime builds")
        .run(script)
        .unwrap_or_else(|e| panic!("{script}\n{e}"));
}

/// Lua for the checks on a coroutine that waits for a lur call.
const REFUSED: &str = "\
    local WAITS = 'cannot run inside a coroutine'\n\
    local function waits() lur.async.sleep(10) return 'done' end\n\
    local function refused(why) return type(why) == 'string' and string.find(why, WAITS, 1, true) ~= nil end\n";

#[test]
fn a_lur_call_that_waits_inside_a_coroutine_is_refused() {
    run(&format!(
        "{REFUSED}\
         local co = coroutine.create(waits)\n\
         local ok, why = coroutine.resume(co)\n\
         assert(not ok and refused(why), tostring(why))\n\
         assert(coroutine.status(co) == 'dead', 'the coroutine is cancelled, not parked')\n\
         assert(select(2, coroutine.resume(co)) == 'cannot resume dead coroutine')\n\
         local ok2, why2 = pcall(coroutine.wrap(waits))\n\
         assert(not ok2 and refused(why2), tostring(why2))\n\
         local ok3, why3 = pcall(function() coroutine.wrap(waits)() end)\n\
         assert(not ok3 and refused(why3) and string.find(why3, ':%d+: '), tostring(why3))"
    ));
}

#[test]
fn a_wait_below_a_call_or_a_nested_coroutine_is_refused_too() {
    run(&format!(
        "{REFUSED}\
         local caught\n\
         local ok, why0 = coroutine.resume(coroutine.create(function() caught = {{ pcall(waits) }} end))\n\
         assert(not ok and refused(why0) and caught == nil, 'a pcall below cannot catch it: the coroutine is cancelled')\n\
         local inner = coroutine.wrap(function() coroutine.wrap(waits)() end)\n\
         local ok2, why = pcall(inner)\n\
         assert(not ok2 and refused(why), tostring(why))\n\
         local outer = coroutine.create(function() return coroutine.resume(coroutine.create(waits)) end)\n\
         local ok3, ok4, why4 = coroutine.resume(outer)\n\
         assert(ok3 and not ok4 and refused(why4), tostring(why4))"
    ));
}

#[test]
fn the_script_keeps_working_after_a_refused_call() {
    run(&format!(
        "{REFUSED}\
         for _ = 1, 3 do\n\
           assert(not coroutine.resume(coroutine.create(waits)))\n\
           lur.async.sleep(1)\n\
           local r = lur.async.all({{ function() lur.async.sleep(1) return 'task' end }})\n\
           assert(r[1] == 'task')\n\
         end\n\
         local gen = coroutine.wrap(function() for i = 1, 3 do coroutine.yield(i) end end)\n\
         assert(gen() == 1 and gen() == 2 and gen() == 3, 'a plain generator still works')"
    ));
}

#[test]
fn a_fetch_loader_that_waits_inside_a_coroutine_is_refused_and_frees_its_key() {
    run(&format!(
        "{REFUSED}\
         local opts = {{ ttl_ms = 60000 }}\n\
         local ok, why = pcall(coroutine.wrap(function()\n\
           return lur.state.fetch('k', opts, waits)\n\
         end))\n\
         assert(not ok and refused(why), tostring(why))\n\
         local v, status = lur.state.fetch('k', opts, function() return 'later' end)\n\
         assert(v == 'later' and status == 'miss', 'the key runs its loader again: ' .. tostring(v))\n\
         local ok2, v2 = coroutine.resume(coroutine.create(function()\n\
           return lur.state.fetch('k2', opts, function() return 7 end)\n\
         end))\n\
         assert(ok2 and v2 == 7, 'a loader that does not wait still works in a coroutine')"
    ));
}

#[test]
fn a_fetch_that_waits_for_another_loader_inside_a_coroutine_is_refused() {
    run(&format!(
        "{REFUSED}\
         local opts = {{ ttl_ms = 60000 }}\n\
         local results = lur.async.all({{\n\
           function()\n\
             return (lur.state.fetch('shared', opts, function() lur.async.sleep(100) return 'loaded' end))\n\
           end,\n\
           function()\n\
             lur.async.sleep(20)\n\
             local ok, why = pcall(coroutine.wrap(function()\n\
               return lur.state.fetch('shared', opts, function() return 'mine' end)\n\
             end))\n\
             assert(not ok and refused(why), tostring(why))\n\
             return 'checked'\n\
           end,\n\
         }})\n\
         assert(results[1] == 'loaded' and results[2] == 'checked', 'the loader was not disturbed')\n\
         local v, status = lur.state.fetch('shared', opts, function() return 'again' end)\n\
         assert(v == 'loaded' and status == 'hit', 'the loader stored its value: ' .. tostring(v))"
    ));
}

#[test]
fn a_coroutine_of_a_task_cannot_be_resumed_or_closed_by_a_sibling() {
    run("local co\n\
         local results = lur.async.all({\n\
           function()\n\
             co = coroutine.running()\n\
             lur.async.sleep(100)\n\
             return 'woke'\n\
           end,\n\
           function()\n\
             lur.async.sleep(10)\n\
             assert(coroutine.status(co) == 'suspended')\n\
             local ok, why = coroutine.resume(co)\n\
             assert(not ok and why == 'cannot resume a coroutine that is waiting for a lur call', tostring(why))\n\
             local closed, why2 = pcall(coroutine.close, co)\n\
             assert(not closed and string.find(why2, 'cannot close a coroutine that is waiting for a lur call', 1, true), tostring(why2))\n\
             return 'checked'\n\
           end,\n\
         })\n\
         assert(results[1] == 'woke' and results[2] == 'checked', 'the parked task was not disturbed')");
}

#[test]
fn the_coroutine_library_stays_read_only() {
    same(
        "local log = {}\n\
         for _, k in ipairs({ 'resume', 'wrap', 'running', 'create' }) do\n\
           local ok, e = pcall(function() coroutine[k] = print end)\n\
           table.insert(log, tostring(ok) .. ' ' .. tostring(e))\n\
         end\n\
         table.insert(log, tostring(table.isfrozen(coroutine)))\n\
         table.insert(log, tostring(pcall(rawset, coroutine, 'resume', print)))\n\
         local out = table.concat(log, '\\n')",
    );
}
