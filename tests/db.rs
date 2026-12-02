use std::path::PathBuf;
use std::time::Duration;

use lur::runtime::{Runtime, RuntimeConfig};

fn db_runtime(path: PathBuf) -> Runtime {
    Runtime::with_config(RuntimeConfig {
        db_path: Some(path),
        ..Default::default()
    })
    .expect("runtime builds")
}

#[test]
fn db_exec_creates_table_and_inserts() {
    let dir = tempfile::tempdir().unwrap();
    let rt = db_runtime(dir.path().join("test.db"));
    rt.run(
        "lur.db.exec('CREATE TABLE t (id INTEGER PRIMARY KEY, name TEXT)')\n\
         local r = lur.db.exec('INSERT INTO t(name) VALUES (?)', 'alice')\n\
         assert(r.rows_affected == 1, 'rows_affected')\n\
         assert(r.last_insert_id == 1, 'last_insert_id')",
    )
    .expect("exec works");
}

#[test]
fn db_query_returns_rows_with_type_mapping() {
    let dir = tempfile::tempdir().unwrap();
    let rt = db_runtime(dir.path().join("test.db"));
    rt.run(
        "lur.db.exec('CREATE TABLE t (i INTEGER, r REAL, s TEXT, n TEXT)')\n\
         lur.db.exec('INSERT INTO t VALUES (?, ?, ?, ?)', 42, 3.5, 'hi', lur.null)\n\
         local rows = lur.db.query('SELECT i, r, s, n FROM t')\n\
         assert(#rows == 1, 'one row')\n\
         local row = rows[1]\n\
         assert(row.i == 42, 'integer')\n\
         assert(row.r == 3.5, 'real')\n\
         assert(row.s == 'hi', 'text')\n\
         assert(row.n == lur.null, 'null maps to lur.null')",
    )
    .expect("query + type mapping");
}

#[test]
fn db_boolean_and_binary_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let rt = db_runtime(dir.path().join("test.db"));
    rt.run(
        "lur.db.exec('CREATE TABLE b (flag INTEGER, data BLOB)')\n\
         lur.db.exec('INSERT INTO b VALUES (?, ?)', true, '\\0\\255bin')\n\
         local row = lur.db.query('SELECT flag, data FROM b')[1]\n\
         assert(row.flag == 1, 'boolean stored as 1')\n\
         assert(row.data == '\\0\\255bin', 'binary blob round-trips')",
    )
    .expect("boolean + binary round-trip");
}

#[test]
fn kv_set_get_delete_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let rt = db_runtime(dir.path().join("test.db"));
    rt.run(
        "assert(lur.kv.get('missing') == nil, 'miss is nil')\n\
         lur.kv.set('k', 'value-bytes')\n\
         assert(lur.kv.get('k') == 'value-bytes', 'get after set')\n\
         lur.kv.set('k', 'updated')\n\
         assert(lur.kv.get('k') == 'updated', 'overwrite')\n\
         lur.kv.delete('k')\n\
         assert(lur.kv.get('k') == nil, 'gone after delete')",
    )
    .expect("kv round-trip");
}

#[test]
fn tx_commits_on_normal_return() {
    let dir = tempfile::tempdir().unwrap();
    let rt = db_runtime(dir.path().join("test.db"));
    rt.run(
        "lur.db.exec('CREATE TABLE acct (id INTEGER PRIMARY KEY, bal INTEGER)')\n\
         lur.db.exec('INSERT INTO acct VALUES (1, 100)')\n\
         lur.db.exec('INSERT INTO acct VALUES (2, 0)')\n\
         lur.db.tx(function(tx)\n\
           tx.exec('UPDATE acct SET bal = bal - 50 WHERE id = 1')\n\
           tx.exec('UPDATE acct SET bal = bal + 50 WHERE id = 2')\n\
         end)\n\
         local a = lur.db.query('SELECT bal FROM acct WHERE id = 1')[1].bal\n\
         local b = lur.db.query('SELECT bal FROM acct WHERE id = 2')[1].bal\n\
         assert(a == 50, 'id1 = ' .. a)\n\
         assert(b == 50, 'id2 = ' .. b)",
    )
    .expect("tx commits on return");
}

#[test]
fn tx_rolls_back_on_error() {
    let dir = tempfile::tempdir().unwrap();
    let rt = db_runtime(dir.path().join("test.db"));
    rt.run(
        "lur.db.exec('CREATE TABLE acct (id INTEGER PRIMARY KEY, bal INTEGER)')\n\
         lur.db.exec('INSERT INTO acct VALUES (1, 100)')\n\
         local ok = pcall(function()\n\
           lur.db.tx(function(tx)\n\
             tx.exec('UPDATE acct SET bal = 999 WHERE id = 1')\n\
             error('boom')\n\
           end)\n\
         end)\n\
         assert(ok == false, 'tx must propagate the error')\n\
         local a = lur.db.query('SELECT bal FROM acct WHERE id = 1')[1].bal\n\
         assert(a == 100, 'must be rolled back, got ' .. a)",
    )
    .expect("tx rolls back on error");
}

