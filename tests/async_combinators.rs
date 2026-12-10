use std::time::{Duration, Instant};

use lur::runtime::{RunError, Runtime, RuntimeConfig};

#[test]
fn all_returns_results_in_order() {
    let rt = Runtime::new().expect("runtime builds");
    rt.run(
        "local r = lur.async.all({\n\
         \tfunction() return 'a' end,\n\
         \tfunction() return 'b' end,\n\
         \tfunction() return 'c' end,\n\
         })\n\
         assert(#r == 3, 'three results')\n\
         assert(r[1] == 'a' and r[2] == 'b' and r[3] == 'c', 'in argument order')",
    )
    .expect("all works");
}

#[test]
fn all_re_raises_on_first_error() {
    let rt = Runtime::new().expect("runtime builds");
    assert!(
        rt.run("lur.async.all({ function() return 1 end, function() error('boom') end })")
            .is_err(),
        "all must re-raise a task error"
    );
}

#[test]
fn settled_never_raises_and_reports_each() {
    let rt = Runtime::new().expect("runtime builds");
    rt.run(
        "local r = lur.async.settled({\n\
         \tfunction() return 'ok' end,\n\
         \tfunction() error('boom') end,\n\
         })\n\
         assert(r[1].ok == true and r[1].value == 'ok', 'first settled ok')\n\
         assert(r[2].ok == false, 'second settled as failed')\n\
         assert(string.find(r[2].err, 'boom') ~= nil, 'err carries the message')",
    )
    .expect("settled works");
}

#[test]
fn race_returns_first_to_settle() {
    let rt = Runtime::new().expect("runtime builds");
    rt.run(
        "local r = lur.async.race({\n\
         \tfunction() lur.async.sleep(200) return 'slow' end,\n\
         \tfunction() return 'fast' end,\n\
         })\n\
         assert(r == 'fast', 'fast wins, got ' .. tostring(r))",
    )
    .expect("race works");
}

#[test]
fn any_returns_first_success_skipping_failures() {
    let rt = Runtime::new().expect("runtime builds");
    rt.run(
        "local r = lur.async.any({\n\
         \tfunction() error('first fails') end,\n\
         \tfunction() return 'second' end,\n\
         })\n\
         assert(r == 'second', 'first success wins, got ' .. tostring(r))",
    )
    .expect("any works");
}

#[test]
fn any_raises_aggregate_when_all_fail() {
    let rt = Runtime::new().expect("runtime builds");
    assert!(
        rt.run("lur.async.any({ function() error('a') end, function() error('b') end })")
            .is_err(),
        "any must raise when every task fails"
    );
}

#[test]
fn all_runs_tasks_concurrently() {
    let rt = Runtime::new().expect("runtime builds");
    let start = Instant::now();
    rt.run(
        "lur.async.all({\n\
         \tfunction() lur.async.sleep(150) end,\n\
         \tfunction() lur.async.sleep(150) end,\n\
         \tfunction() lur.async.sleep(150) end,\n\
         })",
    )
    .expect("all of sleeps works");
    let elapsed = start.elapsed();
    assert!(
        elapsed < Duration::from_millis(400),
        "three 150ms tasks should run concurrently (~150ms), took {elapsed:?}"
    );
}

fn run_ok(src: &str) {
    Runtime::new()
        .expect("runtime builds")
        .run(src)
        .expect("script succeeds");
}

fn run_err(src: &str) -> String {
    Runtime::new()
        .expect("runtime builds")
        .run(src)
        .expect_err("script must fail")
        .to_string()
}

#[test]
fn map_returns_results_in_input_order_with_index() {
    // Earlier items sleep longer, so completion order is the reverse.
    run_ok(
        "local r = lur.async.map({ 'a', 'b', 'c' }, function(item, i)\n\
         \tlur.async.sleep((4 - i) * 20)\n\
         \treturn item .. i\n\
         end)\n\
         assert(#r == 3 and r[1] == 'a1' and r[2] == 'b2' and r[3] == 'c3', 'ordered')",
    );
}

#[test]
fn map_runs_concurrently_when_unbounded() {
    let start = Instant::now();
    run_ok("lur.async.map({ 1, 2, 3, 4 }, function() lur.async.sleep(150) end)");
    let elapsed = start.elapsed();
    assert!(
        elapsed < Duration::from_millis(500),
        "four 150ms items should overlap, took {elapsed:?}"
    );
}

