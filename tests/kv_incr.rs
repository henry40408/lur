//! `lur.kv.incr`/`decr` at the ends of the 64-bit integer range: a call that would
//! overflow raises and leaves the counter, still an integer, as it was.

use std::path::PathBuf;

use lur::runtime::{Runtime, RuntimeConfig};

const I64_MAX: &str = "9223372036854775807";
const I64_MIN: &str = "-9223372036854775808";

fn runtime(path: PathBuf) -> Runtime {
    Runtime::with_config(RuntimeConfig {
        db_path: Some(path),
        ..Default::default()
    })
    .expect("runtime builds")
}

/// Lua helpers shared by the scripts: `seed` stores an exact SQL integer (a Lua number
/// cannot carry the extremes), `storage_type` reads back how SQLite holds the value, and
/// `refused` runs a call that must raise and returns its message.
const PRELUDE: &str = r#"
local function seed(key, sql_value)
  lur.db.exec("INSERT INTO lur_kv (key, value) VALUES (?, " .. sql_value .. ")", key)
end
local function storage_type(key)
  return lur.db.query("SELECT typeof(value) AS t FROM lur_kv WHERE key = ?", key)[1].t
end
local function refused(fn)
  local ok, err = pcall(fn)
  assert(not ok, "the call should have raised")
  return tostring(err)
end
local function assert_overflow(err, voice, key)
  assert(err:find(voice, 1, true), "voiced as " .. voice .. ": " .. err)
  assert(err:find('"' .. key .. '"', 1, true), "names the key: " .. err)
  assert(err:find("would overflow", 1, true), "says it would overflow: " .. err)
end
"#;

fn run(script: &str) {
    let dir = tempfile::tempdir().unwrap();
    runtime(dir.path().join("incr.db"))
        .run(&format!("{PRELUDE}\n{script}"))
        .unwrap_or_else(|e| panic!("script failed: {e}"));
}

#[test]
fn incr_past_the_largest_integer_is_refused() {
    run(&format!(
        r#"
        seed("o", "{I64_MAX}")
        local err = refused(function() return lur.kv.incr("o", 1) end)
        assert_overflow(err, "lur.kv.incr", "o")
        assert(lur.kv.get("o") == "{I64_MAX}", "value unchanged, got " .. tostring(lur.kv.get("o")))
        assert(storage_type("o") == "integer", "still an integer, got " .. storage_type("o"))
        assert(lur.kv.incr("other") == 1, "later calls are unaffected")
        "#
    ));
}

#[test]
fn decr_past_the_smallest_integer_is_refused() {
    run(&format!(
        r#"
        seed("o", "{I64_MIN}")
        local err = refused(function() return lur.kv.decr("o", 1) end)
        assert_overflow(err, "lur.kv.decr", "o")
        local err2 = refused(function() return lur.kv.incr("o", -1) end)
        assert_overflow(err2, "lur.kv.incr", "o")
        assert(lur.kv.get("o") == "{I64_MIN}", "value unchanged, got " .. tostring(lur.kv.get("o")))
        assert(storage_type("o") == "integer", "still an integer, got " .. storage_type("o"))
        "#
    ));
}