#[test]
fn kv_incr_is_atomic_under_concurrent_writers() {
    // Separate Runtimes/pools over one WAL db must not lose an increment;
    // retry-with-jitter absorbs the SQLITE_BUSY herd busy_timeout alone would surface.
    const THREADS: i64 = 4;
    const PER_THREAD: i64 = 200;

    let dir = tempfile::tempdir().unwrap();
    let config = RuntimeConfig {
        db_path: Some(dir.path().join("counter.db")),
        ..Default::default()
    };

    // Create db + WAL + seed first so workers contend on writes, not on the
    // cold-open WAL switch (a separate startup race).
    Runtime::with_config(config.clone())
        .expect("runtime builds")
        .run("lur.kv.incr('c', 0)")
        .expect("seed counter at 0");

    let handles: Vec<_> = (0..THREADS)
        .map(|_| {
            let cfg = config.clone();
            std::thread::spawn(move || {
                let rt = Runtime::with_config(cfg).expect("runtime builds");
                rt.run(&format!("for _ = 1, {PER_THREAD} do lur.kv.incr('c') end"))
                    .expect("incr loop runs");
            })
        })
        .collect();
    for h in handles {
        h.join().expect("worker thread joined");
    }

    let rt = Runtime::with_config(config).expect("runtime builds");
    rt.run(&format!(
        "assert(tonumber(lur.kv.get('c')) == {}, 'lost an update: got ' .. tostring(lur.kv.get('c')))",
        THREADS * PER_THREAD
    ))
    .expect("concurrent counter total is exact");
}

#[test]
fn db_without_a_path_errors() {
    let rt = Runtime::new().expect("runtime builds"); // db_path is None
    assert!(
        rt.run("lur.db.exec('SELECT 1')").is_err(),
        "using lur.db without --db must error"
    );
}

#[test]
fn tx_uses_a_write_lock_and_still_commits_and_rolls_back() {
    let dir = tempfile::tempdir().unwrap();
    let rt = db_runtime(dir.path().join("test.db"));
    rt.run(
        "lur.db.exec('CREATE TABLE t (id INTEGER PRIMARY KEY, n INTEGER)')\n\
         lur.db.exec('INSERT INTO t VALUES (1, 0)')\n\
         lur.db.tx(function(tx) tx.exec('UPDATE t SET n = 5 WHERE id = 1') end)\n\
         assert(lur.db.query('SELECT n FROM t WHERE id=1')[1].n == 5, 'committed')\n\
         pcall(function()\n\
           lur.db.tx(function(tx)\n\
             tx.exec('UPDATE t SET n = 99 WHERE id = 1')\n\
             error('boom')\n\
           end)\n\
         end)\n\
         assert(lur.db.query('SELECT n FROM t WHERE id=1')[1].n == 5, 'rolled back')",
    )
    .expect("tx commit + rollback under IMMEDIATE");
}

#[test]
fn kv_get_reads_an_integer_cell_as_decimal_bytes() {
    // INTEGER cells read back as decimal bytes, not a Vec<u8> decode error.
    let dir = tempfile::tempdir().unwrap();
    let rt = db_runtime(dir.path().join("test.db"));
    rt.run(
        "lur.db.exec(\"INSERT INTO lur_kv(key,value) VALUES('c', 42)\")\n\
         assert(lur.kv.get('c') == '42', 'integer cell reads as \"42\"')\n\
         lur.kv.set('b', 'raw')\n\
         assert(lur.kv.get('b') == 'raw', 'blob cell still reads raw bytes')\n\
         assert(lur.kv.get('missing') == nil, 'absent is nil')",
    )
    .expect("type-aware kv.get");
}

#[test]
fn kv_add_and_cas() {
    let dir = tempfile::tempdir().unwrap();
    let rt = db_runtime(dir.path().join("test.db"));
    rt.run(
        "assert(lur.kv.add('k', 'first') == true, 'add inserts when absent')\n\
         assert(lur.kv.add('k', 'second') == false, 'add is a no-op when present')\n\
         assert(lur.kv.get('k') == 'first', 'value kept from first add')\n\
         -- cas update-if-equal\n\
         assert(lur.kv.cas('k', 'first', 'next') == true, 'cas applies on match')\n\
         assert(lur.kv.cas('k', 'first', 'nope') == false, 'cas rejects on mismatch')\n\
         assert(lur.kv.get('k') == 'next', 'value is the cas result')\n\
         -- cas set-if-absent (expected = nil)\n\
         assert(lur.kv.cas('fresh', nil, 'v') == true, 'cas(nil,...) sets when absent')\n\
         assert(lur.kv.cas('fresh', nil, 'v2') == false, 'cas(nil,...) fails when present')\n\
         -- cas delete-if-equal (new = nil)\n\
         assert(lur.kv.cas('fresh', 'v', nil) == true, 'cas(...,nil) deletes on match')\n\
         assert(lur.kv.get('fresh') == nil, 'deleted')",
    )
    .expect("kv add + cas");
}

#[test]
fn kv_update_read_modify_write() {
    let dir = tempfile::tempdir().unwrap();
    let rt = db_runtime(dir.path().join("test.db"));
    rt.run(
        "-- create via update (current is nil)\n\
         local v = lur.kv.update('k', function(cur)\n\
           assert(cur == nil, 'absent starts nil')\n\
           return 'a'\n\
         end)\n\
         assert(v == 'a', 'update returns the new value')\n\
         -- transform existing\n\
         lur.kv.update('k', function(cur) return cur .. 'b' end)\n\
         assert(lur.kv.get('k') == 'ab', 'appended')\n\
         -- delete by returning nil\n\
         local d = lur.kv.update('k', function(_) return nil end)\n\
         assert(d == nil and lur.kv.get('k') == nil, 'nil deletes')\n\
         -- re-entry from inside the transform errors\n\
         local ok, err = pcall(function()\n\
           lur.kv.update('k', function(_) lur.kv.set('x', 'y'); return '1' end)\n\
         end)\n\
         assert(ok == false and tostring(err):find('re%-enter'), 'reentry blocked: ' .. tostring(err))",
    )
    .expect("kv update RMW + reentry guard");
}