#[test]
fn map_limit_bounds_in_flight_tasks() {
    run_ok(
        "local cur, peak = 0, 0\n\
         local r = lur.async.map({ 1, 2, 3, 4, 5, 6, 7 }, function(x)\n\
         \tcur = cur + 1\n\
         \tif cur > peak then peak = cur end\n\
         \tlur.async.sleep(20)\n\
         \tcur = cur - 1\n\
         \treturn x * 2\n\
         end, { limit = 2 })\n\
         assert(peak == 2, 'peak should be exactly 2, got ' .. peak)\n\
         assert(#r == 7 and r[1] == 2 and r[7] == 14, 'results ordered')",
    );
}

#[test]
fn map_limit_composes_with_global_cap_without_deadlock() {
    let rt = Runtime::with_config(lur::runtime::RuntimeConfig {
        max_concurrency: Some(2),
        ..Default::default()
    })
    .expect("runtime builds");
    rt.run_with_timeout(
        "local cur, peak = 0, 0\n\
         local r = lur.async.map({ 1, 2, 3, 4, 5, 6 }, function(x)\n\
         \tcur = cur + 1\n\
         \tif cur > peak then peak = cur end\n\
         \tlur.async.sleep(10)\n\
         \tcur = cur - 1\n\
         \treturn x\n\
         end, { limit = 4 })\n\
         assert(#r == 6, 'all items ran')\n\
         assert(peak == 2, 'global cap of 2 wins, got ' .. peak)",
        Duration::from_secs(5),
    )
    .expect("map under global cap");
}

#[test]
fn map_fails_fast_and_cancels_remaining() {
    run_ok(
        "local started = 0\n\
         local ok, err = pcall(lur.async.map, { 1, 2, 3 }, function(x)\n\
         \tstarted = started + 1\n\
         \tif x == 1 then error('boom') end\n\
         \tlur.async.sleep(100)\n\
         \tstarted = started + 100\n\
         end)\n\
         assert(not ok and string.find(tostring(err), 'boom'), 'error propagates')\n\
         lur.async.sleep(200)\n\
         assert(started < 100, 'remaining tasks were cancelled, started=' .. started)",
    );
}

#[test]
fn map_fail_fast_with_limit_does_not_start_queued_items() {
    run_ok(
        "local ran = {}\n\
         local ok = pcall(lur.async.map, { 1, 2, 3, 4 }, function(x)\n\
         \tran[#ran + 1] = x\n\
         \tlur.async.sleep(10)\n\
         \tif x == 1 then error('boom') end\n\
         end, { limit = 1 })\n\
         assert(not ok, 'raised')\n\
         lur.async.sleep(100)\n\
         assert(#ran == 1, 'queued items never ran, ran=' .. #ran)",
    );
}

#[test]
fn map_drop_errors_omits_failures_and_keeps_order() {
    run_ok(
        "local r = lur.async.map({ 1, 2, 3, 4, 5 }, function(x)\n\
         \tlur.async.sleep((6 - x) * 5)\n\
         \tif x % 2 == 0 then error('even') end\n\
         \treturn x * 10\n\
         end, { drop_errors = true })\n\
         assert(#r == 3 and r[1] == 10 and r[2] == 30 and r[3] == 50, 'dense and ordered')",
    );
}

#[test]
fn map_drop_errors_false_is_fail_fast() {
    let msg = run_err(
        "lur.async.map({ 1, 2 }, function(x) if x == 2 then error('bad') end end,\n\
         { drop_errors = false })",
    );
    assert!(msg.contains("bad"), "{msg}");
}

#[test]
fn map_empty_list_returns_empty_table() {
    run_ok(
        "local r = lur.async.map({}, function() error('never') end, { limit = 3 })\n\
         assert(type(r) == 'table' and #r == 0 and next(r) == nil)",
    );
}

#[test]
fn map_accepts_huge_valid_limit_and_rejects_math_huge() {
    run_ok(
        "local r = lur.async.map({ 1, 2, 3 }, function(x) return x end,\n\
         { limit = 2^62 })\n\
         assert(#r == 3 and r[3] == 3, 'huge limit works')\n\
         local r2 = lur.async.map({ 1, 2 }, function(x) return x end,\n\
         { limit = math.maxinteger })\n\
         assert(#r2 == 2)",
    );
    let msg = run_err("lur.async.map({ 1 }, function() end, { limit = math.huge })");
    assert!(msg.contains("opts.limit"), "{msg}");
}

