//! What `lur.db` refuses on a `SQLite` database, and what keeps working next to it.

use std::path::Path;

use lur::runtime::{Runtime, RuntimeConfig};
use sqlx::sqlite::SqliteConnectOptions;
use sqlx::{ConnectOptions, Connection};

/// `fails` requires a catchable storage error naming `reason`; `refused` requires
/// the refusal of a restricted statement.
const HELPERS: &str = r"
local function fails(reason, run, sql, ...)
  local ok, err = pcall(run, sql, ...)
  assert(not ok, 'must fail: ' .. sql)
  err = tostring(err)
  assert(err:find('lur.db.', 1, true), 'not a storage error: ' .. err)
  assert(err:find(reason, 1, true), sql .. ' failed for another reason: ' .. err)
end

local function refused(run, sql, ...)
  fails('authoriz', run, sql, ...)
end
";

/// Run `script` against `<dir>/main.db`, with `dir` and the helpers in scope.
/// `dir` is also the working directory, so relative file names stay inside it.
fn run_in(dir: &Path, script: &str) {
    // The working directory is process-global; nextest runs each test in its own process.
    std::env::set_current_dir(dir).expect("chdir");
    let rt = Runtime::with_config(RuntimeConfig {
        db_path: Some(dir.join("main.db")),
        ..Default::default()
    })
    .expect("runtime builds");
    let source = format!("local dir = [[{}]]\n{HELPERS}\n{script}", dir.display());
    rt.run(&source).expect("script passes");
}

/// Create `<dir>/main.db` with `schema` through a connection lur does not manage.
fn prepare_database(dir: &Path, schema: &'static str) {
    let options = SqliteConnectOptions::new()
        .filename(dir.join("main.db"))
        .create_if_missing(true);
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("tokio runtime")
        .block_on(async {
            let mut conn = options.connect().await.expect("open");
            sqlx::raw_sql(schema)
                .execute(&mut conn)
                .await
                .expect("create schema");
            conn.close().await.expect("close");
        });
}

fn assert_absent(dir: &Path, name: &str) {
    assert!(!dir.join(name).exists(), "{name} must not be created");
}

#[test]
fn attach_is_refused_in_every_form() {
    let dir = tempfile::tempdir().unwrap();
    run_in(
        dir.path(),
        r#"
local other = dir .. '/other.db'
local statements = {
  "ATTACH 'other.db' AS o",
  "ATTACH '" .. other .. "' AS o",
  "attach /* c */ database 'other.db' as \"O\"",
  "ATTACH 'file:other.db?mode=rwc' AS o",
  "ATTACH 'oth' || 'er.db' AS o",
  "ATTACH '' AS o",
  "ATTACH '' AS vacuum_db",
  "ATTACH ':memory:' AS o",
  "EXPLAIN ATTACH 'other.db' AS o",
  "SELECT 1; ATTACH 'other.db' AS o",
}
for _, run in ipairs({ lur.db.exec, lur.db.query }) do
  for _, sql in ipairs(statements) do refused(run, sql) end
  for _, file in ipairs({ 'other.db', other, '' }) do
    refused(run, 'ATTACH ? AS o', file)
  end
end
lur.db.tx(function(tx)
  for _, sql in ipairs(statements) do
    refused(tx.exec, sql)
    refused(tx.query, sql)
  end
end)
"#,
    );
    assert_absent(dir.path(), "other.db");
}

#[test]
fn detach_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    run_in(
        dir.path(),
        r#"
for _, sql in ipairs({ 'DETACH o', 'DETACH DATABASE temp', 'detach /* c */ "main"' }) do
  refused(lur.db.exec, sql)
  refused(lur.db.query, sql)
end
refused(lur.db.exec, 'DETACH ?', 'o')
"#,
    );
}

