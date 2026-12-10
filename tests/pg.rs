use lur::runtime::{Runtime, RuntimeConfig};

/// The Postgres URL for tests: `LUR_TEST_PG_URL` or the docker-compose default.
fn pg_test_url() -> String {
    std::env::var("LUR_TEST_PG_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/postgres".to_string())
}

/// Postgres config, or `None` (skip) when unreachable locally; panics under CI,
/// which provisions the service. Clone one config to share `lur.state` across
/// runtimes — each call mints a fresh `Arc<StateStore>`.
fn pg_config() -> Option<RuntimeConfig> {
    let url = pg_test_url();
    let reachable = reachable(&url);
    if !reachable {
        assert!(
            std::env::var("CI").is_err(),
            "CI: Postgres at {url} is unreachable but CI must provision it"
        );
        eprintln!("skipping PG test: {url} unreachable (start it: docker compose up -d)");
        return None;
    }
    Some(RuntimeConfig {
        db_path: Some(std::path::PathBuf::from(url)),
        ..Default::default()
    })
}

/// A runtime pointed at Postgres, or `None` when the server is unreachable.
fn pg_runtime() -> Option<Runtime> {
    let config = pg_config()?;
    Some(Runtime::with_config(config).expect("runtime builds"))
}

/// TCP-connect to the URL's host:port with a short timeout.
fn reachable(url: &str) -> bool {
    use std::net::ToSocketAddrs;
    use std::time::Duration;
    let after_scheme = url.split("://").nth(1).unwrap_or("");
    let authority = after_scheme.split('/').next().unwrap_or("");
    let hostport = authority.rsplit('@').next().unwrap_or("");
    let (host, port) = match hostport.rsplit_once(':') {
        Some((h, p)) => (h, p.parse::<u16>().unwrap_or(5432)),
        None => (hostport, 5432),
    };
    let Ok(mut addrs) = (host, port).to_socket_addrs() else {
        return false;
    };
    addrs
        .any(|addr| std::net::TcpStream::connect_timeout(&addr, Duration::from_millis(500)).is_ok())
}

/// Locale-independent tail appended for SQLSTATE 40001, identical whether the
/// abort lands on a statement or COMMIT.
const SERIALIZATION_FAILURE_TAIL: &str = "serialization failure (SQLSTATE 40001): concurrent transaction conflict, retry the transaction";

/// Unique table name so parallel tests don't collide; caller drops it.
fn unique(prefix: &str) -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    format!("{prefix}_{}", N.fetch_add(1, Ordering::Relaxed))
}

#[test]
fn pg_exec_and_query_round_trip_with_type_mapping() {
    let Some(rt) = pg_runtime() else { return };
    let t = unique("pg_rt");
    rt.run(&format!(
        "lur.db.exec('DROP TABLE IF EXISTS {t}')\n\
         lur.db.exec('CREATE TABLE {t} (id BIGINT, r DOUBLE PRECISION, s TEXT, n TEXT)')\n\
         local w = lur.db.exec('INSERT INTO {t} VALUES ($1,$2,$3,$4)', 42, 3.5, 'hi', lur.null)\n\
         assert(w.rows_affected == 1, 'rows_affected')\n\
         assert(w.last_insert_id == 0, 'pg has no last_insert_id')\n\
         local rows = lur.db.query('SELECT id, r, s, n FROM {t} ORDER BY id')\n\
         assert(#rows == 1, 'one row')\n\
         assert(rows[1].id == 42, 'int8->integer')\n\
         assert(rows[1].r == 3.5, 'float8->number')\n\
         assert(rows[1].s == 'hi', 'text->string')\n\
         assert(rows[1].n == lur.null, 'null->lur.null')\n\
         lur.db.exec('DROP TABLE {t}')"
    ))
    .expect("pg exec/query round-trip");
}

#[test]
fn pg_noncore_column_errors_until_cast_to_text() {
    let Some(rt) = pg_runtime() else { return };
    let t = unique("pg_noncore");
    rt.run(&format!(
        "lur.db.exec('DROP TABLE IF EXISTS {t}')\n\
        lur.db.exec('CREATE TABLE {t} (j JSONB)')\n\
        lur.db.exec([[INSERT INTO {t} VALUES ('{{\"a\":1}}')]])"
    ))
    .expect("setup jsonb table");
    let err = rt
        .run(&format!("lur.db.query('SELECT j FROM {t}')"))
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("unsupported column type") && err.contains("::text"),
        "got: {err}"
    );
    rt.run(&format!(
        "local rows = lur.db.query('SELECT j::text AS j FROM {t}')\n\
         assert(rows[1].j:find('\"a\"'), 'jsonb text form')\n\
         lur.db.exec('DROP TABLE {t}')"
    ))
    .expect("cast-to-text read works");
}

#[test]
fn pg_tx_commits_and_rolls_back() {
    let Some(rt) = pg_runtime() else { return };
    let t = unique("pg_tx");
    rt.run(&format!(
        "lur.db.exec('DROP TABLE IF EXISTS {t}')\n\
         lur.db.exec('CREATE TABLE {t} (id BIGINT PRIMARY KEY, bal BIGINT)')\n\
         lur.db.exec('INSERT INTO {t} VALUES (1,100),(2,0)')\n\
         lur.db.tx(function(tx)\n\
           tx.exec('UPDATE {t} SET bal = bal - 50 WHERE id = 1')\n\
           tx.exec('UPDATE {t} SET bal = bal + 50 WHERE id = 2')\n\
         end)\n\
         assert(lur.db.query('SELECT bal FROM {t} WHERE id=1')[1].bal == 50, 'committed 1')\n\
         assert(lur.db.query('SELECT bal FROM {t} WHERE id=2')[1].bal == 50, 'committed 2')\n\
         local ok = pcall(function()\n\
           lur.db.tx(function(tx)\n\
             tx.exec('UPDATE {t} SET bal = 999 WHERE id = 1')\n\
             error('boom')\n\
           end)\n\
         end)\n\
         assert(not ok, 'tx raised')\n\
         assert(lur.db.query('SELECT bal FROM {t} WHERE id=1')[1].bal == 50, 'rolled back')\n\
         lur.db.exec('DROP TABLE {t}')"
    ))
    .expect("pg tx commit + rollback");
}