#[test]
fn map_fail_fast_is_immediate_beyond_thirty_items() {
    let start = Instant::now();
    run_ok(
        "local started = 0\n\
         local ok, err = pcall(lur.async.map, (function()\n\
         \tlocal t = {} for i = 1, 40 do t[i] = i end return t end)(),\n\
         \tfunction(x)\n\
         \t\tstarted = started + 1\n\
         \t\tif x == 1 then lur.async.sleep(1000) return x end\n\
         \t\tif x == 2 then error('boom') end\n\
         \t\tlur.async.sleep(5)\n\
         \t\treturn x\n\
         \tend, { limit = 3 })\n\
         assert(not ok and string.find(tostring(err), 'boom'), 'error propagates')\n\
         assert(started < 10, 'queued items were not started, started=' .. started)",
    );
    let elapsed = start.elapsed();
    assert!(
        elapsed < Duration::from_millis(700),
        "error must not wait for the sleeping item, took {elapsed:?}"
    );
}

#[test]
fn all_fail_fast_is_immediate_beyond_thirty_tasks() {
    let start = Instant::now();
    run_ok(
        "local tasks = {}\n\
         tasks[1] = function() lur.async.sleep(1000) return 1 end\n\
         tasks[2] = function() error('boom') end\n\
         for i = 3, 40 do tasks[i] = function() lur.async.sleep(1000) return i end end\n\
         local ok, err = pcall(lur.async.all, tasks)\n\
         assert(not ok and string.find(tostring(err), 'boom'), 'error propagates')",
    );
    let elapsed = start.elapsed();
    assert!(
        elapsed < Duration::from_millis(700),
        "error must not wait for earlier sleeping tasks, took {elapsed:?}"
    );
}

#[test]
fn all_under_global_cap_keeps_order_and_does_not_start_queued_after_error() {
    let rt = Runtime::with_config(lur::runtime::RuntimeConfig {
        max_concurrency: Some(2),
        ..Default::default()
    })
    .expect("runtime builds");
    rt.run_with_timeout(
        "local started, peak, cur = 0, 0, 0\n\
         local tasks = {}\n\
         for i = 1, 40 do tasks[i] = function()\n\
         \tstarted = started + 1\n\
         \tcur = cur + 1\n\
         \tif cur > peak then peak = cur end\n\
         \tlur.async.sleep(2)\n\
         \tcur = cur - 1\n\
         \treturn i\n\
         end end\n\
         local r = lur.async.all(tasks)\n\
         assert(#r == 40 and r[1] == 1 and r[40] == 40, 'ordered results')\n\
         assert(peak == 2, 'global cap holds, got ' .. peak)\n\
         started = 0\n\
         tasks[1] = function() started = started + 1 lur.async.sleep(1000) return 1 end\n\
         tasks[2] = function() started = started + 1 error('boom') end\n\
         local t0 = lur.time.monotonic_ms()\n\
         local ok = pcall(lur.async.all, tasks)\n\
         assert(not ok, 'error propagates')\n\
         assert(lur.time.monotonic_ms() - t0 < 500, 'error must not wait behind task 1')\n\
         assert(started <= 3, 'queued tasks not started, started=' .. started)",
        Duration::from_secs(5),
    )
    .expect("all under global cap");
}

#[test]
fn map_rejects_bad_arguments() {
    let cases = [
        ("lur.async.map(1, function() end)", "argument #1"),
        ("lur.async.map({ a = 1 }, function() end)", "argument #1"),
        ("lur.async.map({ 1 }, 'x')", "argument #2"),
        ("lur.async.map({ 1 }, function() end, 5)", "argument #3"),
        (
            "lur.async.map({ 1 }, function() end, { limit = 0 })",
            "opts.limit",
        ),
        (
            "lur.async.map({ 1 }, function() end, { limit = 1.5 })",
            "argument #3",
        ),
        (
            "lur.async.map({ 1 }, function() end, { limit = 'x' })",
            "argument #3",
        ),
        (
            "lur.async.map({ 1 }, function() end, { drop_errors = 1 })",
            "opts.drop_errors",
        ),
    ];
    for (src, want) in cases {
        let msg = run_err(src);
        assert!(
            msg.contains("lur.async.map") && msg.contains(want),
            "{src}: unexpected message {msg}"
        );
    }
}

