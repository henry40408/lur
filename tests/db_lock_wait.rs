//! A `lur.db` or `lur.kv` call that is cancelled while it waits for the write lock, or while
//! `SQLite` runs its statement, gives its connection back at once instead of keeping it for the
//! rest of the lock wait. A call that is not cancelled still waits for the lock.

use std::path::PathBuf;
use std::time::Duration;

use assert_cmd::Command;
use lur::runtime::{Runtime, RuntimeConfig};
use lur::serve::Server;
use predicates::prelude::*;

/// More than the pool holds, so the pool runs out unless cancelled calls give theirs back.
const WAITERS: usize = 10;

/// The longest a call may wait for a connection that a cancelled call gave back. Half of the
/// 5 s busy timeout a kept connection would cost, and loose enough for an instrumented build
/// on a busy CI runner.
const PROMPT_MS: u32 = 2500;

const HELPERS: &str = r"
local db = lur.db
local function drop_after(ms, f)
  lur.async.race({ f, function() lur.async.sleep(ms) end })
end
-- Milliseconds that `f` takes.
local function timed(f)
  local started = lur.time.monotonic_ms()
  f()
  return lur.time.monotonic_ms() - started
end
local function read_one() db.query('SELECT 1') end
local function stored() return db.query('SELECT count(*) AS n FROM t')[1].n end
";

fn runtime(db: &str) -> Runtime {
    Runtime::with_config(RuntimeConfig {
        db_path: Some(PathBuf::from(db)),
        ..Default::default()
    })
    .expect("runtime builds")
}

/// Run `script` against `db`. A hang is the failure under test, so the run has a limit.
fn run(db: &str, script: &str) {
    runtime(db)
        .run_with_timeout(&format!("{HELPERS}\n{script}"), Duration::from_secs(30))
        .unwrap_or_else(|e| panic!("{db}: script failed: {e}"));
}

/// Run `script` on a database file of its own.
fn run_on_file(script: &str) {
    let dir = tempfile::tempdir().unwrap();
    run(dir.path().join("test.db").to_str().unwrap(), script);
}

/// A script that cancels `WAITERS` calls of `waiter` while a transaction of its own holds the
/// write lock, then reads. The read needs a connection, so it waits for a cancelled call to
/// give one back.
fn cancelled_waiters_script(waiter: &str) -> String {
    format!(
        r"
db.exec('CREATE TABLE t (x INTEGER)')
db.tx(function(tx)
  tx.exec('INSERT INTO t VALUES (1)')
  for _ = 1, {WAITERS} do
    drop_after(20, function() {waiter} end)
  end
  local waited = timed(read_one)
  assert(waited < {PROMPT_MS}, 'the read waited ' .. waited .. ' ms for a connection')
end)
assert(stored() == 1, 'a cancelled write must store nothing')
"
    )
}

#[test]
fn cancelled_writes_do_not_keep_their_connections_while_they_wait_for_the_lock() {
    run_on_file(&cancelled_waiters_script(
        "db.exec('INSERT INTO t VALUES (2)')",
    ));
}

#[test]
fn cancelled_transactions_do_not_keep_their_connections_while_they_wait_for_the_lock() {
    run_on_file(&cancelled_waiters_script(
        "db.tx(function(tx) tx.exec('INSERT INTO t VALUES (2)') end)",
    ));
}

#[test]
fn cancelled_kv_writes_do_not_keep_their_connections_while_they_wait_for_the_lock() {
    run_on_file(&cancelled_waiters_script("lur.kv.set('k', 'v')"));
}

/// Make the pool open its connections before a transaction starts, by reading on all of them
/// at once. On an in-memory database a writer holds off every other connection, new ones too.
const OPEN_CONNECTIONS: &str = r"
local opening = {}
for i = 1, 10 do
  opening[i] = function()
    lur.db.query('WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM c WHERE x < 100000) '
      .. 'SELECT count(*) FROM c')
  end
end
lur.async.all(opening)
";

#[test]
fn cancelled_writes_on_an_in_memory_database_give_their_connections_back() {
    // The read in the transaction touches no table, so it needs a connection and not the lock.
    let cancelled = cancelled_waiters_script("db.exec('INSERT INTO t VALUES (2)')");
    run(
        ":memory:",
        &format!(
            r"
{OPEN_CONNECTIONS}
{cancelled}
db.exec('INSERT INTO t VALUES (3)')
assert(stored() == 2, 'stored ' .. stored())
"
        ),
    );
}