#[test]
fn vacuum_into_a_named_file_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    run_in(
        dir.path(),
        r#"
lur.db.exec('CREATE TABLE t (x INTEGER)')
lur.db.exec('INSERT INTO t VALUES (1)')
local statements = {
  "VACUUM INTO 'copy.db'",
  "VACUUM main INTO 'copy.db'",
  "vacuum /* c */ \"MAIN\" into '" .. dir .. "/copy.db'",
  "VACUUM INTO 'file:copy.db?mode=rwc'",
  "VACUUM INTO 'co' || 'py.db'",
  "VACUUM INTO (SELECT 'copy.db')",
  "SELECT 1; VACUUM INTO 'copy.db'",
}
for _, sql in ipairs(statements) do
  refused(lur.db.exec, sql)
  refused(lur.db.query, sql)
end
for _, file in ipairs({ 'copy.db', dir .. '/copy.db' }) do
  refused(lur.db.exec, 'VACUUM INTO ?', file)
end
-- a refused VACUUM leaves the connection usable and still restricted
lur.db.exec('VACUUM')
assert(lur.db.query('SELECT x FROM t')[1].x == 1, 'data intact')
refused(lur.db.exec, "ATTACH '' AS o")
"#,
    );
    assert_absent(dir.path(), "copy.db");
}