// Error tables (`lur.validate`, `lur.serve.abort`) raised in a task reach the
// combinator's caller as the same table.

/// `bad()` raises a validation error table; `kind(e)` is its kind or the type.
const TABLE_ERR_PRELUDE: &str = "local v = lur.validate\n\
     local function bad(s) return v.parse(v.int(), s or 'x') end\n\
     local function kind(e) return type(e) == 'table' and e.kind or type(e) end\n";

fn run_table_err(src: &str) {
    run_ok(&format!("{TABLE_ERR_PRELUDE}{src}"));
}

#[test]
fn validation_error_table_survives_all_race_map() {
    run_table_err(
        "local ok, e = pcall(lur.async.all, { function() return 1 end, function() return bad() end })\n\
         assert(not ok and kind(e) == 'validation', kind(e))\n\
         assert(e.issues[1].path == '' and tostring(e) == 'validation failed: must be an integer (got \"x\")', tostring(e))\n\
         ok, e = pcall(lur.async.race, { function() return bad() end, function() lur.async.sleep(50) return 1 end })\n\
         assert(not ok and kind(e) == 'validation', 'race: ' .. kind(e))\n\
         ok, e = pcall(lur.async.map, { '1', 'y' }, function(s) return bad(s) end)\n\
         assert(not ok and kind(e) == 'validation', 'map: ' .. kind(e))\n\
         assert(e.issues[1].message == 'must be an integer (got \"y\")', e.issues[1].message)\n\
         -- after a yield inside the task too\n\
         ok, e = pcall(lur.async.all, { function() lur.async.sleep(5) return bad() end })\n\
         assert(not ok and kind(e) == 'validation', 'after sleep: ' .. kind(e))",
    );
}

#[test]
fn settled_puts_the_error_table_in_err() {
    run_table_err(
        "local r = lur.async.settled({\n\
         \tfunction() return bad() end,\n\
         \tfunction() error('boom') end,\n\
         \tfunction() return 3 end,\n\
         })\n\
         assert(r[1].ok == false and kind(r[1].err) == 'validation', kind(r[1].err))\n\
         assert(r[2].ok == false and type(r[2].err) == 'string' and r[2].err:find('boom'))\n\
         assert(r[3].ok and r[3].value == 3)",
    );
}

#[test]
fn any_still_aggregates_failures_as_text() {
    run_table_err(
        "assert(lur.async.any({ function() return bad() end, function() return 2 end }) == 2)\n\
         local ok, e = pcall(lur.async.any, { function() return bad() end, function() return bad('z') end })\n\
         assert(not ok and type(e) ~= 'table')\n\
         local s = tostring(e)\n\
         assert(s:find('all 2 tasks failed', 1, true) and s:find('(got \"z\")', 1, true), s)",
    );
}

#[test]
fn error_table_survives_nested_combinators() {
    run_table_err(
        "local ok, e = pcall(lur.async.map, { 1, 2 }, function(i)\n\
         \treturn lur.async.race({ function()\n\
         \t\treturn lur.async.all({ function() lur.async.sleep(i) if i == 2 then bad('n') end return i end })\n\
         \tend })\n\
         end)\n\
         assert(not ok and kind(e) == 'validation', kind(e))\n\
         assert(e.issues[1].message == 'must be an integer (got \"n\")')\n\
         local r = lur.async.settled({ function() return lur.async.all({ function() return bad() end }) end })\n\
         assert(kind(r[1].err) == 'validation')",
    );
}

#[test]
fn wrapped_combinators_return_one_value_and_reuse_the_sentinel() {
    // all/race/map return exactly one value (the wrapper's sentinel never
    // escapes), and back-to-back raises each hand back their own table.
    run_table_err(
        "local t = {}\n\
         assert(select('#', lur.async.all({ function() return 1 end })) == 1)\n\
         assert(select('#', lur.async.race({ function() return nil end })) == 1)\n\
         assert(lur.async.race({ function() return nil end }) == nil)\n\
         assert(lur.async.race({ function() return t end }) == t)\n\
         assert(select('#', lur.async.map({ 1 }, function(i) return i end)) == 1)\n\
         for i, s in { 'a', 'b', 'c' } do\n\
         \tlocal ok, e = pcall(lur.async.all, { function() return bad(s) end })\n\
         \tassert(not ok and e.issues[1].message == 'must be an integer (got \"' .. s .. '\")', i)\n\
         \tassert(lur.async.race({ function() return t end }) == t)\n\
         end",
    );
}