#[test]
fn pg_tx_refuses_the_foreign_keys_option() {
    let Some(rt) = pg_runtime() else { return };
    rt.run(
        r"
for _, value in ipairs({ true, false }) do
  local ran = false
  local ok, err = pcall(lur.db.tx, function() ran = true end, { foreign_keys = value })
  assert(not ok and not ran)
  err = tostring(err)
  assert(err:find('lur.db.tx: opts.foreign_keys is only supported on SQLite', 1, true), err)
end
lur.db.tx(function() end, {})
",
    )
    .expect("the option is refused");
}

#[test]
fn pg_exec_binds_each_call_with_its_own_types() {
    let Some(rt) = pg_runtime() else { return };
    let t = unique("pg_exec_types");
    rt.run(&format!(
        "lur.db.exec('DROP TABLE IF EXISTS {t}')\n\
         lur.db.exec('CREATE TABLE {t} (i BIGINT, f DOUBLE PRECISION)')\n\
         lur.db.tx(function(tx)\n\
           local sql = 'INSERT INTO {t} VALUES ($1, $2)'\n\
           tx.exec(sql, 1, 1.5)\n\
           tx.exec(sql, 1.5, 2)\n\
         end)\n\
         local rows = lur.db.query('SELECT i, f FROM {t} ORDER BY f')\n\
         assert(rows[1].i == 1 and rows[1].f == 1.5, 'first call')\n\
         assert(rows[2].i == 2, 'float into bigint is cast, got ' .. tostring(rows[2].i))\n\
         assert(rows[2].f == 2, 'integer into double is cast, got ' .. tostring(rows[2].f))\n\
         local ok = pcall(lur.db.tx, function(tx)\n\
           tx.exec('INSERT INTO {t} (i) VALUES ($1)', 1)\n\
           tx.exec('INSERT INTO {t} (i) VALUES ($1)', 'abcdefgh')\n\
         end)\n\
         assert(not ok, 'text into bigint must raise')\n\
         assert(#lur.db.query('SELECT i FROM {t}') == 2, 'nothing else stored')\n\
         lur.db.exec('DROP TABLE {t}')"
    ))
    .expect("each call binds its own types");
}

#[test]
fn pg_nil_is_sent_as_text_whatever_ran_before() {
    let Some(rt) = pg_runtime() else { return };
    let t = unique("pg_nil");
    rt.run(&format!(
        "lur.db.exec('DROP TABLE IF EXISTS {t}')\n\
         lur.db.exec('CREATE TABLE {t} (i BIGINT)')\n\
         for _ = 1, 3 do\n\
           lur.db.exec('INSERT INTO {t} VALUES ($1)', 1)\n\
           assert(not pcall(lur.db.exec, 'INSERT INTO {t} VALUES ($1)', lur.null), 'needs a cast')\n\
           lur.db.exec('INSERT INTO {t} VALUES ($1::bigint)', lur.null)\n\
         end\n\
         assert(#lur.db.query('SELECT i FROM {t}') == 6, 'integers and cast nulls')\n\
         lur.db.exec('DROP TABLE {t}')"
    ))
    .expect("nil binds the same way on every call");
}

#[test]
fn pg_query_binds_each_call_with_its_own_types() {
    let Some(rt) = pg_runtime() else { return };
    rt.run(
        "local function echo(q, v) return q('SELECT $1 AS v', v)[1].v end\n\
         lur.db.tx(function(tx)\n\
           assert(echo(tx.query, 1) == 1, 'tx integer')\n\
           assert(echo(tx.query, 'abcdefgh') == 'abcdefgh', 'tx string')\n\
           assert(echo(tx.query, 1.5) == 1.5, 'tx float')\n\
           local function len(v) return tx.query('SELECT octet_length($1) AS n', v)[1].n end\n\
           assert(len('abc') == 3, 'text')\n\
           assert(len('\\255\\254\\253\\252') == 4, 'bytea after text')\n\
           local function text(v) return tx.query('SELECT $1::text AS v', v)[1].v end\n\
           assert(text(7) == '7', 'integer as text')\n\
           assert(text(true) == 'true', 'boolean after integer')\n\
         end)\n\
         for _ = 1, 3 do\n\
           assert(echo(lur.db.query, 1) == 1, 'integer')\n\
           assert(echo(lur.db.query, 'abcdefgh') == 'abcdefgh', 'string')\n\
         end",
    )
    .expect("each query binds its own types");
}

/// Script SQL that matches one of `lur`'s own statements still gets its own types.
#[test]
fn pg_script_sql_matching_an_internal_statement_binds_its_own_types() {
    let Some(rt) = pg_runtime() else { return };
    // Sent as `text`, the one byte of `true` would name the key "\1".
    rt.run(
        "lur.kv.set('\\1', 'keep')\n\
         for _ = 1, 20 do lur.kv.delete('pg_internal_sql') end\n\
         for _ = 1, 20 do\n\
           local ok = pcall(lur.db.exec, 'DELETE FROM lur_kv WHERE key = $1', true)\n\
           assert(not ok, 'boolean compared with text must raise')\n\
         end\n\
         assert(lur.kv.get('\\1') == 'keep', 'the key survives')\n\
         lur.kv.delete('\\1')",
    )
    .expect("script statements do not share lur's cache entries");
}

/// The statement cache still works: one prepared statement per SQL and type set.
#[test]
fn pg_repeated_statement_is_prepared_once_per_type_set() {
    let Some(rt) = pg_runtime() else { return };
    rt.run(
        "lur.db.tx(function(tx)\n\
           for i = 1, 3 do tx.query('SELECT $1 AS prepared_once', i) end\n\
           tx.query('SELECT $1 AS prepared_once', 'x')\n\
           local n = tx.query([[SELECT count(*) AS n FROM pg_prepared_statements\n\
             WHERE statement LIKE 'SELECT $1 AS prepared_once%']])[1].n\n\
           assert(n == 2, 'one per type set, got ' .. n)\n\
         end)",
    )
    .expect("prepared statements are reused");
}