#[test]
fn vacuum_into_of_the_temp_schema_writes_no_file() {
    // SQLite treats any VACUUM of `temp` as a no-op, so there is nothing to refuse.
    let dir = tempfile::tempdir().unwrap();
    run_in(dir.path(), r#"lur.db.exec("VACUUM temp INTO 'copy.db'")"#);
    assert_absent(dir.path(), "copy.db");
}

#[test]
fn vacuum_into_an_unnamed_database_writes_no_file() {
    let dir = tempfile::tempdir().unwrap();
    run_in(
        dir.path(),
        r#"
lur.db.exec('CREATE TABLE t (x INTEGER)')
lur.db.exec("VACUUM INTO ''")
lur.db.exec('VACUUM INTO ?', '')
-- SQLite reads a file name only up to its first NUL
lur.db.exec("VACUUM INTO char(0) || 'copy.db'")
lur.db.exec('VACUUM INTO ?', '\0copy.db')
refused(lur.db.exec, "ATTACH '' AS o")
"#,
    );
    let unexpected: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .filter(|name| !name.to_string_lossy().starts_with("main.db"))
        .collect();
    assert!(unexpected.is_empty(), "unexpected files: {unexpected:?}");
}

#[test]
fn plain_vacuum_keeps_working() {
    let dir = tempfile::tempdir().unwrap();
    run_in(
        dir.path(),
        r#"
lur.db.exec('CREATE TABLE t (id INTEGER PRIMARY KEY AUTOINCREMENT, s TEXT UNIQUE)')
lur.db.exec('CREATE INDEX t_s ON t (s)')
lur.db.exec('CREATE VIEW v AS SELECT s FROM t')
lur.db.exec('CREATE VIRTUAL TABLE docs USING fts5(body)')
lur.db.exec('CREATE VIRTUAL TABLE boxes USING rtree(id, lo, hi)')
lur.db.exec("INSERT INTO t (s) VALUES ('a'), ('b')")
lur.db.exec("INSERT INTO docs VALUES ('hello world')")
lur.db.exec('INSERT INTO boxes VALUES (1, 0, 1)')
lur.kv.set('k', 'v')
for _ = 1, 3 do
  lur.db.exec('VACUUM')
  lur.db.exec('vacuum /* c */ main')
  lur.db.query('VACUUM')
end
assert(#lur.db.query('SELECT s FROM v') == 2, 'view')
assert(#lur.db.query("SELECT body FROM docs WHERE docs MATCH 'hello'") == 1, 'fts5')
assert(#lur.db.query('SELECT id FROM boxes') == 1, 'rtree')
assert(lur.kv.get('k') == 'v', 'kv')
refused(lur.db.exec, "ATTACH '' AS o")
"#,
    );
}

#[test]
fn fts3_tokenizer_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    run_in(
        dir.path(),
        r#"
local statements = {
  "SELECT fts3_tokenizer('simple')",
  "SELECT FTS3_Tokenizer('simple')",
  "SELECT /* c */ \"fts3_tokenizer\" ('simple')",
  "SELECT 1; SELECT [fts3_tokenizer]('simple')",
  "EXPLAIN SELECT fts3_tokenizer('simple')",
}
local missing = 'no such function'
for _, sql in ipairs(statements) do
  fails(missing, lur.db.exec, sql)
  fails(missing, lur.db.query, sql)
end
fails(missing, lur.db.query, 'SELECT fts3_tokenizer(?)', 'simple')
fails(missing, lur.db.query, "SELECT fts3_tokenizer('simple', ?)", 'value')
fails(missing, lur.db.query, 'SELECT fts3_tokenizer(?, ?)', 'custom', 'value')
fails(missing, lur.db.query, 'SELECT fts3_tokenizer()')
fails(missing, lur.db.query, "SELECT fts3_tokenizer('a', 'b', 'c')")
"#,
    );
}

#[test]
fn fts3_tokenizer_is_refused_through_temporary_views_and_triggers() {
    let dir = tempfile::tempdir().unwrap();
    run_in(
        dir.path(),
        r#"
local missing = 'no such function'
lur.db.exec('CREATE TABLE t (x INTEGER)')
lur.db.tx(function(tx)
  tx.exec("CREATE TEMP VIEW temp_view AS SELECT fts3_tokenizer('simple') AS value")
  fails(missing, tx.query, 'SELECT * FROM temp_view')
  tx.exec([[CREATE TEMP TRIGGER temp_trigger AFTER INSERT ON t
            BEGIN SELECT fts3_tokenizer('simple'); END]])
  fails(missing, tx.exec, 'INSERT INTO t VALUES (1)')
end)
"#,
    );
}

#[test]
fn fts3_tokenizer_is_refused_in_column_defaults() {
    // SQLite does not consult its authorizer about a column default.
    let dir = tempfile::tempdir().unwrap();
    run_in(
        dir.path(),
        r#"
local missing = 'unknown function'
lur.db.tx(function(tx)
  for _, schema in ipairs({ 'temp', 'main' }) do
    tx.exec("CREATE TABLE " .. schema .. ".looked_up (x, value DEFAULT (fts3_tokenizer('simple')))")
    fails(missing, tx.exec, 'INSERT INTO ' .. schema .. '.looked_up (x) VALUES (1)')
    tx.exec('CREATE TABLE ' .. schema .. '.altered (x)')
    tx.exec('ALTER TABLE ' .. schema .. ".altered ADD value DEFAULT (fts3_tokenizer('simple'))")
    fails(missing, tx.exec, 'INSERT INTO ' .. schema .. '.altered (x) VALUES (1)')
  end
end)
"#,
    );
}

#[test]
fn restrictions_hold_through_views_and_triggers_stored_in_the_database() {
    let dir = tempfile::tempdir().unwrap();
    prepare_database(
        dir.path(),
        "CREATE TABLE t (x INTEGER);
         CREATE VIEW stored_function AS SELECT fts3_tokenizer('simple') AS value;
         CREATE VIEW stored_pragma AS SELECT * FROM pragma_hard_heap_limit;
         CREATE TRIGGER stored_trigger AFTER INSERT ON t
         BEGIN SELECT fts3_tokenizer('simple'); END;",
    );
    run_in(
        dir.path(),
        r"
local missing = 'no such function'
fails(missing, lur.db.query, 'SELECT * FROM stored_function')
fails(missing, lur.db.exec, 'INSERT INTO t VALUES (1)')
refused(lur.db.query, 'SELECT * FROM stored_pragma')
-- their presence does not get in the way of anything else
lur.db.exec('VACUUM')
assert(#lur.db.query('SELECT x FROM t') == 0)
",
    );
}

#[test]
fn process_wide_and_filesystem_pragmas_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    run_in(
        dir.path(),
        r#"
local statements = {
  "PRAGMA temp_store_directory = '" .. dir .. "'",
  'PRAGMA temp_store_directory',
  "PRAGMA data_store_directory = '" .. dir .. "'",
  "PRAGMA lock_proxy_file = '" .. dir .. "/proxy'",
  'PRAGMA soft_heap_limit = 1000000',
  'PRAGMA soft_heap_limit',
  'PRAGMA hard_heap_limit = 1',
  'PRAGMA threads = 4',
  "PRAGMA main.temp_store_directory = ''",
  "pragma /* c */ \"Temp_Store_Directory\" = ''",
  'PRAGMA main.HARD_HEAP_LIMIT(1)',
  'PRAGMA [Soft_Heap_Limit] = 1000000',
  'EXPLAIN PRAGMA hard_heap_limit = 1',
  'SELECT 1; PRAGMA hard_heap_limit = 1',
  'SELECT * FROM pragma_soft_heap_limit',
  'SELECT * FROM PRAGMA_Hard_Heap_Limit',
  'SELECT * FROM pragma_threads',
}
for _, sql in ipairs(statements) do
  refused(lur.db.exec, sql)
  refused(lur.db.query, sql)
end
-- SQLite offers no table-valued form of the pragmas that name a path
for _, name in ipairs({ 'temp_store_directory', 'data_store_directory', 'lock_proxy_file' }) do
  fails('no such table', lur.db.query, 'SELECT * FROM pragma_' .. name)
end
assert(lur.db.query('SELECT 1 AS n')[1].n == 1, 'no limit was applied')
"#,
    );
    assert_absent(dir.path(), "proxy");
}

#[test]
fn defensive_mode_is_on() {
    let dir = tempfile::tempdir().unwrap();
    run_in(
        dir.path(),
        r"
lur.db.exec('CREATE VIRTUAL TABLE boxes USING rtree(id, lo, hi)')
lur.db.exec('CREATE VIRTUAL TABLE docs USING fts5(body)')
fails('may not be modified', lur.db.exec, 'DELETE FROM boxes_node')
fails('may not be modified', lur.db.exec, 'DELETE FROM docs_data')
lur.db.tx(function(tx)
  tx.exec('PRAGMA writable_schema = ON')
  fails('may not be modified', tx.exec, 'UPDATE sqlite_schema SET sql = sql')
end)
local function schema_version()
  return lur.db.query('PRAGMA schema_version')[1].schema_version
end
local before = schema_version()
lur.db.exec('PRAGMA schema_version = 99')
assert(schema_version() == before, 'schema_version is not writable')
lur.db.exec('PRAGMA journal_mode = OFF')
assert(lur.db.query('PRAGMA journal_mode')[1].journal_mode == 'wal', 'journal stays on')
",
    );
}

#[test]
fn restrictions_apply_to_connections_opened_later() {
    let dir = tempfile::tempdir().unwrap();
    run_in(
        dir.path(),
        r#"
lur.db.exec('CREATE VIRTUAL TABLE boxes USING rtree(id, lo, hi)')
lur.db.tx(function(tx)
  tx.exec('CREATE TEMP TABLE marker (x INTEGER)')
  -- the transaction pins its connection, so `lur.db` calls here run on another one
  fails('no such table', lur.db.query, 'SELECT * FROM marker')
  for _, run in ipairs({ lur.db.query, tx.query }) do
    refused(run, "ATTACH 'other.db' AS o")
    refused(run, 'PRAGMA hard_heap_limit = 1')
    fails('no such function', run, "SELECT fts3_tokenizer('simple')")
    fails('may not be modified', run, 'DELETE FROM boxes_node')
  end
end)
"#,
    );
    assert_absent(dir.path(), "other.db");
}

#[test]
fn ordinary_sql_keeps_working() {
    let dir = tempfile::tempdir().unwrap();
    run_in(
        dir.path(),
        r#"
lur.db.exec('CREATE TABLE author (id INTEGER PRIMARY KEY, name TEXT)')
lur.db.exec('CREATE TABLE book (id INTEGER PRIMARY KEY, author INTEGER REFERENCES author (id), title TEXT)')
lur.db.exec('CREATE TABLE log (msg TEXT)')
lur.db.exec('CREATE TRIGGER book_log AFTER INSERT ON book BEGIN INSERT INTO log VALUES (new.title); END')
lur.db.exec('CREATE VIEW titles AS SELECT title, name FROM book JOIN author ON author.id = book.author')
lur.db.exec('CREATE VIRTUAL TABLE docs USING fts5(body)')
lur.db.exec('CREATE VIRTUAL TABLE old_docs USING fts4(body, tokenize=porter)')
lur.db.exec('CREATE VIRTUAL TABLE boxes USING rtree(id, lo, hi)')
lur.db.tx(function(tx)
  tx.exec("INSERT INTO author VALUES (1, 'a')")
  tx.exec("INSERT INTO book VALUES (1, 1, 'first')")
  tx.exec("INSERT INTO docs VALUES ('plain text search')")
  tx.exec("INSERT INTO old_docs VALUES ('plain text search')")
  tx.exec('INSERT INTO boxes VALUES (1, 0, 1)')
  assert(#tx.query('SELECT * FROM titles') == 1, 'view inside tx')
end)
assert(lur.db.query('SELECT msg FROM log')[1].msg == 'first', 'trigger')
assert(#lur.db.query("SELECT body FROM docs WHERE docs MATCH 'search'") == 1, 'fts5')
assert(#lur.db.query("SELECT body FROM old_docs WHERE old_docs MATCH 'searching'") == 1, 'fts4')
assert(#lur.db.query('SELECT id FROM boxes WHERE lo >= 0') == 1, 'rtree')
for _, sql in ipairs({
  'ALTER TABLE docs RENAME TO notes',
  'ALTER TABLE log RENAME COLUMN msg TO message',
  'SELECT optimize(old_docs) FROM old_docs',
  'DROP TABLE notes',
  'DROP TABLE old_docs',
  'DROP TABLE boxes',
  'ANALYZE',
  'REINDEX',
}) do
  lur.db.exec(sql)
end
for _, sql in ipairs({
  'PRAGMA foreign_keys = ON',
  'PRAGMA table_info(book)',
  "SELECT * FROM pragma_table_info('book')",
  'PRAGMA foreign_key_check',
  'PRAGMA integrity_check',
  'PRAGMA user_version = 7',
  'PRAGMA busy_timeout = 5000',
  'PRAGMA cache_size = -4000',
  'PRAGMA synchronous = NORMAL',
  'PRAGMA temp_store = MEMORY',
  'PRAGMA mmap_size = 0',
  'PRAGMA wal_checkpoint',
  'PRAGMA optimize',
}) do
  lur.db.query(sql)
end
assert(lur.db.query('PRAGMA user_version')[1].user_version == 7, 'user_version')
assert(lur.kv.incr('n') == 1, 'kv.incr')
lur.kv.update('s', function() return 'x' end)
assert(lur.kv.get('s') == 'x', 'kv.update')
"#,
    );
}

#[test]
fn foreign_keys_cannot_be_set_inside_a_transaction() {
    let dir = tempfile::tempdir().unwrap();
    run_in(
        dir.path(),
        r"
local function check(expected)
  return function(tx)
    for _, sql in ipairs({
      'PRAGMA foreign_keys = OFF',
      'PRAGMA foreign_keys = ON',
      'pragma Foreign_Keys(0)',
      'PRAGMA main.foreign_keys = 0',
      'SELECT 1; PRAGMA foreign_keys = 0',
    }) do
      refused(tx.exec, sql)
      refused(tx.query, sql)
    end
    assert(tx.query('PRAGMA foreign_keys')[1].foreign_keys == expected)
  end
end
-- Repeated, since a connection left with foreign keys off need not be the next one used.
for _ = 1, 30 do
  lur.db.tx(check(1))
  lur.db.tx(check(0), { foreign_keys = false })
  -- Outside a transaction it takes effect, so it stays permitted.
  lur.db.exec('PRAGMA foreign_keys = OFF')
end
",
    );
}

#[test]
fn transaction_statements_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    run_in(
        dir.path(),
        r"
lur.db.exec('CREATE TABLE t (x INTEGER)')
local statements = {
  'BEGIN', 'BEGIN IMMEDIATE', 'begin /* c */ transaction', 'COMMIT', 'END', 'ROLLBACK',
  'SAVEPOINT s', 'RELEASE s', 'ROLLBACK TO s', 'SELECT 1; COMMIT',
}
-- `lur`'s own transactions must not make a script's statements permitted.
for _ = 1, 3 do
  lur.db.tx(function() end)
  lur.kv.update('k', function() return 'v' end)
  for _, sql in ipairs(statements) do
    refused(lur.db.exec, sql)
    refused(lur.db.query, sql)
  end
end
lur.db.tx(function(tx)
  tx.exec('INSERT INTO t VALUES (1)')
  for _, sql in ipairs({ 'BEGIN', 'COMMIT', 'END', 'ROLLBACK' }) do
    refused(tx.exec, sql)
    refused(tx.query, sql)
  end
  refused(tx.exec, 'INSERT INTO t VALUES (2); COMMIT')
end)
assert(#lur.db.query('SELECT x FROM t') == 2, 'the transaction stayed open')
lur.db.exec('INSERT INTO t VALUES (3)')
assert(#lur.db.query('SELECT x FROM t') == 3)
",
    );
}

#[test]
fn savepoints_work_inside_a_transaction() {
    let dir = tempfile::tempdir().unwrap();
    run_in(
        dir.path(),
        r"
lur.db.exec('CREATE TABLE t (x INTEGER)')
lur.db.tx(function(tx)
  tx.exec('SAVEPOINT s')
  tx.exec('INSERT INTO t VALUES (1)')
  tx.exec('ROLLBACK TO SAVEPOINT s')
  tx.exec('RELEASE s')
  tx.exec('SAVEPOINT s')
  tx.exec('INSERT INTO t VALUES (2)')
  tx.exec('RELEASE SAVEPOINT s')
end)
local rows = lur.db.query('SELECT x FROM t')
assert(#rows == 1 and rows[1].x == 2)
",
    );
}

#[test]
fn the_fts_savepoint_name_gives_scripts_no_savepoint() {
    let dir = tempfile::tempdir().unwrap();
    run_in(
        dir.path(),
        r#"
for _, sql in ipairs({
  'SAVEPOINT fts3', 'SAVEPOINT "fts3"', 'RELEASE fts3', 'ROLLBACK TO fts3',
  'SELECT 1; SAVEPOINT fts3',
}) do
  refused(lur.db.exec, sql)
  refused(lur.db.query, sql)
end
"#,
    );
}

#[test]
fn fts_optimize_keeps_working() {
    let dir = tempfile::tempdir().unwrap();
    run_in(
        dir.path(),
        r#"
for _, module in ipairs({ 'fts3', 'fts4' }) do
  local name = 'docs_' .. module
  lur.db.exec('CREATE VIRTUAL TABLE ' .. name .. ' USING ' .. module .. '(body)')
  local optimize = 'SELECT optimize(' .. name .. ') AS done FROM ' .. name .. ' LIMIT 1'
  local function add_and_optimize(run, query)
    run('INSERT INTO ' .. name .. " VALUES ('hello')")
    run('INSERT INTO ' .. name .. " VALUES ('world')")
    assert(query(optimize)[1].done, module)
  end
  add_and_optimize(lur.db.exec, lur.db.query)
  lur.db.tx(function(tx) add_and_optimize(tx.exec, tx.query) end)
  assert(#lur.db.query('SELECT body FROM ' .. name) == 4, module)
end
"#,
    );
}