#[test]
fn a_call_that_is_not_cancelled_waits_for_the_lock() {
    run_on_file(
        r"
db.exec('CREATE TABLE t (x INTEGER)')
local waited
lur.async.all({
  function()
    db.tx(function(tx)
      tx.exec('INSERT INTO t VALUES (1)')
      lur.async.sleep(300)
    end)
  end,
  function()
    lur.async.sleep(50)
    waited = timed(function() db.exec('INSERT INTO t VALUES (2)') end)
  end,
})
assert(waited >= 150, 'the write did not wait for the lock: ' .. waited .. ' ms')
assert(stored() == 2, 'stored ' .. stored())
",
    );
}

/// Slow rows: each one makes `SQLite` call a function that takes about 15 ms and holds 10 MB
/// while it does. Ten statements at once keep 100 MB at most, and it goes with them.
const SLOW_ROWS: &str = r"
local slow = 'WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM c) '
  .. 'SELECT sum(length(randomblob(10000000))) FROM c'
";

#[test]
fn cancelled_slow_statements_give_their_connections_back_promptly() {
    run_on_file(&format!(
        r"
{SLOW_ROWS}
local jobs = {{}}
for i = 1, {WAITERS} do
  jobs[i] = function() drop_after(50, function() db.query(slow) end) end
end
lur.async.all(jobs)
-- Each statement stops at its own time, so the first connection is back early. Reading on
-- all of them waits for the last.
local reads = {{}}
for i = 1, {WAITERS} do
  reads[i] = read_one
end
local waited = timed(function() lur.async.all(reads) end)
assert(waited < {PROMPT_MS}, 'the reads waited ' .. waited .. ' ms for their connections')
"
    ));
}

#[test]
fn a_server_vm_is_clean_after_a_request_that_cancelled_waiting_calls() {
    let dir = tempfile::tempdir().unwrap();
    let server = Server::load(
        &format!(
            "lur.serve.http('GET', '/cancel', function()\n\
             \tleaked = true\n\
             \tlur.db.exec('CREATE TABLE IF NOT EXISTS t (x INTEGER)')\n\
             \tlur.db.tx(function(tx)\n\
             \t\ttx.exec('INSERT INTO t VALUES (1)')\n\
             \t\tfor _ = 1, {WAITERS} do\n\
             \t\t\tlur.async.race({{\n\
             \t\t\t\tfunction() lur.db.exec('INSERT INTO t VALUES (2)') end,\n\
             \t\t\t\tfunction() lur.async.sleep(20) end,\n\
             \t\t\t}})\n\
             \t\tend\n\
             \t\tlocal started = lur.time.monotonic_ms()\n\
             \t\tlur.db.query('SELECT 1')\n\
             \t\tassert(lur.time.monotonic_ms() - started < {PROMPT_MS}, 'the read waited')\n\
             \tend)\n\
             \treturn {{ body = 'ok' }}\n\
             end)\n\
             lur.serve.http('GET', '/state', function()\n\
             \treturn {{ body = tostring(leaked) .. ':' .. lur.db.query('SELECT count(*) AS n FROM t')[1].n }}\n\
             end)"
        ),
        RuntimeConfig {
            db_path: Some(dir.path().join("test.db")),
            pool_size: 1,
            per_event_timeout: Some(Duration::from_secs(30)),
            ..Default::default()
        },
    )
    .expect("app loads");

    let cancelled = server
        .dispatch("GET", "/cancel", b"")
        .expect("request runs");
    assert_eq!(
        cancelled.status,
        200,
        "{}",
        String::from_utf8_lossy(&cancelled.body)
    );
    // The one VM serves both requests: a global the first set is gone, the commit is there.
    let state = server.dispatch("GET", "/state", b"").expect("request runs");
    assert_eq!(state.body, b"nil:1");
}

/// Run `lur --timeout 1s` on `script` against a database file of its own.
fn lur_with_deadline(script: &str) -> assert_cmd::assert::Assert {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("script.lua");
    std::fs::write(&file, script).unwrap();
    Command::cargo_bin("lur")
        .expect("binary builds")
        .args(["--timeout", "1s", "--memory", "64m", "--db"])
        .arg(dir.path().join("test.db"))
        .arg(&file)
        .timeout(Duration::from_secs(20))
        .assert()
}

#[test]
fn the_deadline_ends_a_call_that_waits_for_the_lock() {
    lur_with_deadline(
        r"
lur.db.exec('CREATE TABLE t (x INTEGER)')
lur.db.tx(function(tx)
  tx.exec('INSERT INTO t VALUES (1)')
  lur.db.exec('INSERT INTO t VALUES (2)')
end)
",
    )
    .code(124)
    .stderr(predicate::str::contains("time limit"));
}

#[test]
fn the_deadline_ends_a_slow_statement() {
    lur_with_deadline(&format!(
        r"
{SLOW_ROWS}
lur.db.query(slow)
"
    ))
    .code(124)
    .stderr(predicate::str::contains("time limit"));
}