#[test]
fn caught_then_reraised_table_survives() {
    run_table_err(
        "local ok, e = pcall(lur.async.all, { function()\n\
         \tlocal ok, err = pcall(bad)\n\
         \tlur.async.sleep(5)\n\
         \terror(err)\n\
         end, function() local _ = pcall(bad, 'other') return 1 end })\n\
         assert(not ok and kind(e) == 'validation', kind(e))\n\
         assert(e.issues[1].message == 'must be an integer (got \"x\")', e.issues[1].message)",
    );
}

#[test]
fn non_table_errors_are_unchanged() {
    run_table_err(
        "local ok, e = pcall(lur.async.all, { function() error('plain') end })\n\
         assert(not ok and typeof(e) == 'error' and tostring(e):find('plain'), typeof(e))\n\
         -- a plain table without lur's error metatable still arrives flattened\n\
         ok, e = pcall(lur.async.all, { function() error({ code = 1 }) end })\n\
         assert(not ok and typeof(e) == 'error', typeof(e))\n\
         -- a task that rendered an error table, then raised a string\n\
         ok, e = pcall(lur.async.all, { function()\n\
         \tlocal _, err = pcall(bad)\n\
         \terror('other: ' .. tostring(err))\n\
         end })\n\
         assert(not ok and typeof(e) == 'error' and tostring(e):find('other: validation failed', 1, true))\n\
         -- a recorded table is handed back at most once: a dropped map error\n\
         -- does not turn a later string error with the same text into a table\n\
         local r = lur.async.map({ 'x' }, function(s) return bad(s) end, { drop_errors = true })\n\
         assert(#r == 0)\n\
         ok, e = pcall(lur.async.all, { function() error('validation failed: must be an integer (got \"x\")', 0) end })\n\
         assert(not ok and typeof(e) == 'error', typeof(e))",
    );
}

#[test]
fn rendered_error_table_does_not_cross_runs() {
    // Run 1 renders an error table (tostring) and leaves it unconsumed; run 2
    // on the same VM raises a string with the same text through a task. The
    // per-run reset keeps run 1's table from coming back.
    let rt = Runtime::new().expect("runtime builds");
    rt.run(&format!(
        "{TABLE_ERR_PRELUDE}local _, e = pcall(bad, 'p')\n\
         assert(tostring(e) == 'validation failed: must be an integer (got \"p\")')"
    ))
    .expect("run 1");
    rt.run(
        "local ok, e = pcall(lur.async.all, { function()\n\
         \terror('validation failed: must be an integer (got \"p\")', 0)\n\
         end })\n\
         assert(not ok and typeof(e) == 'error', 'leaked across runs: ' .. typeof(e))",
    )
    .expect("run 2");
}

#[test]
fn uncaught_error_table_from_a_task_reports_its_message() {
    let msg = run_err(&format!(
        "{TABLE_ERR_PRELUDE}lur.async.all({{ function() return bad() end }})"
    ));
    assert!(
        msg.contains("validation failed: must be an integer (got \"x\")"),
        "{msg}"
    );
}

/// Runs `src` with `--max-concurrency` set to `cap`. A hang ends at the time
/// limit, which fails the test.
fn run_capped(cap: usize, src: &str) -> Result<(), RunError> {
    Runtime::with_config(RuntimeConfig {
        max_concurrency: Some(cap),
        ..Default::default()
    })
    .expect("runtime builds")
    .run_with_timeout(src, Duration::from_secs(5))
}

/// Lua that counts the tasks running at once: `busy(ms)` is one running for `ms`.
const BUSY_PRELUDE: &str = "\
    local active, peak = 0, 0\n\
    local function busy(ms)\n\
    \tactive = active + 1\n\
    \tif active > peak then peak = active end\n\
    \tlur.async.sleep(ms)\n\
    \tactive = active - 1\n\
    end\n";

/// `count` tasks that each run `busy(ms)`, as a Lua table constructor.
fn busy_tasks(count: usize, ms: u64) -> String {
    format!(
        "{{{}}}",
        format!("function() busy({ms}) end,").repeat(count)
    )
}