#[test]
fn kv_update_no_leaked_transaction_after_transform_error() {
    // An erroring transform must not leak an open IMMEDIATE tx on the pooled
    // connection, or the next update would block on SQLite's single writer.
    let dir = tempfile::tempdir().unwrap();
    let rt = db_runtime(dir.path().join("test.db"));
    rt.run(
        "local ok, err = pcall(function()\n\
           lur.kv.update('z', function(_) error('boom') end)\n\
         end)\n\
         assert(ok == false, 'expected error from bad transform: ' .. tostring(err))\n\
         local v = lur.kv.update('z2', function(_) return 'ok' end)\n\
         assert(v == 'ok', 'a fresh update works after a transform error (no leaked transaction): got ' .. tostring(v))",
    )
    .expect("no leaked transaction after transform error");
}

#[test]
fn kv_get_reads_a_real_cell_as_decimal_bytes() {
    // REAL cells read back as decimal bytes, not a Vec<u8> decode error.
    let dir = tempfile::tempdir().unwrap();
    let rt = db_runtime(dir.path().join("test.db"));
    rt.run(
        "lur.db.exec(\"INSERT INTO lur_kv(key,value) VALUES('r', 3.5)\")\n\
         assert(lur.kv.get('r') == '3.5', 'real cell reads as \"3.5\"')\n\
         -- INTEGER cell → decimal string\n\
         lur.db.exec(\"INSERT INTO lur_kv(key,value) VALUES('i', 42)\")\n\
         assert(lur.kv.get('i') == '42', 'integer cell reads as \"42\"')\n\
         -- TEXT/BLOB cell → raw bytes\n\
         lur.kv.set('t', 'hello')\n\
         assert(lur.kv.get('t') == 'hello', 'text cell reads as raw bytes')\n\
         -- NULL cell → nil\n\
         lur.db.exec(\"INSERT INTO lur_kv(key,value) VALUES('n', NULL)\")\n\
         assert(lur.kv.get('n') == nil, 'null cell reads as nil')",
    )
    .expect("REAL cell reads as decimal bytes");
}

#[test]
fn kv_incr_decr_counters() {
    let dir = tempfile::tempdir().unwrap();
    let rt = db_runtime(dir.path().join("test.db"));
    rt.run(
        "assert(lur.kv.incr('hits') == 1, 'first incr creates at 1')\n\
         assert(lur.kv.incr('hits', 4) == 5, 'incr by 4')\n\
         assert(lur.kv.decr('hits', 2) == 3, 'decr by 2')\n\
         assert(lur.kv.get('hits') == '3', 'counter reads back as decimal bytes')\n\
         -- incr on a non-integer value errors and leaves it intact\n\
         lur.kv.set('blob', 'hello')\n\
         local ok, err = pcall(function() return lur.kv.incr('blob') end)\n\
         assert(ok == false, 'incr on a blob errors')\n\
         assert(tostring(err):find('not an integer'), 'clear message: ' .. tostring(err))\n\
         assert(lur.kv.get('blob') == 'hello', 'blob untouched after failed incr')\n\
         -- decr on a non-integer value errors with decr voicing (not incr)\n\
         lur.kv.set('blob2', 'x')\n\
         local ok2, err2 = pcall(function() return lur.kv.decr('blob2') end)\n\
         assert(ok2 == false, 'decr on a blob errors')\n\
         assert(tostring(err2):find('lur.kv.decr'), 'decr error is voiced as decr: ' .. tostring(err2))\n\
         -- fractional step must be rejected (Luau would silently truncate via coercion)\n\
         local ok3, err3 = pcall(function() return lur.kv.incr('hits', 1.5) end)\n\
         assert(ok3 == false and tostring(err3):find('must be integer'), 'fractional step rejected: ' .. tostring(err3))",
    )
    .expect("kv incr/decr");
}

#[test]
fn db_exec_survives_concurrent_writers() {
    // Retry-with-jitter: no "database is locked" across separate pools.
    const THREADS: i64 = 4;
    const PER_THREAD: i64 = 100;

    let dir = tempfile::tempdir().unwrap();
    let config = RuntimeConfig {
        db_path: Some(dir.path().join("w.db")),
        ..Default::default()
    };

    Runtime::with_config(config.clone())
        .expect("runtime builds")
        .run("lur.db.exec('CREATE TABLE hits (id INTEGER PRIMARY KEY AUTOINCREMENT)')")
        .expect("create table");

    let handles: Vec<_> = (0..THREADS)
        .map(|_| {
            let cfg = config.clone();
            std::thread::spawn(move || {
                let rt = Runtime::with_config(cfg).expect("runtime builds");
                rt.run(&format!(
                    "for _ = 1, {PER_THREAD} do lur.db.exec('INSERT INTO hits DEFAULT VALUES') end"
                ))
                .expect("concurrent inserts succeed without a busy error");
            })
        })
        .collect();
    for h in handles {
        h.join().expect("worker thread joined");
    }

    let rt = Runtime::with_config(config).expect("runtime builds");
    rt.run(&format!(
        "local r = lur.db.query('SELECT COUNT(*) AS n FROM hits'); \
         assert(r[1].n == {}, 'row count mismatch: ' .. tostring(r[1].n))",
        THREADS * PER_THREAD
    ))
    .expect("all inserts landed");
}