#[test]
fn a_large_step_from_a_small_value_is_refused() {
    // 2^63 - 1024 is the largest step below 2^63 that a Lua number holds exactly.
    run(r#"
        local big = 2^63 - 1024
        lur.kv.incr("p", 2000)
        assert_overflow(refused(function() return lur.kv.incr("p", big) end), "lur.kv.incr", "p")
        assert(lur.kv.get("p") == "2000", "positive counter unchanged")

        lur.kv.decr("q", 2000)
        assert_overflow(refused(function() return lur.kv.decr("q", big) end), "lur.kv.decr", "q")
        assert(lur.kv.get("q") == "-2000", "negative counter unchanged")

        -- Two steps of 2^62 reach 2^63; the second must not wrap or turn into a float.
        assert(lur.kv.incr("r", 2^62) == 2^62)
        assert_overflow(refused(function() return lur.kv.incr("r", 2^62) end), "lur.kv.incr", "r")
        assert(lur.kv.get("r") == "4611686018427387904", "got " .. tostring(lur.kv.get("r")))
        assert(storage_type("r") == "integer")
        "#);
}

#[test]
fn a_step_of_the_smallest_integer_fits_only_when_the_sum_does() {
    run(&format!(
        r#"
        assert(lur.kv.incr("zero", -(2^63)) == -(2^63), "0 + MIN is MIN")
        assert(lur.kv.get("zero") == "{I64_MIN}")

        lur.kv.incr("one")
        lur.kv.incr("one", -(2^63))
        assert(lur.kv.get("one") == "-9223372036854775807", "1 + MIN is MIN + 1")

        lur.kv.decr("minus_one")
        assert_overflow(refused(function() return lur.kv.incr("minus_one", -(2^63)) end), "lur.kv.incr", "minus_one")
        assert(lur.kv.get("minus_one") == "-1", "-1 + MIN is refused and leaves -1")
        "#
    ));
}

#[test]
fn a_decrement_by_the_smallest_integer_is_refused_in_the_same_words() {
    // Its step, 2^63, is outside the 64-bit range before it is added to anything.
    run(r#"
        lur.kv.incr("c", 5)
        local err = refused(function() return lur.kv.decr("c", -(2^63)) end)
        assert_overflow(err, "lur.kv.decr", "c")
        assert(lur.kv.get("c") == "5", "value unchanged, got " .. tostring(lur.kv.get("c")))
        "#);
}

#[test]
fn the_ends_of_the_range_are_reachable_and_the_counter_moves_back_from_them() {
    run(&format!(
        r#"
        seed("hi", "9223372036854775806")
        lur.kv.incr("hi", 1)
        assert(lur.kv.get("hi") == "{I64_MAX}", "reaches the largest integer exactly")
        lur.kv.incr("hi", 0)
        assert(lur.kv.get("hi") == "{I64_MAX}", "a zero step at the end is fine")
        lur.kv.incr("hi", -1)
        assert(lur.kv.get("hi") == "9223372036854775806", "steps back from the end")

        seed("lo", "-9223372036854775807")
        lur.kv.decr("lo", 1)
        assert(lur.kv.get("lo") == "{I64_MIN}", "reaches the smallest integer exactly")
        lur.kv.decr("lo", 0)
        assert(lur.kv.get("lo") == "{I64_MIN}", "a zero step at the end is fine")
        lur.kv.incr("lo", 1)
        assert(lur.kv.get("lo") == "-9223372036854775807", "steps back from the end")
        assert(storage_type("hi") == "integer" and storage_type("lo") == "integer")
        "#
    ));
}

#[test]
fn a_refused_call_does_not_touch_the_expiry() {
    run(&format!(
        r#"
        lur.kv.incr("w", 1, {{ ttl_ms = 60000 }})
        lur.db.exec("UPDATE lur_kv SET value = {I64_MAX} WHERE key = 'w'")
        local before = lur.kv.ttl("w")
        lur.async.sleep(50)
        local err = refused(function()
          return lur.kv.incr("w", 1, {{ ttl_ms = 600000, renew_ttl = true }})
        end)
        assert_overflow(err, "lur.kv.incr", "w")
        local after = lur.kv.ttl("w")
        assert(after <= before - 40 and after <= 60000, "expiry neither renewed nor changed: " .. before .. " -> " .. after)
        "#
    ));
}

#[test]
fn an_expired_counter_at_the_end_of_the_range_restarts() {
    run(&format!(
        r#"
        lur.db.exec("INSERT INTO lur_kv (key, value, expires_at) VALUES ('e', {I64_MAX}, 1)")
        assert(lur.kv.incr("e", 5) == 5, "an expired row restarts from the step")
        assert(storage_type("e") == "integer")
        "#
    ));
}

#[test]
fn a_value_that_is_not_an_integer_is_still_reported_as_such() {
    // A REAL left by an older version is not an integer, so it is not an overflow either.
    run(r#"
        lur.db.exec("INSERT INTO lur_kv (key, value) VALUES ('f', 9.5e18)")
        local err = refused(function() return lur.kv.incr("f", 1) end)
        assert(err:find("not an integer", 1, true), err)
        assert(not err:find("overflow", 1, true), err)
        assert(storage_type("f") == "real", "left as it was")

        lur.kv.set("text", "hello")
        local err2 = refused(function() return lur.kv.incr("text", 1) end)
        assert(err2:find("not an integer", 1, true), err2)
        assert(lur.kv.get("text") == "hello")
        "#);
}

#[test]
fn concurrent_increments_stop_exactly_at_the_end_of_the_range() {
    // Separate pools over one database file: each refusal is decided inside the
    // statement, so the counter never passes the end however the calls interleave.
    const THREADS: usize = 4;
    const ATTEMPTS_PER_THREAD: usize = 100;
    const ROOM: usize = 150;

    let dir = tempfile::tempdir().unwrap();
    let config = RuntimeConfig {
        db_path: Some(dir.path().join("race.db")),
        ..Default::default()
    };
    // Seed first so the workers contend on writes, not on the cold open.
    runtime(config.db_path.clone().unwrap())
        .run(&format!(
            "{PRELUDE}\nseed('c', '{}')",
            i64::MAX - ROOM as i64
        ))
        .expect("seed counter");

    let handles: Vec<_> = (0..THREADS)
        .map(|_| {
            let cfg = config.clone();
            std::thread::spawn(move || {
                let rt = Runtime::with_config(cfg).expect("runtime builds");
                rt.run(&format!(
                    "for _ = 1, {ATTEMPTS_PER_THREAD} do\n\
                       if pcall(function() lur.kv.incr('c') end) then lur.kv.incr('won') end\n\
                     end"
                ))
                .expect("incr loop runs");
            })
        })
        .collect();
    for h in handles {
        h.join().expect("worker thread joined");
    }

    let rt = Runtime::with_config(config).expect("runtime builds");
    rt.run(&format!(
        "{PRELUDE}\n\
         assert(lur.kv.get('won') == '{ROOM}', 'successes: ' .. tostring(lur.kv.get('won')))\n\
         assert(lur.kv.get('c') == '{I64_MAX}', 'counter: ' .. tostring(lur.kv.get('c')))\n\
         assert(storage_type('c') == 'integer')"
    ))
    .expect("the counter stops at the end of the range");
}