#[test]
fn nested_all_completes_under_a_cap_of_one() {
    run_capped(
        1,
        "local r = lur.async.all({ function()\n\
         \treturn lur.async.all({ function() return 1 end, function() return 2 end })\n\
         end })\n\
         assert(#r == 1 and #r[1] == 2 and r[1][1] == 1 and r[1][2] == 2, 'inner results')",
    )
    .expect("nested all");
}

#[test]
fn nested_all_completes_at_every_depth_under_a_small_cap() {
    let src = "local function level(n)\n\
               \treturn function()\n\
               \t\tif n == 0 then return 'leaf' end\n\
               \t\treturn lur.async.all({ level(n - 1) })[1]\n\
               \tend\n\
               end\n\
               assert(lur.async.all({ level(5) })[1] == 'leaf')";
    for cap in [1, 2] {
        run_capped(cap, src).unwrap_or_else(|e| panic!("cap {cap}: {e}"));
    }
}

#[test]
fn nested_map_with_limit_completes_under_a_small_cap() {
    let src = "local r = lur.async.map({ 1, 2, 3, 4 }, function(n)\n\
               \tlocal inner = lur.async.map({ 10, 20, 30 }, function(m)\n\
               \t\tlur.async.sleep(1)\n\
               \t\treturn n * m\n\
               \tend, { limit = 2 })\n\
               \treturn inner[1] + inner[2] + inner[3]\n\
               end, { limit = 2 })\n\
               assert(r[1] == 60 and r[2] == 120 and r[3] == 180 and r[4] == 240, 'results')";
    for cap in [1, 2] {
        run_capped(cap, src).unwrap_or_else(|e| panic!("cap {cap}: {e}"));
    }
}

#[test]
fn nested_race_any_and_settled_complete_under_a_cap_of_one() {
    run_capped(
        1,
        "local r = lur.async.all({\n\
         \tfunction() return lur.async.race({ function() return 'r' end }) end,\n\
         \tfunction()\n\
         \t\treturn lur.async.any({ function() error('x') end, function() return 'a' end })\n\
         \tend,\n\
         \tfunction()\n\
         \t\treturn lur.async.settled({ function() return 's' end, function() error('boom') end })\n\
         \tend,\n\
         })\n\
         assert(r[1] == 'r' and r[2] == 'a', 'race and any')\n\
         assert(r[3][1].ok and r[3][1].value == 's' and not r[3][2].ok, 'settled')",
    )
    .expect("nested race, any and settled");
}

#[test]
fn nested_combinators_with_no_tasks_return_at_once_under_a_cap_of_one() {
    run_capped(
        1,
        "local r = lur.async.all({ function()\n\
         \treturn #lur.async.all({}) + #lur.async.settled({}) + #lur.async.map({}, print)\n\
         end })\n\
         assert(r[1] == 0)",
    )
    .expect("empty nested lists");
}

#[test]
fn a_nested_failure_reaches_the_parent_task_and_leaves_the_cap_usable() {
    run_capped(
        1,
        "local r = lur.async.all({ function()\n\
         \tlocal ok, err = pcall(lur.async.all, { function() error('boom') end })\n\
         \tassert(not ok and string.find(tostring(err), 'boom'), 'the parent sees the error')\n\
         \treturn lur.async.all({ function() return 'after' end })[1]\n\
         end })\n\
         assert(r[1] == 'after')",
    )
    .expect("failure is caught by the parent");
}

#[test]
fn an_uncaught_nested_failure_fails_the_outer_call() {
    let err = run_capped(
        1,
        "lur.async.all({ function() lur.async.all({ function() error('boom') end }) end })",
    )
    .expect_err("the failure propagates");
    assert!(matches!(err, RunError::Script(_)), "{err}");
    assert!(err.to_string().contains("boom"), "{err}");
}

#[test]
fn nested_tasks_never_run_more_at_once_than_the_cap() {
    // The first parent's tasks end long before the others', whose tasks then hold the
    // permits that are free: it must not run on without the one it takes back, or
    // three tasks would run at once.
    let src = format!(
        "{BUSY_PRELUDE}\
         local function parent(leaves)\n\
         \treturn function()\n\
         \t\tbusy(1)\n\
         \t\tlur.async.all(leaves)\n\
         \t\tbusy(30)\n\
         \tend\n\
         end\n\
         lur.async.all({{ parent({quick}), parent({slow}), parent({slow}) }})\n\
         assert(peak == 2, 'peak should be exactly 2, got ' .. peak)",
        quick = busy_tasks(3, 1),
        slow = busy_tasks(3, 40),
    );
    run_capped(2, &src).expect("nested work under a cap of two");
}