#[test]
fn db_tx_survives_concurrent_writers() {
    // BEGIN IMMEDIATE fails busy before the body runs, so retrying it is safe.
    const THREADS: i64 = 4;
    const PER_THREAD: i64 = 60;

    let dir = tempfile::tempdir().unwrap();
    let config = RuntimeConfig {
        db_path: Some(dir.path().join("tx.db")),
        ..Default::default()
    };

    Runtime::with_config(config.clone())
        .expect("runtime builds")
        .run(
            "lur.db.exec('CREATE TABLE ctr (k TEXT PRIMARY KEY, n INTEGER)') \
             lur.db.exec('INSERT INTO ctr VALUES (?, 0)', 'c')",
        )
        .expect("seed counter");

    let handles: Vec<_> = (0..THREADS)
        .map(|_| {
            let cfg = config.clone();
            std::thread::spawn(move || {
                let rt = Runtime::with_config(cfg).expect("runtime builds");
                rt.run(&format!(
                    "for _ = 1, {PER_THREAD} do \
                       lur.db.tx(function(tx) \
                         tx.exec('UPDATE ctr SET n = n + 1 WHERE k = ?', 'c') \
                       end) \
                     end"
                ))
                .expect("concurrent transactions commit without a busy error");
            })
        })
        .collect();
    for h in handles {
        h.join().expect("worker thread joined");
    }

    let rt = Runtime::with_config(config).expect("runtime builds");
    rt.run(&format!(
        "local r = lur.db.query('SELECT n FROM ctr WHERE k = ?', 'c'); \
         assert(r[1].n == {}, 'lost a tx update: ' .. tostring(r[1].n))",
        THREADS * PER_THREAD
    ))
    .expect("all transactions committed");
}

#[test]
fn kv_update_writes_bytes_that_cas_can_match() {
    // Regression: update must store a BLOB like set/add/cas; a TEXT value never
    // equals a BLOB-bound CAS operand in SQLite.
    let dir = tempfile::tempdir().unwrap();
    let config = RuntimeConfig {
        db_path: Some(dir.path().join("u.db")),
        ..Default::default()
    };
    let rt = Runtime::with_config(config).expect("runtime builds");
    rt.run(
        "lur.kv.update('k', function(_) return 'hello' end)\n\
         assert(lur.kv.get('k') == 'hello', 'update value reads back')\n\
         assert(lur.kv.cas('k', 'hello', 'world') == true, 'cas matches update-written value')\n\
         assert(lur.kv.get('k') == 'world', 'cas applied')",
    )
    .expect("update-written value is cas-able");
}

#[test]
fn kv_update_guard_does_not_reject_concurrent_siblings() {
    // Regression: the IN_KV_UPDATE guard wraps only the transform, not the tx
    // I/O awaits, or a sibling lur.async kv call is rejected as re-entry.
    let dir = tempfile::tempdir().unwrap();
    let config = RuntimeConfig {
        db_path: Some(dir.path().join("g.db")),
        ..Default::default()
    };
    let rt = Runtime::with_config(config).expect("runtime builds");
    rt.run(
        "lur.kv.set('shared', 'x')\n\
         lur.kv.update('c', function(_) return '0' end)\n\
         local tasks = {}\n\
         for _ = 1, 200 do\n\
           tasks[#tasks+1] = function()\n\
             lur.kv.update('c', function(v) return tostring((tonumber(v) or 0) + 1) end)\n\
           end\n\
         end\n\
         for _ = 1, 400 do\n\
           tasks[#tasks+1] = function()\n\
             assert(lur.kv.get('shared') == 'x', 'sibling get must not be rejected during update')\n\
           end\n\
         end\n\
         lur.async.all(tasks)\n\
         assert(lur.kv.get('c') == '200', 'all updates applied: got ' .. tostring(lur.kv.get('c')))",
    )
    .expect("concurrent kv.update + sibling kv.get must all succeed");
}