/// Postgres answers `COMMIT` of an aborted transaction with a silent rollback.
#[test]
fn pg_tx_raises_when_a_caught_error_aborted_it() {
    let Some(rt) = pg_runtime() else { return };
    let t = unique("pg_aborted");
    rt.run(&format!(
        "lur.db.exec('DROP TABLE IF EXISTS {t}')\n\
         lur.db.exec('CREATE TABLE {t} (x BIGINT)')\n\
         for _, method in ipairs({{ 'exec', 'query' }}) do\n\
           local ok, err = pcall(lur.db.tx, function(tx)\n\
             tx.exec('INSERT INTO {t} VALUES (1)')\n\
             assert(not pcall(tx[method], 'SELECT * FROM {t}_missing'))\n\
             assert(not pcall(tx.exec, 'SELECT 1'), 'refused while aborted')\n\
           end)\n\
           assert(not ok, method .. ': tx must raise')\n\
           assert(tostring(err):find('lur.db.tx: transaction was aborted by an earlier error and rolled back', 1, true), tostring(err))\n\
           assert(tostring(err):find('{t}_missing', 1, true), 'names the first failure: ' .. tostring(err))\n\
           assert(#lur.db.query('SELECT x FROM {t}') == 0, method .. ': rolled back')\n\
         end\n\
         lur.db.tx(function(tx) tx.exec('INSERT INTO {t} VALUES (2)') end)\n\
         assert(#lur.db.query('SELECT x FROM {t}') == 1, 'pool is usable afterwards')\n\
         lur.db.exec('DROP TABLE {t}')"
    ))
    .expect("an aborted transaction is reported");
}