#[test]
fn a_task_whose_call_ends_keeps_its_place_ahead_of_tasks_that_wait_for_the_result() {
    // Two tasks wait for the fetch the first one leads, and its loader fans out. If
    // the task that ends the fan-out gave its permit to the queue instead of to
    // the loader, the waiting tasks would take both permits and never let the
    // leader go on to finish the fetch.
    let src = "local function loader()\n\
               \treturn lur.async.all({ function() lur.async.sleep(20) return 1 end })[1]\n\
               end\n\
               local function get()\n\
               \treturn lur.state.fetch('k', { ttl_ms = 60000 }, loader)\n\
               end\n\
               local r = lur.async.all({ get, function() return lur.async.all({ get, get }) end })\n\
               assert(r[1] == 1 and r[2][1] == 1 and r[2][2] == 1, 'every task sees the value')";
    run_capped(2, src).expect("fetch whose loader fans out");
}

#[test]
fn a_call_that_ends_early_still_lets_its_task_take_one_permit_not_two() {
    // The call ends at the first failure, while another task of it still runs.
    // The caller takes the permit of the task that failed, not a second one, so
    // afterwards no more than two tasks run at once.
    let src = format!(
        "{BUSY_PRELUDE}\
         local function parent()\n\
         \tpcall(lur.async.all, {{\n\
         \t\tfunction() lur.async.sleep(5) error('boom') end,\n\
         \t\tfunction() lur.async.sleep(100000) end,\n\
         \t}})\n\
         \tbusy(30)\n\
         end\n\
         lur.async.all({{ parent, parent, parent }})\n\
         assert(peak == 2, 'peak should be exactly 2, got ' .. peak)",
    );
    run_capped(2, &src).expect("early end");
}

#[test]
fn a_cancelled_task_waiting_on_its_tasks_gives_every_permit_back() {
    // The slow task waits on a child that never ends; the fast task wins the race.
    // Afterwards exactly two permits must remain: more would let three run at once.
    let src = format!(
        "{BUSY_PRELUDE}\
         local r = lur.async.race({{\n\
         \tfunction()\n\
         \t\tlur.async.all({{ function() lur.async.sleep(100000) end }})\n\
         \t\treturn 'slow'\n\
         \tend,\n\
         \tfunction() lur.async.sleep(20) return 'fast' end,\n\
         }})\n\
         assert(r == 'fast', 'fast wins')\n\
         lur.async.all({many})\n\
         assert(peak == 2, 'two permits remain, got ' .. peak)",
        many = busy_tasks(6, 5),
    );
    run_capped(2, &src).expect("race with a nested loser");
}

#[test]
fn a_task_cancelled_while_it_queues_for_a_permit_gives_every_permit_back() {
    // The only way a call ends without a permit to hand over: its last task lent
    // its own in a coroutine call that was refused (see ARCHITECTURE.md, "Known
    // limits"), and ended without one. So `t` queues for a new permit, behind `w`'s
    // two tasks, which hold both until one fails and cancels `t` there.
    let src = format!(
        "{BUSY_PRELUDE}\
         local resumed = false\n\
         local ok = pcall(lur.async.all, {{\n\
         \tfunction()\n\
         \t\tlur.async.all({{ function()\n\
         \t\t\tlur.async.sleep(5)\n\
         \t\t\tpcall(coroutine.wrap(function()\n\
         \t\t\t\tlur.async.all({{ function() lur.async.sleep(1) end }})\n\
         \t\t\tend))\n\
         \t\tend }})\n\
         \t\tresumed = true\n\
         \tend,\n\
         \tfunction()\n\
         \t\tlur.async.all({{\n\
         \t\t\tfunction() lur.async.sleep(100000) end,\n\
         \t\t\tfunction() lur.async.sleep(50) error('boom') end,\n\
         \t\t}})\n\
         \tend,\n\
         }})\n\
         assert(not ok, 'the failure propagates')\n\
         assert(not resumed, 'the task waits for a permit and never runs on')\n\
         lur.async.all({many})\n\
         assert(peak == 2, 'both permits remain, got ' .. peak)",
        many = busy_tasks(8, 3),
    );
    run_capped(2, &src).expect("cancelled while queueing for a permit");
}