#[test]
fn tx_fails_after_sqlite_rolls_it_back() {
    let dir = tempfile::tempdir().unwrap();
    let rt = db_runtime(dir.path().join("test.db"));
    rt.run(
        r"
local db = lur.db
db.exec('CREATE TABLE t (x INTEGER)')
db.exec('CREATE TABLE u (x INTEGER UNIQUE)')
db.exec('INSERT INTO u VALUES (1)')
db.exec([[CREATE TRIGGER no_negative BEFORE INSERT ON t WHEN new.x < 0
          BEGIN SELECT RAISE(ROLLBACK, 'negative'); END]])

local failing = {
  function(tx) tx.query('INSERT OR ROLLBACK INTO u VALUES (1) RETURNING x') end,
  function(tx) tx.exec('INSERT OR ROLLBACK INTO u VALUES (1)') end,
  function(tx) tx.exec('INSERT INTO t VALUES (-1)') end,
}
local afterwards = {
  function(tx) tx.exec('INSERT INTO t VALUES (2)') end,
  function(tx) tx.query('INSERT INTO t VALUES (2) RETURNING x') end,
  function(tx) pcall(tx.exec, 'INSERT INTO t VALUES (2)') end,
  function() end,
}
for i, fail in ipairs(failing) do
  for j, after in ipairs(afterwards) do
    local ok, err = pcall(db.tx, function(tx)
      tx.exec('INSERT INTO t VALUES (1)')
      assert(not pcall(fail, tx))
      after(tx)
    end)
    local case = i .. '/' .. j .. ': '
    assert(not ok, case .. 'tx must raise')
    assert(tostring(err):find('rolled the transaction back', 1, true), case .. tostring(err))
    assert(#db.query('SELECT x FROM t') == 0, case .. 'nothing stored')
  end
end

db.tx(function(tx) tx.exec('INSERT INTO t VALUES (3)') end)
db.exec('VACUUM')
assert(#db.query('SELECT x FROM t') == 1, 'the database is usable afterwards')
",
    )
    .expect("a lost transaction is reported");
}

#[test]
fn tx_reports_a_cancelled_statement_that_would_have_rolled_it_back() {
    let dir = tempfile::tempdir().unwrap();
    let rt = db_runtime(dir.path().join("test.db"));
    rt.run(
        r"
local db = lur.db
db.exec('CREATE TABLE t (x INTEGER)')
db.exec('CREATE TABLE u (x INTEGER UNIQUE)')
db.exec('INSERT INTO u VALUES (1)')
-- Slow, then rolls back on the duplicate it inserts last.
local slow = [[INSERT OR ROLLBACK INTO u
  WITH RECURSIVE n(i) AS (SELECT 2 UNION ALL SELECT i + 1 FROM n WHERE i < 100000)
  SELECT i FROM n UNION ALL SELECT 1]]
for _, after in ipairs({
  function(tx) tx.exec('INSERT INTO t VALUES (2)') end,
  function() end,
}) do
  local ok, err = pcall(db.tx, function(tx)
    tx.exec('INSERT INTO t VALUES (1)')
    lur.async.race({ function() tx.exec(slow) end, function() end })
    after(tx)
  end)
  assert(not ok, 'tx must raise')
  assert(tostring(err):find('a statement in it was cancelled', 1, true), tostring(err))
  assert(#db.query('SELECT x FROM t') == 0, 'nothing stored')
end
",
    )
    .expect("a lost transaction is reported");
}

#[test]
fn tx_keeps_going_after_an_error_that_leaves_it_open() {
    let dir = tempfile::tempdir().unwrap();
    let rt = db_runtime(dir.path().join("test.db"));
    rt.run(
        "lur.db.exec('CREATE TABLE u (x INTEGER UNIQUE)')\n\
         lur.db.tx(function(tx)\n\
           tx.exec('INSERT INTO u VALUES (1)')\n\
           assert(not pcall(tx.exec, 'INSERT INTO u VALUES (1)'))\n\
           assert(not pcall(tx.query, 'SELECT * FROM missing'))\n\
           tx.exec('INSERT INTO u VALUES (2)')\n\
         end)\n\
         assert(#lur.db.query('SELECT x FROM u') == 2)",
    )
    .expect("the transaction commits");
}

/// A `parent` row that one `child` row references with `ON DELETE CASCADE`.
const PARENT_AND_CHILD: &str = r"
local db = lur.db
db.exec('CREATE TABLE parent (id INTEGER PRIMARY KEY)')
db.exec('CREATE TABLE child (parent_id INTEGER REFERENCES parent (id) ON DELETE CASCADE)')
db.exec('INSERT INTO parent VALUES (1)')
db.exec('INSERT INTO child VALUES (1)')
local function assert_enforced()
  for _ = 1, 30 do
    assert(db.query('PRAGMA foreign_keys')[1].foreign_keys == 1, 'foreign keys left off')
    db.tx(function(tx)
      assert(tx.query('PRAGMA foreign_keys')[1].foreign_keys == 1, 'foreign keys off in tx')
    end)
  end
end
";

fn run_with_parent_and_child(script: &str) {
    let dir = tempfile::tempdir().unwrap();
    let rt = db_runtime(dir.path().join("test.db"));
    rt.run(&format!("{PARENT_AND_CHILD}\n{script}"))
        .expect("script passes");
}

#[test]
fn tx_without_foreign_keys_rebuilds_a_referenced_table() {
    run_with_parent_and_child(
        r"
db.tx(function(tx)
  tx.exec('CREATE TABLE rebuilt (id INTEGER PRIMARY KEY, name TEXT)')
  tx.exec('INSERT INTO rebuilt (id) SELECT id FROM parent')
  tx.exec('DROP TABLE parent')
  tx.exec('ALTER TABLE rebuilt RENAME TO parent')
end, { foreign_keys = false })
assert(#db.query('SELECT * FROM child') == 1, 'child rows are kept')
assert(db.query('SELECT name FROM parent WHERE id = 1')[1] ~= nil, 'parent is rebuilt')
assert_enforced()
assert(not pcall(db.exec, 'INSERT INTO child VALUES (99)'))
",
    );
}

#[test]
fn tx_with_foreign_keys_runs_on_delete_actions() {
    run_with_parent_and_child(
        r"
for _, opts in ipairs({ {}, { foreign_keys = true } }) do
  db.exec('INSERT OR IGNORE INTO parent VALUES (1)')
  db.exec('INSERT INTO child VALUES (1)')
  db.tx(function(tx) tx.exec('DELETE FROM parent') end, opts)
  assert(#db.query('SELECT * FROM child') == 0, 'cascade runs')
end
",
    );
}

#[test]
fn tx_without_foreign_keys_rolls_back_a_broken_reference() {
    run_with_parent_and_child(
        r#"
-- A table by this name must not stand in for the check.
db.exec('CREATE TABLE pragma_foreign_key_check (x)')
local function broken(expected, change)
  local ok, err = pcall(db.tx, function(tx)
    tx.exec('CREATE TABLE marker (x)')
    change(tx)
  end, { foreign_keys = false })
  assert(not ok, 'commit must fail')
  err = tostring(err)
  assert(err:find('lur.db.tx: foreign key check failed: ' .. expected, 1, true), err)
  assert(#db.query("SELECT 1 FROM sqlite_master WHERE name = 'marker'") == 0, 'rolled back')
  assert(#db.query('SELECT * FROM child') == 1, 'child unchanged')
  assert(#db.query('SELECT * FROM parent') == 1, 'parent unchanged')
end
broken('rowid 2 of table "child" has no matching row in "parent"', function(tx)
  tx.exec('INSERT INTO child VALUES (99)')
end)
broken('rowid 1 of table "child" has no matching row in "parent"', function(tx)
  tx.exec('DROP TABLE parent')
  tx.exec('CREATE TABLE parent (id INTEGER PRIMARY KEY)')
end)
assert_enforced()
db.exec('INSERT INTO child VALUES (1)')
"#,
    );
}

#[test]
fn tx_foreign_key_check_describes_a_table_without_rowid() {
    run_with_parent_and_child(
        r#"
db.exec('CREATE TABLE tag (name TEXT PRIMARY KEY, parent_id REFERENCES parent) WITHOUT ROWID')
local ok, err = pcall(db.tx, function(tx)
  tx.exec("INSERT INTO tag VALUES ('a', 99)")
end, { foreign_keys = false })
assert(not ok)
err = tostring(err)
assert(err:find('a row of table "tag" has no matching row in "parent"', 1, true), err)
assert(#db.query('SELECT * FROM tag') == 0)
"#,
    );
}

#[test]
fn tx_reports_a_foreign_key_check_that_cannot_run() {
    run_with_parent_and_child(
        r#"
db.exec('CREATE TABLE loose (id INTEGER)')
local ok, err = pcall(db.tx, function(tx)
  tx.exec('CREATE TABLE bad (loose_id REFERENCES loose (id))')
end, { foreign_keys = false })
assert(not ok)
err = tostring(err)
assert(err:find('lur.db.tx: foreign key check: ', 1, true), err)
assert(err:find('foreign key mismatch', 1, true), err)
assert(#db.query("SELECT 1 FROM sqlite_master WHERE name = 'bad'") == 0, 'rolled back')
assert_enforced()
"#,
    );
}

#[test]
fn tx_without_foreign_keys_still_rolls_back_on_error() {
    run_with_parent_and_child(
        r"
local ok = pcall(db.tx, function(tx)
  tx.exec('DELETE FROM child')
  error('stop')
end, { foreign_keys = false })
assert(not ok)
assert(#db.query('SELECT * FROM child') == 1)
assert_enforced()
",
    );
}

#[test]
fn tx_foreign_key_check_covers_rows_the_transaction_did_not_touch() {
    run_with_parent_and_child(
        r"
db.exec('PRAGMA foreign_keys = OFF; INSERT INTO child VALUES (99)')
local ok, err = pcall(db.tx, function() end, { foreign_keys = false })
assert(not ok)
err = tostring(err)
assert(err:find('lur.db.tx: foreign key check failed: rowid 2', 1, true), err)
db.tx(function() end)
",
    );
}

#[test]
fn tx_without_foreign_keys_leaves_nothing_behind_when_cancelled() {
    run_with_parent_and_child(
        r"
lur.async.race({
  function()
    db.tx(function(tx)
      tx.exec('INSERT INTO child VALUES (99)')
      lur.async.sleep(60000)
    end, { foreign_keys = false })
  end,
  function() lur.async.sleep(200) end,
})
assert_enforced()
assert(#db.query('SELECT * FROM child') == 1)
",
    );
}

#[test]
fn tx_without_foreign_keys_reports_a_transaction_sqlite_rolled_back() {
    run_with_parent_and_child(
        r"
local ok, err = pcall(db.tx, function(tx)
  assert(not pcall(tx.exec, 'INSERT OR ROLLBACK INTO parent VALUES (1)'))
  assert(not pcall(tx.exec, 'INSERT INTO child VALUES (99)'))
end, { foreign_keys = false })
assert(not ok)
err = tostring(err)
assert(err:find('rolled the transaction back', 1, true), err)
assert(#db.query('SELECT * FROM child') == 1)
assert_enforced()
",
    );
}

#[test]
fn tx_rejects_options_it_does_not_know() {
    run_with_parent_and_child(
        r#"
local function rejects(message, opts)
  local ran = false
  local ok, err = pcall(db.tx, function() ran = true end, opts)
  assert(not ok and not ran, 'must be rejected: ' .. message)
  assert(tostring(err):find(message, 1, true), tostring(err))
end
rejects('lur.db.tx: unknown option "foreign_key"', { foreign_key = false })
rejects('lur.db.tx: opts keys must be strings, got number', { false })
rejects('lur.db.tx: opts.foreign_keys must be boolean, got string', { foreign_keys = 'off' })
rejects('lur.db.tx: argument #2 must be table, got boolean', false)
db.tx(function() end, nil)
"#,
    );
}

// Outside a transaction, `foreign_keys` can still be set for the rest of one call.
#[test]
fn a_referenced_table_can_be_rebuilt_in_one_exec() {
    let dir = tempfile::tempdir().unwrap();
    let rt = db_runtime(dir.path().join("test.db"));
    rt.run(
        r"
local db = lur.db
db.exec('CREATE TABLE parent (id INTEGER PRIMARY KEY)')
db.exec('CREATE TABLE child (parent_id INTEGER REFERENCES parent (id))')
db.exec('INSERT INTO parent VALUES (1)')
db.exec('INSERT INTO child VALUES (1)')
db.exec([[
  PRAGMA foreign_keys = OFF;
  CREATE TABLE rebuilt (id INTEGER PRIMARY KEY, name TEXT);
  INSERT INTO rebuilt (id) SELECT id FROM parent;
  DROP TABLE parent;
  ALTER TABLE rebuilt RENAME TO parent;
]])
assert(#db.query('PRAGMA foreign_key_check') == 0)
assert(db.query('PRAGMA foreign_keys')[1].foreign_keys == 1, 'enforced again')
assert(db.query('SELECT name FROM parent WHERE id = 1')[1] ~= nil)
",
    )
    .expect("the table is rebuilt");
}

#[test]
fn connection_settings_and_temporary_objects_do_not_outlive_the_call() {
    let dir = tempfile::tempdir().unwrap();
    let rt = db_runtime(dir.path().join("test.db"));
    rt.run(
        r"
local db = lur.db
db.exec('CREATE TABLE t (x INTEGER)')
local function leave(run)
  run('CREATE TEMP TABLE scratch (x)')
  run('CREATE TEMP VIEW scratch_view AS SELECT 1')
  run('CREATE TABLE temp.qualified (x)')
  run('CREATE TEMP TRIGGER scratch_trigger AFTER INSERT ON main.t BEGIN SELECT 1; END')
  run('PRAGMA query_only = 1')
end
local function assert_clean(where)
  for _ = 1, 30 do
    local left = db.query('SELECT count(*) AS n FROM temp.sqlite_master')[1].n
    assert(left == 0, where .. ': temporary objects left: ' .. left)
    assert(db.query('PRAGMA query_only')[1].query_only == 0, where .. ': query_only left on')
    db.exec('INSERT INTO t VALUES (1)')
  end
end
db.tx(function(tx) leave(tx.exec) end)
assert_clean('tx')
pcall(db.tx, function(tx)
  leave(tx.exec)
  error('stop')
end)
assert_clean('failed tx')
db.exec('CREATE TEMP TABLE scratch (x)')
assert_clean('exec')
db.query('PRAGMA query_only = 1')
assert_clean('query')
",
    )
    .expect("each call starts from a clean connection");
}

/// A table `t`, statements that never end on their own, and `drop_after(ms, f)`, which
/// cancels `f` if it is still running after `ms`.
const CANCELLING: &str = r"
local db = lur.db
db.exec('CREATE TABLE t (x INTEGER)')
local numbers = 'WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM c) '
local endless_read = numbers .. 'SELECT count(*) FROM c'
local endless_write = numbers .. 'INSERT INTO t SELECT x FROM c WHERE x < 0'
local function drop_after(ms, f)
  lur.async.race({ f, function() lur.async.sleep(ms) end })
end
local function stored() return db.query('SELECT count(*) AS n FROM t')[1].n end
";

fn run_cancelling(script: &str) {
    let dir = tempfile::tempdir().unwrap();
    let rt = db_runtime(dir.path().join("test.db"));
    rt.run_with_timeout(&format!("{CANCELLING}\n{script}"), Duration::from_secs(60))
        .expect("script passes");
}

#[test]
fn cancelled_statements_give_their_connections_back() {
    run_cancelling(
        r"
for _ = 1, 6 do
  drop_after(20, function() db.exec(endless_read) end)
  drop_after(20, function() db.query(endless_read) end)
end
db.query('SELECT 1')
",
    );
}

#[test]
fn a_cancelled_write_is_stopped() {
    run_cancelling(
        r"
drop_after(20, function() db.exec(numbers .. 'INSERT INTO t SELECT x FROM c LIMIT 2000000') end)
db.exec('INSERT INTO t VALUES (0)')
assert(stored() == 1, 'only the later write is stored: ' .. stored())
",
    );
}

// Too short to be interrupted: it has to be refused when it commits.
#[test]
fn a_write_cancelled_while_waiting_for_the_lock_never_commits() {
    run_cancelling(
        r"
db.tx(function()
  drop_after(50, function() db.exec('INSERT INTO t VALUES (1)') end)
end)
lur.async.sleep(500)
assert(stored() == 0, 'the cancelled write was stored')
",
    );
}

// Short or endless, reading or writing: the outcome must not depend on how far it got.
#[test]
fn cancelling_a_statement_in_a_tx_rolls_it_back() {
    run_cancelling(
        r"
local statements = { 'INSERT INTO t VALUES (2)', endless_read, endless_write }
local afterwards = {
  function(tx) tx.exec('INSERT INTO t VALUES (3)') end,
  function() end,
}
-- A statement that answers on its first poll wins the race, so nothing was cancelled: retry.
local function cancel_in_tx(sql, after)
  while true do
    db.exec('DELETE FROM t')
    local cancelled
    local ok, err = pcall(db.tx, function(tx)
      tx.exec('INSERT INTO t VALUES (1)')
      cancelled = lur.async.race({
        function() tx.exec(sql) return false end,
        function() return true end,
      })
      after(tx)
    end)
    if cancelled then return ok, err end
  end
end
for i, sql in ipairs(statements) do
  for j, after in ipairs(afterwards) do
    local ok, err = cancel_in_tx(sql, after)
    local case = i .. '/' .. j .. ': '
    assert(not ok, case .. 'tx must raise')
    assert(tostring(err):find('a statement in it was cancelled', 1, true), case .. tostring(err))
    assert(stored() == 0, case .. 'nothing stored')
  end
end
db.tx(function(tx) tx.exec('INSERT INTO t VALUES (4)') end)
assert(stored() == 1, 'the database is usable afterwards')
",
    );
}

#[test]
fn a_cancelled_tx_frees_the_write_lock() {
    run_cancelling(
        r"
for _, work in ipairs({ endless_read, endless_write }) do
  drop_after(100, function()
    db.tx(function(tx)
      tx.exec('INSERT INTO t VALUES (1)')
      tx.exec(work)
    end)
  end)
  lur.kv.set('k', 'v')
end
assert(stored() == 0, 'nothing stored')
",
    );
}

#[test]
fn a_tx_failing_beside_a_running_statement_rolls_back() {
    run_cancelling(
        r"
local ok, err = pcall(db.tx, function(tx)
  tx.exec('INSERT INTO t VALUES (1)')
  lur.async.all({
    function() tx.query(endless_read) end,
    function() lur.async.sleep(20) error('stop') end,
  })
end)
assert(not ok and tostring(err):find('stop', 1, true), tostring(err))
lur.kv.set('k', 'v')
assert(stored() == 0, 'nothing stored')
",
    );
}

#[test]
fn a_timed_out_statement_frees_the_write_lock() {
    let dir = tempfile::tempdir().unwrap();
    let rt = db_runtime(dir.path().join("test.db"));
    rt.run("lur.db.exec('CREATE TABLE t (x INTEGER)')")
        .expect("table is created");
    let endless_write = "'WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM c) \
                         INSERT INTO t SELECT x FROM c WHERE x < 0'";
    for script in [
        format!("lur.db.exec({endless_write})"),
        format!("lur.db.tx(function(tx) tx.exec({endless_write}) end)"),
    ] {
        rt.run_with_timeout(&script, Duration::from_millis(300))
            .expect_err("the statement never ends");
        rt.run("lur.kv.set('k', 'v')")
            .expect("the write lock is free");
    }
}

/// `$0` is a numbered parameter that selects no argument; sqlx-sqlite panics on
/// it while binding, which kills the connection's worker thread.
#[test]
fn db_refuses_the_zero_numbered_parameter() {
    let dir = tempfile::tempdir().unwrap();
    let rt = db_runtime(dir.path().join("test.db"));
    rt.run(
        "lur.db.exec('CREATE TABLE t (x)')\n\
         for _, sql in {\n\
           'SELECT $0', 'SELECT $000', 'SELECT $0abc', 'SELECT 1 /* c */ + $0',\n\
           -- A TCL-style index runs to `)`, so the quote or comment marker in it opens nothing.\n\
           \"SELECT $1(--), $0\", \"SELECT $1('), $0 --'\", 'SELECT $1(\"), $0 --\"', 'SELECT $1([), $0 --]',\n\
           'SELECT $1(/*), $0 --*/',\n\
           -- A byte order mark where a token starts is white space.\n\
           'SELECT \\u{FEFF}$0', 'SELECT (\\u{FEFF}\\u{FEFF}$0)',\n\
         } do\n\
           for _, call in { lur.db.query, lur.db.exec } do\n\
             local ok, err = pcall(call, sql, 1)\n\
             assert(not ok and tostring(err):find('parameter $0', 1, true), sql .. ': ' .. tostring(err))\n\
           end\n\
         end\n\
         local ok, err = pcall(lur.db.tx, function(tx) tx.query('SELECT $0', 1) end)\n\
         assert(not ok and tostring(err):find('parameter $0', 1, true), tostring(err))\n\
         -- The connection still works.\n\
         assert(lur.db.query('SELECT $1 AS v', 7)[1].v == 7)",
    )
    .expect("$0 is refused with an error, not a panic");
}

#[test]
fn db_zero_parameter_check_ignores_literals_comments_and_identifiers() {
    let dir = tempfile::tempdir().unwrap();
    let rt = db_runtime(dir.path().join("test.db"));
    rt.run(
        "local function one(sql) return lur.db.query(sql)[1].v end\n\
         assert(one(\"SELECT '$0' AS v\") == '$0')\n\
         assert(one(\"SELECT 'it''s $0' AS v\") == \"it's $0\")\n\
         assert(one('SELECT 5 AS v, 1 AS \"a$0\"') == 5)\n\
         assert(one('SELECT 6 AS v -- $0') == 6)\n\
         assert(one('SELECT 7 AS v /* $0 */') == 7)\n\
         assert(one('SELECT a$0 AS v FROM (SELECT 8 AS a$0)') == 8)\n\
         assert(one('SELECT $1 AS v') == lur.null)\n\
         assert(one('SELECT $1($0) AS v') == lur.null)\n\
         assert(one('SELECT \\u{FEFF}$1($0) AS v') == lur.null)",
    )
    .expect("a $0 that is not a parameter is left alone");
}

#[test]
fn db_refuses_a_nul_byte_in_the_sql_text() {
    let dir = tempfile::tempdir().unwrap();
    let rt = db_runtime(dir.path().join("test.db"));
    rt.run(
        "for _, call in { lur.db.query, lur.db.exec } do\n\
           local ok, err = pcall(call, 'SELECT 1;\\0')\n\
           assert(not ok and tostring(err):find('NUL byte', 1, true), tostring(err))\n\
         end\n\
         local ok, err = pcall(lur.db.tx, function(tx) tx.query('SELECT 1;\\0') end)\n\
         assert(not ok and tostring(err):find('NUL byte', 1, true), tostring(err))\n\
         assert(lur.db.query('SELECT 1 AS v')[1].v == 1)",
    )
    .expect("a NUL byte is refused with an error, not a spinning worker");
}