#[test]
fn pg_transaction_statements_are_refused() {
    let Some(rt) = pg_runtime() else { return };
    let t = unique("pg_refused");
    rt.run(&format!(
        r#"
lur.db.exec('DROP TABLE IF EXISTS {t}')
lur.db.exec('CREATE TABLE {t} (x BIGINT)')
local statements = {{
  'BEGIN', 'begin isolation level serializable', 'START TRANSACTION', 'COMMIT', 'End', 'ABORT',
  'ROLLBACK', 'COMMIT AND CHAIN', "PREPARE TRANSACTION 'x'", "COMMIT PREPARED 'x'", ';COMMIT',
  '  -- note\n /* outer /* inner */ still outer */ commit',
}}
local function refused(run, sql)
  local ok, err = pcall(run, sql)
  assert(not ok, 'must fail: ' .. sql)
  err = tostring(err)
  assert(err:find('transaction statements are not allowed', 1, true), sql .. ': ' .. err)
end
for _, sql in ipairs(statements) do
  refused(lur.db.exec, sql)
  refused(lur.db.query, sql)
end
lur.db.tx(function(tx)
  tx.exec('INSERT INTO {t} VALUES (1)')
  for _, sql in ipairs(statements) do
    refused(tx.exec, sql)
    refused(tx.query, sql)
  end
  tx.exec('SAVEPOINT s')
  tx.exec('INSERT INTO {t} VALUES (2)')
  tx.exec('ROLLBACK WORK TO s')
  tx.exec('RELEASE s')
end)
assert(#lur.db.query('SELECT x FROM {t}') == 1, 'the transaction stayed open')
-- One call carries one statement, so only the first keyword needs a look.
local ok, err = pcall(lur.db.exec, 'SELECT 1; COMMIT')
assert(not ok and tostring(err):find('multiple commands', 1, true), tostring(err))
lur.db.exec('DROP TABLE {t}')
"#
    ))
    .expect("transaction statements are refused");
}

// A connection returns to the pool only after its reset, so many calls reach every one of
// them. The advisory lock key and the channel are unique to this test.
#[test]
fn pg_session_state_does_not_outlive_a_call() {
    let Some(rt) = pg_runtime() else { return };
    let t = unique("pg_session");
    rt.run(&format!(
        r#"
local db = lur.db
db.exec('DROP TABLE IF EXISTS {t}')
db.exec('CREATE TABLE {t} (x BIGINT)')
for _ = 1, 3 do
  db.exec("SET application_name = 'left_behind'")
  db.exec('SET search_path = pg_catalog')
  db.exec('SET default_transaction_read_only = on')
  db.query("SELECT set_config('statement_timeout', '1234ms', false)")
  db.exec('CREATE TEMPORARY TABLE {t}_temp (x INT)')
  db.query('SELECT pg_advisory_lock(7301450)::text')
  db.exec('LISTEN {t}_channel')
  db.exec('PREPARE {t}_plan AS SELECT 1')
  db.tx(function(tx) tx.exec("SET application_name = 'left_in_tx'") end)
end
local untouched = [[SELECT (
  current_setting('application_name') NOT LIKE 'left%'
  AND current_setting('search_path') <> 'pg_catalog'
  AND current_setting('statement_timeout') <> '1234ms'
  AND to_regclass('pg_temp.{t}_temp') IS NULL
  AND NOT EXISTS (SELECT FROM pg_listening_channels())
  AND NOT EXISTS (SELECT FROM pg_prepared_statements WHERE from_sql))::int AS ok]]
-- Each answer is about the connection that gives it.
for i = 1, 40 do
  assert(db.query(untouched)[1].ok == 1, 'call ' .. i)
  db.exec('INSERT INTO {t} VALUES (1)')
end
local held = [[SELECT count(*) AS n FROM pg_locks
  WHERE locktype = 'advisory' AND objid = 7301450]]
local waited = 0
while db.query(held)[1].n > 0 do
  assert(waited < 200, 'the advisory lock is released')
  waited = waited + 1
  lur.async.sleep(10)
end
db.exec('DROP TABLE {t}')
"#
    ))
    .expect("a call leaves no session state");
}

#[test]
fn pg_session_state_lasts_within_a_tx() {
    let Some(rt) = pg_runtime() else { return };
    let t = unique("pg_tx_session");
    rt.run(&format!(
        r"
lur.db.tx(function(tx)
  tx.exec('CREATE TEMPORARY TABLE {t} (x BIGINT)')
  tx.exec('INSERT INTO {t} VALUES (1)')
  tx.exec('PREPARE {t}_plan AS SELECT 2')
  assert(#tx.query('SELECT x FROM {t}') == 1)
  tx.exec('EXECUTE {t}_plan')
end)
"
    ))
    .expect("one transaction keeps its session");
}

#[test]
fn pg_reset_keeps_the_settings_from_the_url() {
    let Some(config) = pg_config() else { return };
    let url = pg_test_url();
    let separator = if url.contains('?') { '&' } else { '?' };
    let url = format!("{url}{separator}application_name=from_url&options[work_mem]=7MB");
    let rt = Runtime::with_config(RuntimeConfig {
        db_path: Some(url.into()),
        ..config
    })
    .expect("runtime builds");
    rt.run(
        r#"
for _ = 1, 30 do
  lur.db.exec("SET application_name = 'changed'")
  lur.db.exec("SET work_mem = '9MB'")
  local row = lur.db.query([[SELECT current_setting('application_name') AS app,
    current_setting('work_mem') AS mem, current_setting('TimeZone') AS zone]])[1]
  assert(row.app == 'from_url', row.app)
  assert(row.mem == '7MB', row.mem)
  assert(row.zone == 'UTC', row.zone)
end
"#,
    )
    .expect("startup settings survive the reset");
}

/// Lua: `drop_after(ms, f)` cancels `f` once `ms` have passed.
const DROP_AFTER: &str = "local function drop_after(ms, f) \
     lur.async.race({ f, function() lur.async.sleep(ms) end }) end\n";

// More dropped calls than the pool holds, each on a statement far longer than the test.
#[test]
fn pg_a_dropped_call_frees_its_connection_and_stops_its_statement() {
    let Some(rt) = pg_runtime() else { return };
    let t = unique("pg_dropped");
    rt.run(&format!(
        r"{DROP_AFTER}
local db = lur.db
db.exec('DROP TABLE IF EXISTS {t}')
db.exec('CREATE TABLE {t} (x BIGINT)')
drop_after(100, function() db.exec('INSERT INTO {t} SELECT 1 FROM pg_sleep(60)') end)
for _ = 1, 12 do
  drop_after(100, function() db.query('SELECT pg_sleep(60)::text /* {t} */') end)
end
local running = [[SELECT count(*) AS n FROM pg_stat_activity
  WHERE state = 'active' AND query LIKE '%{t}%' AND pid <> pg_backend_pid()]]
local waited = 0
while db.query(running)[1].n > 0 do
  assert(waited < 500, 'the server stops the statements')
  waited = waited + 1
  lur.async.sleep(10)
end
assert(db.query('SELECT count(*) AS n FROM {t}')[1].n == 0, 'the write was stopped')
db.exec('DROP TABLE {t}')
"
    ))
    .expect("a dropped call is cleaned up");
}

#[test]
fn pg_cancelling_a_statement_rolls_its_tx_back() {
    let Some(rt) = pg_runtime() else { return };
    let t = unique("pg_tx_cancel");
    rt.run(&format!(
        r"{DROP_AFTER}
local db = lur.db
db.exec('DROP TABLE IF EXISTS {t}')
db.exec('CREATE TABLE {t} (x BIGINT)')
local why = 'transaction rolled back because a statement in it was cancelled'
local function refused(ok, err) assert(not ok and tostring(err):find(why, 1, true), tostring(err)) end
refused(pcall(db.tx, function(tx)
  tx.exec('INSERT INTO {t} VALUES (1)')
  drop_after(100, function() tx.exec('INSERT INTO {t} SELECT 2 FROM pg_sleep(10)') end)
  refused(pcall(tx.exec, 'INSERT INTO {t} VALUES (3)'))
  refused(pcall(tx.query, 'SELECT 1 AS n'))
end))
refused(pcall(db.tx, function(tx)
  tx.exec('INSERT INTO {t} VALUES (4)')
  drop_after(100, function() tx.query('SELECT pg_sleep(10)::text') end)
end))
assert(db.query('SELECT count(*) AS n FROM {t}')[1].n == 0, 'nothing is kept')
db.exec('DROP TABLE {t}')
"
    ))
    .expect("a cancelled statement ends its transaction");
}

#[test]
fn pg_the_server_watches_for_a_vanished_client() {
    let Some(config) = pg_config() else { return };
    let url = pg_test_url();
    let separator = if url.contains('?') { '&' } else { '?' };
    // `lur`'s interval wins over the URL's.
    let url = format!("{url}{separator}options[client_connection_check_interval]=0");
    let rt = Runtime::with_config(RuntimeConfig {
        db_path: Some(url.into()),
        ..config
    })
    .expect("runtime builds");
    rt.run(
        r#"
for call = 1, 30 do
  local row = lur.db.query("SELECT current_setting('client_connection_check_interval') AS v")[1]
  assert(row.v == '100ms', call .. ': ' .. row.v)
  lur.db.exec('SET client_connection_check_interval = 0')
end
"#,
    )
    .expect("every call starts watched");
}

#[test]
fn pg_tx_isolation_cannot_be_lowered() {
    let Some(rt) = pg_runtime() else { return };
    rt.run(
        r#"
local attempts = {
  { 'SET TRANSACTION ISOLATION LEVEL READ COMMITTED' },
  { "SET transaction_isolation = 'read committed'" },
  { 'SET LOCAL "transaction_isolation" = \'repeatable read\'' },
  { "SELECT set_config('transaction_isolation', 'read committed', true)" },
  { 'SAVEPOINT s', 'SET TRANSACTION ISOLATION LEVEL READ COMMITTED' },
  { 'SAVEPOINT s', 'RELEASE s', 'SET TRANSACTION ISOLATION LEVEL READ COMMITTED' },
}
for i, statements in ipairs(attempts) do
  local ok, err = pcall(lur.db.tx, function(tx)
    for _, sql in ipairs(statements) do tx.exec(sql) end
  end)
  assert(not ok, i .. ': must be refused')
  assert(tostring(err):find('SET TRANSACTION ISOLATION LEVEL must', 1, true), i .. ': ' .. tostring(err))
end
lur.db.tx(function(tx)
  local level = tx.query("SELECT current_setting('transaction_isolation') AS v")[1].v
  assert(level == 'serializable', level)
end)
"#,
    )
    .expect("db.tx stays serializable");
}

/// A retry loop matching the stable 40001 message must still see it.
#[test]
fn pg_tx_keeps_the_40001_message_when_the_callback_caught_it() {
    let Some(rt) = pg_runtime() else { return };
    let err = rt
        .run(
            "lur.db.tx(function(tx)\n\
               pcall(tx.exec, [[DO $$ BEGIN RAISE SQLSTATE '40001'; END $$]])\n\
               pcall(tx.exec, 'not valid sql')\n\
             end)",
        )
        .unwrap_err()
        .to_string();
    assert!(err.contains(SERIALIZATION_FAILURE_TAIL), "{err}");
}

/// The same when a later statement, not the commit, is what raises.
#[test]
fn pg_statement_in_an_aborted_tx_names_the_cause() {
    let Some(rt) = pg_runtime() else { return };
    for run in ["tx.exec", "tx.query"] {
        let err = rt
            .run(&format!(
                "lur.db.tx(function(tx)\n\
                   pcall(tx.exec, [[DO $$ BEGIN RAISE SQLSTATE '40001'; END $$]])\n\
                   pcall(tx.exec, 'SELECT 1')\n\
                   {run}('SELECT 1')\n\
                 end)"
            ))
            .unwrap_err()
            .to_string();
        assert!(err.contains(SERIALIZATION_FAILURE_TAIL), "{run}: {err}");
    }
}

#[test]
fn pg_tx_commits_when_a_savepoint_recovered_from_an_error() {
    let Some(rt) = pg_runtime() else { return };
    let t = unique("pg_savepoint");
    rt.run(&format!(
        "lur.db.exec('DROP TABLE IF EXISTS {t}')\n\
         lur.db.exec('CREATE TABLE {t} (x BIGINT)')\n\
         lur.db.tx(function(tx)\n\
           tx.exec('INSERT INTO {t} VALUES (1)')\n\
           tx.exec('SAVEPOINT s')\n\
           assert(not pcall(tx.exec, 'INSERT INTO {t}_missing VALUES (1)'))\n\
           tx.exec('ROLLBACK TO SAVEPOINT s')\n\
         end)\n\
         assert(#lur.db.query('SELECT x FROM {t}') == 1, 'committed')\n\
         local _, err = pcall(lur.db.tx, function(tx)\n\
           tx.exec('SAVEPOINT s')\n\
           pcall(tx.exec, 'SELECT * FROM {t}_recovered')\n\
           tx.exec('ROLLBACK TO SAVEPOINT s')\n\
           pcall(tx.exec, 'SELECT * FROM {t}_fatal')\n\
         end)\n\
         assert(tostring(err):find('{t}_fatal', 1, true), 'names the later failure: ' .. tostring(err))\n\
         lur.db.exec('DROP TABLE {t}')"
    ))
    .expect("a recovered transaction commits");
}

#[test]
fn pg_kv_set_get_delete_add_cas() {
    let Some(rt) = pg_runtime() else { return };
    let k = unique("pgkv");
    rt.run(&format!(
        "assert(lur.kv.get('{k}') == nil, 'miss is nil')\n\
         lur.kv.set('{k}', 'v1')\n\
         assert(lur.kv.get('{k}') == 'v1', 'get after set')\n\
         lur.kv.set('{k}', 'v2')\n\
         assert(lur.kv.get('{k}') == 'v2', 'overwrite')\n\
         assert(lur.kv.add('{k}', 'nope') == false, 'add on existing = false')\n\
         assert(lur.kv.cas('{k}', 'wrong', 'v3') == false, 'cas mismatch = false')\n\
         assert(lur.kv.cas('{k}', 'v2', 'v3') == true, 'cas match = true')\n\
         assert(lur.kv.get('{k}') == 'v3', 'cas applied')\n\
         lur.kv.delete('{k}')\n\
         assert(lur.kv.get('{k}') == nil, 'gone after delete')\n\
         assert(lur.kv.add('{k}', 'fresh') == true, 'add on absent = true')\n\
         lur.kv.delete('{k}')"
    ))
    .expect("pg kv set/get/delete/add/cas");
}

#[test]
fn pg_kv_update_read_modify_write() {
    let Some(rt) = pg_runtime() else { return };
    let k = unique("pgupd");
    rt.run(&format!(
        "lur.kv.set('{k}', 'a')\n\
         local out = lur.kv.update('{k}', function(cur)\n\
           assert(cur == 'a', 'sees current')\n\
           return cur .. 'b'\n\
         end)\n\
         assert(out == 'ab', 'returns new')\n\
         assert(lur.kv.get('{k}') == 'ab', 'persisted')\n\
         lur.kv.update('{k}', function(_) return nil end)\n\
         assert(lur.kv.get('{k}') == nil, 'nil deletes')\n\
         local seen\n\
         lur.kv.update('{k}', function(cur) seen = cur; return 'fresh' end)\n\
         assert(seen == nil, 'absent key sees nil')\n\
         assert(lur.kv.get('{k}') == 'fresh', 'created')\n\
         lur.kv.delete('{k}')"
    ))
    .expect("pg kv.update RMW");
}

#[test]
fn pg_kv_update_writes_bytes_that_cas_can_match() {
    let Some(rt) = pg_runtime() else { return };
    let k = unique("pgupdcas");
    rt.run(&format!(
        "lur.kv.set('{k}', 'x')\n\
         lur.kv.update('{k}', function(_) return 'y' end)\n\
         assert(lur.kv.cas('{k}', 'y', 'z') == true, 'update value matches cas')\n\
         lur.kv.delete('{k}')"
    ))
    .expect("pg kv.update writes cas-comparable bytes");
}

#[test]
fn pg_kv_incr_decr_and_integer_guard() {
    let Some(rt) = pg_runtime() else { return };
    let c = unique("pgctr");
    let s = unique("pgstr");
    rt.run(&format!(
        "assert(lur.kv.incr('{c}') == 1, 'first incr = 1')\n\
         assert(lur.kv.incr('{c}', 5) == 6, 'incr by 5')\n\
         assert(lur.kv.decr('{c}', 2) == 4, 'decr by 2')\n\
         assert(lur.kv.get('{c}') == '4', 'counter reads as decimal string')\n\
         lur.kv.set('{s}', 'not-a-number')\n\
         local ok, err = pcall(function() lur.kv.incr('{s}') end)\n\
         assert(not ok and tostring(err):find('not an integer'), 'incr on non-int errors')\n\
         lur.kv.delete('{c}'); lur.kv.delete('{s}')"
    ))
    .expect("pg kv incr/decr + integer guard");
}

#[test]
fn pg_kv_incr_past_the_ends_of_the_range_is_refused() {
    let Some(rt) = pg_runtime() else { return };
    let hi = unique("pgmax");
    let lo = unique("pgmin");
    let big = unique("pgbig");
    let expired = unique("pgexp");
    rt.run(&format!(
        "local function seed(key, num)\n\
           lur.kv.delete(key)\n\
           lur.db.exec('INSERT INTO lur_kv (key, kind, num) VALUES ($1, 1, ' .. num .. ')', key)\n\
         end\n\
         local function assert_refused(fn, voice, key)\n\
           local ok, err = pcall(fn)\n\
           assert(not ok, 'the call should have raised')\n\
           err = tostring(err)\n\
           assert(err:find(voice, 1, true), 'voiced as ' .. voice .. ': ' .. err)\n\
           assert(err:find('\"' .. key .. '\"', 1, true), 'names the key: ' .. err)\n\
           assert(err:find('would overflow', 1, true), 'says it would overflow: ' .. err)\n\
         end\n\
         seed('{hi}', '9223372036854775806')\n\
         lur.kv.incr('{hi}', 1)\n\
         assert(lur.kv.get('{hi}') == '9223372036854775807', 'reaches the largest integer')\n\
         assert_refused(function() return lur.kv.incr('{hi}', 1) end, 'lur.kv.incr', '{hi}')\n\
         assert(lur.kv.get('{hi}') == '9223372036854775807', 'value unchanged')\n\
         lur.kv.incr('{hi}', -1)\n\
         assert(lur.kv.get('{hi}') == '9223372036854775806', 'steps back from the end')\n\
         seed('{lo}', '-9223372036854775807')\n\
         lur.kv.decr('{lo}', 1)\n\
         assert(lur.kv.get('{lo}') == '-9223372036854775808', 'reaches the smallest integer')\n\
         assert_refused(function() return lur.kv.decr('{lo}', 1) end, 'lur.kv.decr', '{lo}')\n\
         assert(lur.kv.get('{lo}') == '-9223372036854775808', 'value unchanged')\n\
         lur.kv.delete('{big}')\n\
         lur.kv.incr('{big}', 2000)\n\
         assert_refused(function() return lur.kv.incr('{big}', 2^63 - 1024) end, 'lur.kv.incr', '{big}')\n\
         assert(lur.kv.get('{big}') == '2000', 'small counter unchanged by a large step')\n\
         lur.kv.delete('{expired}')\n\
         lur.db.exec('INSERT INTO lur_kv (key, kind, num, expires_at) VALUES ($1, 1, 9223372036854775807, 1)', '{expired}')\n\
         assert(lur.kv.incr('{expired}', 5) == 5, 'an expired counter at the end restarts')\n\
         lur.kv.delete('{hi}'); lur.kv.delete('{lo}'); lur.kv.delete('{big}'); lur.kv.delete('{expired}')"
    ))
    .expect("pg kv incr refuses to overflow");
}

#[test]
fn pg_kv_incr_on_a_malformed_counter_row_writes_nothing() {
    let Some(rt) = pg_runtime() else { return };
    let k = unique("pgnull");
    rt.run(&format!(
        "lur.kv.delete('{k}')\n\
         lur.db.exec('INSERT INTO lur_kv (key, kind) VALUES ($1, 1)', '{k}')\n\
         local ok, err = pcall(function() return lur.kv.incr('{k}', 1, {{ ttl_ms = 60000 }}) end)\n\
         assert(not ok, 'a counter row without a number is refused')\n\
         assert(tostring(err):find('not an integer', 1, true), tostring(err))\n\
         local ms, exists = lur.kv.ttl('{k}')\n\
         assert(ms == nil and exists == true, 'the refused call wrote no expiry')\n\
         lur.kv.delete('{k}')"
    ))
    .expect("pg kv incr refuses a malformed row before writing");
}

#[test]
fn pg_kv_ttl_set_add_and_ttl_report() {
    let Some(rt) = pg_runtime() else { return };
    let k = unique("pgttl");
    let p = unique("pgperm");
    rt.run(&format!(
        "lur.kv.set('{k}', 'v', {{ ttl_ms = 1000 }})\n\
         assert(lur.kv.get('{k}') == 'v', 'live before expiry')\n\
         local ms, exists = lur.kv.ttl('{k}')\n\
         assert(exists == true and ms > 0 and ms <= 1000, 'remaining')\n\
         assert(lur.kv.add('{k}', 'x') == false, 'live key blocks add')\n\
         lur.async.sleep(1300)\n\
         assert(lur.kv.get('{k}') == nil, 'gone after expiry')\n\
         ms, exists = lur.kv.ttl('{k}')\n\
         assert(ms == nil and exists == false, 'expired reads as absent')\n\
         assert(lur.kv.add('{k}', 'y', {{ ttl_ms = 5000 }}) == true, 'add over expired')\n\
         lur.kv.set('{k}', 'z')\n\
         ms, exists = lur.kv.ttl('{k}')\n\
         assert(ms == nil and exists == true, 'plain set clears the expiry')\n\
         lur.kv.set('{p}', 'v')\n\
         assert(lur.kv.expire('{p}', 5000) == true)\n\
         assert(lur.kv.ttl('{p}') > 0)\n\
         assert(lur.kv.expire('nope-{p}', 5000) == false)\n\
         lur.kv.delete('{k}'); lur.kv.delete('{p}')"
    ))
    .expect("pg kv ttl on set/add/expire");
}

#[test]
fn pg_kv_incr_ttl_fixed_window_renew_and_heal() {
    let Some(rt) = pg_runtime() else { return };
    let w = unique("pgwin");
    let r = unique("pgren");
    let h = unique("pgheal");
    rt.run(&format!(
        "assert(lur.kv.incr('{w}', 1, {{ ttl_ms = 1500 }}) == 1)\n\
         lur.async.sleep(600)\n\
         assert(lur.kv.incr('{w}', 1, {{ ttl_ms = 1500 }}) == 2, 'window not extended')\n\
         lur.async.sleep(1100)\n\
         assert(lur.kv.incr('{w}', 1, {{ ttl_ms = 1500 }}) == 1, 'window elapsed, restarts')\n\
         local o = {{ ttl_ms = 1000, renew_ttl = true }}\n\
         assert(lur.kv.incr('{r}', 1, o) == 1)\n\
         lur.async.sleep(500)\n\
         assert(lur.kv.incr('{r}', 1, o) == 2)\n\
         lur.async.sleep(500)\n\
         assert(lur.kv.incr('{r}', 1, o) == 3, 'renewed')\n\
         assert(lur.kv.incr('{h}') == 1)\n\
         assert(lur.kv.incr('{h}', 1, {{ ttl_ms = 5000 }}) == 2, 'value carries over')\n\
         assert(lur.kv.ttl('{h}') > 0, 'expiry healed in')\n\
         lur.kv.set('{h}', 'text', {{ ttl_ms = 100 }})\n\
         lur.async.sleep(250)\n\
         assert(lur.kv.incr('{h}', 5, {{ ttl_ms = 5000 }}) == 5, 'expired text restarts')\n\
         lur.kv.delete('{w}'); lur.kv.delete('{r}'); lur.kv.delete('{h}')"
    ))
    .expect("pg kv incr ttl");
}

#[test]
fn pg_kv_cas_and_update_keep_or_replace_the_expiry() {
    let Some(rt) = pg_runtime() else { return };
    let k = unique("pgcasttl");
    let e = unique("pgexp");
    rt.run(&format!(
        "lur.kv.set('{k}', 'a', {{ ttl_ms = 5000 }})\n\
         assert(lur.kv.cas('{k}', 'a', 'b') == true)\n\
         assert(lur.kv.ttl('{k}') <= 5000, 'cas keeps it')\n\
         lur.kv.update('{k}', function(cur) return cur .. 'c' end)\n\
         assert(lur.kv.get('{k}') == 'bc' and lur.kv.ttl('{k}') <= 5000, 'update keeps it')\n\
         lur.kv.update('{k}', function(cur) return cur end, {{ ttl_ms = 60000 }})\n\
         assert(lur.kv.ttl('{k}') > 5000, 'update with ttl_ms replaces it')\n\
         lur.kv.set('{e}', 'old', {{ ttl_ms = 100 }})\n\
         lur.async.sleep(250)\n\
         assert(lur.kv.cas('{e}', 'old', 'x') == false, 'expired cannot match')\n\
         assert(lur.kv.cas('{e}', nil, 'fresh') == true, 'nil matches expired')\n\
         lur.kv.delete('{k}'); lur.kv.delete('{e}')"
    ))
    .expect("pg kv cas/update expiry");
}

#[test]
fn pg_kv_table_from_before_ttls_is_upgraded() {
    let Some(config) = pg_config() else { return };
    let url = config
        .db_path
        .as_ref()
        .unwrap()
        .to_string_lossy()
        .into_owned();
    let schema = unique("lurmig");
    // A private schema, so dropping `lur_kv` can't disturb parallel tests.
    let admin = Runtime::with_config(config).expect("runtime builds");
    admin
        .run(&format!("lur.db.exec('CREATE SCHEMA {schema}')"))
        .expect("schema");
    let scoped = |url: &str| {
        let sep = if url.contains('?') { '&' } else { '?' };
        Runtime::with_config(RuntimeConfig {
            db_path: Some(std::path::PathBuf::from(format!(
                "{url}{sep}options=-csearch_path%3D{schema}"
            ))),
            ..Default::default()
        })
        .expect("runtime builds")
    };
    scoped(&url)
        .run(
            "lur.db.exec('DROP TABLE lur_kv')\n\
             lur.db.exec('CREATE TABLE lur_kv (key TEXT PRIMARY KEY, kind SMALLINT NOT NULL, bytes BYTEA, num BIGINT)')\n\
             lur.db.exec(\"INSERT INTO lur_kv (key, kind, bytes) VALUES ('old', 0, 'kept')\")",
        )
        .expect("old shape");
    let upgraded = scoped(&url).run(
        "assert(lur.kv.get('old') == 'kept', 'rows survive')\n\
         local _, exists = lur.kv.ttl('old')\n\
         assert(exists == true)\n\
         lur.kv.set('new', 'v', { ttl_ms = 5000 })\n\
         assert(lur.kv.ttl('new') > 0)",
    );
    admin
        .run(&format!("lur.db.exec('DROP SCHEMA {schema} CASCADE')"))
        .expect("cleanup");
    upgraded.expect("upgraded in place");
}

#[test]
fn pg_serializable_tx_conflict_is_fallible_and_catchable() {
    let Some(seed) = pg_runtime() else { return };
    let t = unique("pgssi");
    seed.run(&format!(
        "lur.db.exec('DROP TABLE IF EXISTS {t}')\n\
         lur.db.exec('CREATE TABLE {t} (id INT PRIMARY KEY, v INT)')\n\
         lur.db.exec('INSERT INTO {t} VALUES (1,0),(2,0)')"
    ))
    .expect("seed");

    let spawn = |read_id: i64, write_id: i64, table: String| {
        std::thread::spawn(move || {
            let rt = pg_runtime().expect("worker runtime");
            for _ in 0..40 {
                // A 40001 abort is caught by pcall, so rt.run must always succeed.
                rt.run(&format!(
                    "return pcall(function()\n\
                       lur.db.tx(function(tx)\n\
                         local o = tx.query('SELECT v FROM {table} WHERE id = {read_id}')[1].v\n\
                         tx.exec('UPDATE {table} SET v = ' .. (o + 1) .. ' WHERE id = {write_id}')\n\
                       end)\n\
                     end)"
                ))
                .expect("script with its own pcall never propagates a fatal error");
            }
        })
    };
    let h1 = spawn(2, 1, t.clone());
    let h2 = spawn(1, 2, t.clone());
    h1.join().unwrap();
    h2.join().unwrap();

    // Data intact after the conflict storm.
    seed.run(&format!(
        "assert(#lur.db.query('SELECT id FROM {t}') == 2, 'table intact')\n\
         lur.db.exec('DROP TABLE {t}')"
    ))
    .expect("healthy after concurrent serializable conflicts");
}

/// Deterministic write-skew: unlike the stress test above, proves an abort
/// actually fires. A `lur.state` barrier (outside the SERIALIZABLE read/write
/// set) holds both txs between SELECT and UPDATE so SSI must see the cycle.
/// The abort lands on COMMIT or UPDATE ~50/50, so match only the 40001 tail.
#[test]
fn pg_ssi_write_skew_aborts_one_side_with_stable_40001_message() {
    let Some(config) = pg_config() else { return };
    let seed = Runtime::with_config(config.clone()).expect("runtime builds");

    let t = unique("pgwriteskew");
    let barrier = unique("pgwriteskew_arrived");
    let out1 = unique("pgwriteskew_out1");
    let out2 = unique("pgwriteskew_out2");

    seed.run(&format!(
        "lur.db.exec('DROP TABLE IF EXISTS {t}')\n\
         lur.db.exec('CREATE TABLE {t} (id INT PRIMARY KEY, v INT)')\n\
         lur.db.exec('INSERT INTO {t} VALUES (1,0),(2,0)')"
    ))
    .expect("seed");

    // Read the other row, rendezvous, write own row: both reads precede either write.
    let spawn = |read_id: i64, write_id: i64, table: String, barrier: String, out_key: String| {
        let cfg = config.clone();
        std::thread::spawn(move || {
            let rt = Runtime::with_config(cfg).expect("runtime builds");
            rt.run(&format!(
                "local ok, err = pcall(function()\n\
                   lur.db.tx(function(tx)\n\
                     local cur = tx.query('SELECT v FROM {table} WHERE id = {read_id}')[1].v\n\
                     lur.state.incr('{barrier}')\n\
                     local deadline = lur.time.monotonic_ms() + 10000\n\
                     while tonumber(lur.state.get('{barrier}')) < 2 do\n\
                       if lur.time.monotonic_ms() > deadline then error('barrier timeout') end\n\
                       lur.async.sleep(2)\n\
                     end\n\
                     tx.exec('UPDATE {table} SET v = ' .. (cur + 1) .. ' WHERE id = {write_id}')\n\
                   end)\n\
                 end)\n\
                 lur.kv.set('{out_key}', ok and 'ok' or tostring(err))"
            ))
            .expect("script never propagates: outcome is stashed via lur.kv, not pcall's return");
        })
    };
    let h1 = spawn(2, 1, t.clone(), barrier.clone(), out1.clone());
    let h2 = spawn(1, 2, t.clone(), barrier.clone(), out2.clone());
    h1.join().unwrap();
    h2.join().unwrap();

    seed.run(&format!(
        "local o1 = lur.kv.get('{out1}')\n\
         local o2 = lur.kv.get('{out2}')\n\
         local ok_count = (o1 == 'ok' and 1 or 0) + (o2 == 'ok' and 1 or 0)\n\
         assert(ok_count == 1, 'exactly one side must succeed, got o1=' .. tostring(o1) .. ' o2=' .. tostring(o2))\n\
         local failure = (o1 == 'ok') and o2 or o1\n\
         assert(failure ~= 'ok' and failure ~= nil, 'the other side must have failed')\n\
         assert(\n\
           failure:find('{SERIALIZATION_FAILURE_TAIL}', 1, true),\n\
           'failure must carry the stable 40001 tail, got: ' .. failure\n\
         )\n\
         assert(#lur.db.query('SELECT id FROM {t}') == 2, 'table intact after the aborted side')\n\
         lur.kv.delete('{out1}')\n\
         lur.kv.delete('{out2}')\n\
         lur.db.exec('DROP TABLE {t}')"
    ))
    .expect("exactly one write-skew side aborts with the stable 40001 message");
}

/// A non-40001 error (PK violation, 23505) keeps the driver's text and is not
/// voiced as a serialization failure.
#[test]
fn pg_tx_non_serialization_error_keeps_driver_text() {
    let Some(rt) = pg_runtime() else { return };
    let t = unique("pg_negerr");
    rt.run(&format!(
        "lur.db.exec('DROP TABLE IF EXISTS {t}')\n\
         lur.db.exec('CREATE TABLE {t} (id INT PRIMARY KEY)')\n\
         lur.db.exec('INSERT INTO {t} VALUES (1)')"
    ))
    .expect("seed");

    let err = rt
        .run(&format!(
            "lur.db.tx(function(tx)\n\
               tx.exec('INSERT INTO {t} VALUES (1)')\n\
             end)"
        ))
        .unwrap_err()
        .to_string();
    assert!(
        !err.contains(SERIALIZATION_FAILURE_TAIL),
        "a non-40001 error must not be voiced as a serialization failure: {err}"
    );
    // Assert shape only: driver wording varies with `lc_messages`.
    let (_, driver_text) = err
        .split_once("lur.db.tx exec: ")
        .unwrap_or_else(|| panic!("must keep the site's context prefix: {err}"));
    assert!(
        !driver_text.trim().is_empty(),
        "must pass the driver's own text through after the prefix: {err}"
    );

    rt.run(&format!("lur.db.exec('DROP TABLE {t}')"))
        .expect("cleanup");
}
