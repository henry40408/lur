//! `--db` naming an in-memory `SQLite` database: every spelling opens one database that all
//! connections, and under `lur serve` all VMs, share; a call that would wait on a transaction
//! of its own script fails instead of hanging.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use assert_cmd::Command;
use lur::runtime::{Runtime, RuntimeConfig};
use lur::serve::Server;
use predicates::prelude::*;

fn runtime(db: &str) -> Runtime {
    Runtime::with_config(RuntimeConfig {
        db_path: Some(PathBuf::from(db)),
        ..Default::default()
    })
    .expect("runtime builds")
}

fn run(db: &str, script: &str) {
    runtime(db)
        .run(script)
        .unwrap_or_else(|e| panic!("{db}: script failed: {e}"));
}

/// Run `lur --db <db>` on `script`. `--timeout` only stops a call that waits for ever, which
/// is the failure under test; it is longer than the 5 s a call waits for a lock.
fn lur_on(db: &str, script: &str) -> assert_cmd::assert::Assert {
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), script).unwrap();
    Command::cargo_bin("lur")
        .expect("binary builds")
        .args(["--db", db, "--timeout", "20s", "--memory", "64m"])
        .arg(file.path())
        .assert()
}

/// A script that makes `nested_call` outside `tx` while its transaction is open. The call must
/// come back with an error, not wait for ever.
fn script_with_nested_call(nested_call: &str) -> String {
    format!(
        r"
lur.db.exec('CREATE TABLE t (id INTEGER PRIMARY KEY, name TEXT)')
lur.db.exec('INSERT INTO t(name) VALUES (?)', 'alice')

local ok, err = pcall(function()
  lur.db.tx(function(tx)
    tx.exec('INSERT INTO t(name) VALUES (?)', 'bob')
    assert(#tx.query('SELECT * FROM t') == 2, 'the transaction sees its own write')
    local nested_ok, nested_err = pcall(function() {nested_call} end)
    assert(not nested_ok, 'the nested call must fail')
    assert(tostring(nested_err):find('database is locked', 1, true), tostring(nested_err))
    error('stop')
  end)
end)
assert(not ok and tostring(err):find('stop', 1, true), tostring(err))
assert(#lur.db.query('SELECT * FROM t') == 1, 'the transaction rolled back')
lur.kv.set('k', 'v')
assert(lur.kv.get('k') == 'v', 'the database is usable again')
"
    )
}

#[test]
fn colon_memory_serves_db_and_kv() {
    run(
        ":memory:",
        "lur.db.exec('CREATE TABLE t (id INTEGER PRIMARY KEY, name TEXT)')\n\
         local r = lur.db.exec('INSERT INTO t(name) VALUES (?)', 'alice')\n\
         assert(r.rows_affected == 1 and r.last_insert_id == 1)\n\
         assert(lur.db.query('SELECT name FROM t')[1].name == 'alice')\n\
         lur.kv.set('k', 'v')\n\
         assert(lur.kv.get('k') == 'v')\n\
         assert(lur.kv.incr('n', 2) == 2)\n\
         assert(lur.kv.add('k', 'w') == false)\n\
         assert(lur.kv.cas('k', 'v', 'w') == true)\n\
         assert(lur.kv.update('k', function(cur) return cur .. '!' end) == 'w!')\n\
         lur.kv.delete('k')\n\
         assert(lur.kv.get('k') == nil)",
    );
}

#[test]
fn every_spelling_of_an_in_memory_database_opens_one_shared_database() {
    let spellings = [
        ":memory:",
        "file::memory:",
        "file::memory:?cache=shared",
        "file:%3Amemory%3A",
        "file:m?mode=memory",
        // A shared cache made a call inside `lur.db.tx` wait for ever. It opens the same
        // database as the rest, so the nested-call tests cover it, and the spelling is only
        // checked here.
        "file:m?mode=memory&cache=shared",
        "file:m?cache=shared&mode=memory",
        "file:/not/a/real/dir/x.db?mode=memory",
        "file:/m?vfs=memdb",
    ];
    for db in spellings {
        // Concurrent statements make the pool open more than one connection.
        run(
            db,
            "lur.db.exec('CREATE TABLE t (id INTEGER PRIMARY KEY, n INTEGER)')\n\
             local jobs = {}\n\
             for i = 1, 6 do\n\
               jobs[i] = function() lur.db.exec('INSERT INTO t(n) VALUES (?)', i) end\n\
             end\n\
             lur.async.all(jobs)\n\
             assert(lur.db.query('SELECT COUNT(*) AS c FROM t')[1].c == 6)\n\
             assert(lur.kv.incr('hits', 1) == 1)",
        );
    }
}

#[test]
fn the_database_outlives_the_connection_that_made_it() {
    // A temporary table makes lur close the connection it was made on (see README); with one
    // connection in the pool that must not take the database with it.
    run(
        ":memory:",
        "lur.db.exec('CREATE TABLE t (n INTEGER)')\n\
         lur.db.exec('INSERT INTO t VALUES (1)')\n\
         lur.kv.set('k', 'v')\n\
         lur.db.exec('CREATE TEMP TABLE scratch (x)')\n\
         lur.db.exec('PRAGMA case_sensitive_like = 1')\n\
         assert(#lur.db.query('SELECT n FROM t') == 1, 'table survived')\n\
         assert(lur.kv.get('k') == 'v', 'kv survived')",
    );
}

#[test]
fn each_runtime_has_its_own_in_memory_database() {
    run(":memory:", "lur.db.exec('CREATE TABLE only_here (x)')");
    let err = runtime(":memory:")
        .run("lur.db.query('SELECT * FROM only_here')")
        .expect_err("a second runtime starts empty")
        .to_string();
    assert!(err.contains("no such table"), "{err}");
}

#[test]
fn a_transaction_commits_and_rolls_back_in_memory() {
    run(
        ":memory:",
        "lur.db.exec('CREATE TABLE acct (id INTEGER PRIMARY KEY, bal INTEGER)')\n\
         lur.db.exec('INSERT INTO acct VALUES (1, 100)')\n\
         lur.db.tx(function(tx) tx.exec('UPDATE acct SET bal = 50') end)\n\
         assert(lur.db.query('SELECT bal FROM acct')[1].bal == 50, 'committed')\n\
         local ok = pcall(lur.db.tx, function(tx)\n\
           tx.exec('UPDATE acct SET bal = 999')\n\
           error('boom')\n\
         end)\n\
         assert(not ok)\n\
         assert(lur.db.query('SELECT bal FROM acct')[1].bal == 50, 'rolled back')",
    );
}

#[test]
fn a_nested_query_in_a_transaction_fails_instead_of_hanging() {
    let script = script_with_nested_call("lur.db.query('SELECT * FROM t')");
    lur_on(":memory:", &script).code(0);
}

#[test]
fn a_nested_kv_call_in_a_transaction_fails_instead_of_hanging() {
    let script = script_with_nested_call("lur.kv.get('k')");
    lur_on(":memory:", &script).code(0);
}

#[test]
fn the_cli_opens_colon_memory() {
    lur_on(
        ":memory:",
        "lur.db.exec('CREATE TABLE t (id INTEGER PRIMARY KEY, name TEXT)')\n\
         lur.db.exec('INSERT INTO t(name) VALUES (?)', 'alice')\n\
         lur.kv.set('k', 'v')\n\
         print(lur.kv.get('k'), #lur.db.query('SELECT * FROM t'))",
    )
    .code(0)
    .stdout(predicate::str::contains("v\t1"));
}

#[test]
fn the_database_stops_growing_at_the_memory_limit() {
    let runtime = Runtime::with_config(RuntimeConfig {
        db_path: Some(PathBuf::from(":memory:")),
        memory_limit: 8 * 1024 * 1024,
        ..Default::default()
    })
    .expect("runtime builds");
    // The pragma raises the limit of the connection, not of the database. The loop would end
    // at 64 MiB if the database had no limit of its own. Rows of a transaction that sit in the
    // page cache are not in the database yet, so a few more than 8 fit.
    runtime
        .run(
            "lur.db.exec('CREATE TABLE blobs (b BLOB)')\n\
             local inserted = 0\n\
             local ok, err = pcall(lur.db.tx, function(tx)\n\
               tx.exec('PRAGMA max_page_count = 1000000')\n\
               for i = 1, 64 do\n\
                 tx.exec('INSERT INTO blobs VALUES (zeroblob(1048576))')\n\
                 inserted = i\n\
               end\n\
             end)\n\
             assert(not ok, 'the limit must stop the inserts')\n\
             assert(tostring(err):find('database or disk is full', 1, true), tostring(err))\n\
             assert(inserted >= 1 and inserted < 16, 'inserted ' .. inserted)\n\
             lur.kv.set('k', 'v')\n\
             assert(lur.kv.get('k') == 'v', 'the database works after the failure')",
        )
        .unwrap_or_else(|e| panic!("script failed: {e}"));
}

#[test]
fn shared_cache_on_a_file_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let db = format!("file:{}/x.db?cache=shared", dir.path().display());
    let err = runtime(&db)
        .run("lur.db.query('SELECT 1')")
        .expect_err("shared cache must be refused")
        .to_string();
    assert!(err.contains("cache=shared is not supported"), "{err}");
}

#[test]
fn a_file_database_is_unchanged() {
    // Neither a plain path nor a URI that only looks close is taken for memory.
    let dir = tempfile::tempdir().unwrap();
    for name in ["plain.db", "memory.db", "mode=memory.db"] {
        let path = dir.path().join(name);
        run(
            path.to_str().unwrap(),
            "lur.db.exec('CREATE TABLE t (x)')\nlur.kv.set('k', 'v')",
        );
        assert!(path.exists(), "{name} must be a file");
    }
    let uri = format!("file:{}/uri.db?mode=rwc", dir.path().display());
    run(&uri, "lur.db.exec('CREATE TABLE t (x)')");
    assert!(dir.path().join("uri.db").exists());
}

#[test]
fn every_vm_of_a_server_shares_one_in_memory_database() {
    // `lur.state` is shared by the VMs, so it tells the test when the write is done and tells
    // the write when the read is done.
    let server = Server::load(
        "lur.serve.http('POST', '/write', function()\n\
         \tlur.db.exec('CREATE TABLE IF NOT EXISTS seen (who TEXT)')\n\
         \tlur.db.exec('INSERT INTO seen VALUES (?)', 'writer')\n\
         \tlur.kv.set('who', 'writer')\n\
         \tlur.state.set('written', true)\n\
         \tfor _ = 1, 500 do\n\
         \t\tif lur.state.get('read_done') then break end\n\
         \t\tlur.async.sleep(10)\n\
         \tend\n\
         \treturn { body = 'done' }\n\
         end)\n\
         lur.serve.http('GET', '/ready', function()\n\
         \treturn { body = tostring(lur.state.get('written') == true) }\n\
         end)\n\
         lur.serve.http('GET', '/read', function()\n\
         \tlocal rows = lur.db.query('SELECT who FROM seen')\n\
         \tlocal body = #rows .. ':' .. tostring(lur.kv.get('who'))\n\
         \tlur.state.set('read_done', true)\n\
         \treturn { body = body }\n\
         end)",
        RuntimeConfig {
            db_path: Some(PathBuf::from(":memory:")),
            pool_size: 2,
            ..Default::default()
        },
    )
    .expect("app loads");

    std::thread::scope(|scope| {
        // The write keeps its VM until the read is done, so the other VM answers the read.
        scope.spawn(|| server.dispatch("POST", "/write", b"").expect("write runs"));
        let deadline = Instant::now() + Duration::from_secs(10);
        while server
            .dispatch("GET", "/ready", b"")
            .expect("ready runs")
            .body
            != b"true"
        {
            assert!(
                Instant::now() < deadline,
                "the write did not finish its inserts"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        let read = server.dispatch("GET", "/read", b"").expect("read runs");
        assert_eq!(read.status, 200);
        assert_eq!(read.body, b"1:writer");
    });
}

#[test]
fn runtimes_built_from_one_config_share_the_database_and_its_locks() {
    // A busy error must not reach the script, as with a file database.
    const THREADS: i64 = 4;
    const PER_THREAD: i64 = 40;

    let config = RuntimeConfig {
        db_path: Some(PathBuf::from(":memory:")),
        ..Default::default()
    };
    // This runtime is gone before the others start; the database stays.
    Runtime::with_config(config.clone())
        .expect("runtime builds")
        .run(
            "lur.db.exec('CREATE TABLE ctr (k TEXT PRIMARY KEY, n INTEGER)')\n\
             lur.db.exec('INSERT INTO ctr VALUES (?, 0)', 'c')",
        )
        .expect("seed counter");

    let workers: Vec<_> = (0..THREADS)
        .map(|_| {
            let config = config.clone();
            std::thread::spawn(move || {
                Runtime::with_config(config)
                    .expect("runtime builds")
                    .run(&format!(
                        "for _ = 1, {PER_THREAD} do\n\
                           lur.db.tx(function(tx) tx.exec('UPDATE ctr SET n = n + 1') end)\n\
                           lur.db.exec('UPDATE ctr SET n = n + 1')\n\
                           lur.kv.incr('hits', 1)\n\
                         end"
                    ))
                    .expect("concurrent writers finish without a busy error");
            })
        })
        .collect();
    for worker in workers {
        worker.join().expect("worker thread joined");
    }

    Runtime::with_config(config)
        .expect("runtime builds")
        .run(&format!(
            "assert(lur.db.query('SELECT n FROM ctr')[1].n == {})\n\
             assert(lur.kv.get('hits') == '{}')",
            THREADS * PER_THREAD * 2,
            THREADS * PER_THREAD
        ))
        .expect("every increment was counted");
}
