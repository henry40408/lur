//! Runtime core performance baseline. Add a benchmark here for each
//! new perf-sensitive path.

use std::hint::black_box;
use std::path::PathBuf;
use std::time::Duration;

use criterion::{Criterion, criterion_group, criterion_main};
use lur::runtime::{Runtime, RuntimeConfig};
use lur::serve::Server;

/// Building a fresh sandboxed VM.
fn vm_cold_start(c: &mut Criterion) {
    c.bench_function("vm_cold_start", |b| {
        b.iter(|| black_box(Runtime::new().expect("runtime builds")));
    });
}

/// Load + execute boundary for a trivial chunk on a warm VM.
fn trivial_script(c: &mut Criterion) {
    let rt = Runtime::new().expect("runtime builds");
    c.bench_function("trivial_script", |b| {
        b.iter(|| rt.run(black_box("local x = 1 + 1")).unwrap());
    });
}

/// Interrupt-hook overhead on a compute loop (the hook fires on back-edges).
fn compute_loop_hook_overhead(c: &mut Criterion) {
    let rt = Runtime::new().expect("runtime builds");
    let src = "local s = 0 for i = 1, 10000 do s = s + i end return s";
    c.bench_function("compute_loop_hook_overhead", |b| {
        b.iter(|| rt.run(black_box(src)).unwrap());
    });
}

/// `lur.async.map` over a long list under a per-call limit: the window keeps
/// this linear in list length (it was quadratic with all futures created up
/// front).
fn async_map_limit(c: &mut Criterion) {
    let rt = Runtime::new().expect("runtime builds");
    let src = "local t = {} for i = 1, 20000 do t[i] = i end \
               return #lur.async.map(t, function(x) return x end, { limit = 64 })";
    c.bench_function("async_map_20k_limit_64", |b| {
        b.iter(|| rt.run(black_box(src)).unwrap());
    });
}

/// Many small `lur.async.all` calls: per-call combinator overhead (the
/// wrapper that re-raises error tables) rather than per-task cost.
fn async_all_small(c: &mut Criterion) {
    let rt = Runtime::new().expect("runtime builds");
    let src = "local f = function() return 1 end \
               local n = 0 for _ = 1, 1000 do n = n + #lur.async.all({ f, f }) end return n";
    c.bench_function("async_all_small_x1000", |b| {
        b.iter(|| rt.run(black_box(src)).unwrap());
    });
}

/// Many small `lur.async.race` calls (same wrapper, early-settling path).
fn async_race_small(c: &mut Criterion) {
    let rt = Runtime::new().expect("runtime builds");
    let src = "local f = function() return 1 end \
               local n = 0 for _ = 1, 1000 do n = n + lur.async.race({ f, f }) end return n";
    c.bench_function("async_race_small_x1000", |b| {
        b.iter(|| rt.run(black_box(src)).unwrap());
    });
}

/// A runtime whose `lur.async` tasks share `max_concurrency` permits.
fn capped_runtime(max_concurrency: usize) -> Runtime {
    Runtime::with_config(RuntimeConfig {
        max_concurrency: Some(max_concurrency),
        ..Default::default()
    })
    .expect("runtime builds")
}

/// Many small `lur.async.all` calls under `--max-concurrency`: what each task
/// pays for holding a permit.
fn async_all_small_capped(c: &mut Criterion) {
    let rt = capped_runtime(4);
    let src = "local f = function() return 1 end \
               local n = 0 for _ = 1, 1000 do n = n + #lur.async.all({ f, f }) end return n";
    c.bench_function("async_all_small_capped_x1000", |b| {
        b.iter(|| rt.run(black_box(src)).unwrap());
    });
}

/// Tasks that wait for tasks of their own under `--max-concurrency`.
fn async_all_nested_capped(c: &mut Criterion) {
    let rt = capped_runtime(2);
    let src = "local f = function() return 1 end \
               local g = function() return #lur.async.all({ f, f }) end \
               local n = 0 for _ = 1, 1000 do n = n + #lur.async.all({ g, g }) end return n";
    c.bench_function("async_all_nested_capped_x1000", |b| {
        b.iter(|| rt.run(black_box(src)).unwrap());
    });
}

/// `lur.state.fetch` on a cached key: the hit path, which must not pay for
/// single-flight.
fn state_fetch_hit(c: &mut Criterion) {
    let rt = Runtime::new().expect("runtime builds");
    rt.run("lur.state.set('hot', 'value', { ttl_ms = 3600000 })")
        .unwrap();
    let src = "local o = { ttl_ms = 3600000 } local f = function() return 'x' end \
               local n = 0 for _ = 1, 1000 do \
                 local v = lur.state.fetch('hot', o, f) n = n + #v end return n";
    c.bench_function("state_fetch_hit_x1000", |b| {
        b.iter(|| rt.run(black_box(src)).unwrap());
    });
}

/// 16 concurrent misses on one key whose loader awaits I/O: one loader run
/// with single-flight (16 without).
fn state_fetch_concurrent_miss(c: &mut Criterion) {
    let rt = Runtime::new().expect("runtime builds");
    let src = "lur.state.set('cold', nil) \
               local o = { ttl_ms = 3600000 } \
               local load = function() lur.async.sleep(1) return 'v' end \
               local f = function() return lur.state.fetch('cold', o, load) end \
               local t = {} for i = 1, 16 do t[i] = f end \
               return #lur.async.all(t)";
    c.bench_function("state_fetch_concurrent_miss_x16", |b| {
        b.iter(|| rt.run(black_box(src)).unwrap());
    });
}

/// `lur.kv.incr` on a `SQLite` counter: the upsert every rate limiter pays per request.
fn kv_incr(c: &mut Criterion) {
    let dir = tempfile::tempdir().expect("temp dir");
    let rt = Runtime::with_config(RuntimeConfig {
        db_path: Some(dir.path().join("bench.db")),
        ..Default::default()
    })
    .expect("runtime builds");
    let src = "local n = 0 for _ = 1, 100 do n = lur.kv.incr('hits', 1, { ttl_ms = 3600000 }) end \
               return n";
    c.bench_function("kv_incr_x100", |b| {
        b.iter(|| rt.run(black_box(src)).unwrap());
    });
}

/// A generator-heavy script: 10k `coroutine.wrap` iterations, pricing any
/// wrapper around `coroutine.resume`/`wrap`.
fn coroutine_wrap_generator(c: &mut Criterion) {
    let rt = Runtime::new().expect("runtime builds");
    let src = "local s = 0 \
               for v in coroutine.wrap(function() for i = 1, 10000 do coroutine.yield(i) end end) do \
                 s = s + v end return s";
    c.bench_function("coroutine_wrap_generator_10k", |b| {
        b.iter(|| rt.run(black_box(src)).unwrap());
    });
}

/// 10k explicit `coroutine.resume` round trips on one coroutine.
fn coroutine_resume_loop(c: &mut Criterion) {
    let rt = Runtime::new().expect("runtime builds");
    let src = "local co = coroutine.create(function() for i = 1, 10000 do coroutine.yield(i) end end) \
               local s, resume = 0, coroutine.resume \
               while true do local ok, v = resume(co) if v == nil then break end s = s + v end return s";
    c.bench_function("coroutine_resume_10k", |b| {
        b.iter(|| rt.run(black_box(src)).unwrap());
    });
}

/// A single-VM server for the dispatch benchmarks.
fn bench_server(source: &str) -> Server {
    let config = RuntimeConfig {
        pool_size: 1,
        ..Default::default()
    };
    Server::load(source, config).expect("app loads")
}

/// One request to apps that define more and more globals: prices what a pooled
/// VM pays per run around its handler.
fn serve_dispatch_by_globals(c: &mut Criterion) {
    for count in [0, 10, 100] {
        let globals: Vec<String> = (0..count).map(|i| format!("g{i} = {i}")).collect();
        let server = bench_server(&format!(
            "{} lur.serve.http('GET', '/', function() return {{ body = 'ok' }} end)",
            globals.join(" ")
        ));
        c.bench_function(&format!("serve_dispatch_{count}_globals"), |b| {
            b.iter(|| server.dispatch("GET", "/", black_box(b"")).unwrap());
        });
    }
}

/// Global reads and builtin calls inside a served handler.
fn serve_dispatch_global_loop(c: &mut Criterion) {
    let server = bench_server(
        "step = 1 lur.serve.http('GET', '/', function() \
           local s = 0 for i = 1, 10000 do s = s + math.floor(i) + step end \
           return { body = tostring(s) } end)",
    );
    c.bench_function("serve_dispatch_global_loop_10k", |b| {
        b.iter(|| server.dispatch("GET", "/", black_box(b"")).unwrap());
    });
}

/// Calls to `lur.db` and `lur.kv` on a database file and on an in-memory one: the cost of a
/// statement, which includes what the pool does around it.
fn sqlite_calls(c: &mut Criterion) {
    let dir = tempfile::tempdir().expect("temp dir");
    let databases = [
        ("file", dir.path().join("bench.db")),
        ("memory", PathBuf::from(":memory:")),
    ];
    let scripts = [
        (
            "db_query_x200",
            "for i = 1, 200 do lur.db.query('SELECT id, name FROM t WHERE id = ?', i % 100 + 1) end",
        ),
        (
            "db_exec_x200",
            "for i = 1, 200 do lur.db.exec('UPDATE t SET name = ? WHERE id = ?', 'n', i % 100 + 1) end",
        ),
        (
            "db_tx_x50",
            "for i = 1, 50 do lur.db.tx(function(tx) \
               tx.query('SELECT id FROM t WHERE id = ?', i) \
               tx.exec('UPDATE t SET name = ? WHERE id = ?', 'm', i) end) end",
        ),
        ("kv_get_x200", "for _ = 1, 200 do lur.kv.get('hot') end"),
        (
            "kv_set_x200",
            "for i = 1, 200 do lur.kv.set('k' .. i % 20, 'value') end",
        ),
    ];
    let mut group = c.benchmark_group("sqlite_calls");
    // Shorter than the defaults, which would make these ten add over a minute to every run.
    group
        .sample_size(10)
        .warm_up_time(Duration::from_millis(500))
        .measurement_time(Duration::from_millis(1500));
    for (kind, path) in databases {
        let rt = Runtime::with_config(RuntimeConfig {
            db_path: Some(path),
            ..Default::default()
        })
        .expect("runtime builds");
        rt.run(
            "lur.db.exec('CREATE TABLE t (id INTEGER PRIMARY KEY, name TEXT)') \
             for i = 1, 100 do lur.db.exec('INSERT INTO t (id, name) VALUES (?, ?)', i, 'x') end \
             lur.kv.set('hot', 'value')",
        )
        .expect("database is set up");
        for (name, script) in scripts {
            group.bench_function(format!("{kind}_{name}"), |b| {
                b.iter(|| rt.run(black_box(script)).unwrap());
            });
        }
    }
    group.finish();
}

/// `lur.html.sanitize` on an article-sized page and on one of about a megabyte.
fn html_sanitize(c: &mut Criterion) {
    for (name, items) in [("article", 100), ("large_page", 8000)] {
        let rt = Runtime::new().expect("runtime builds");
        rt.run(&format!(
            r#"page = string.rep('<div class="item"><h2><a href="/p/1" title="t">Title</a></h2>'
               .. '<p>Some <b>bold</b> and <i>other</i> text &amp; more.</p></div>', {items})"#
        ))
        .unwrap();
        c.bench_function(&format!("html_sanitize_{name}"), |b| {
            b.iter(|| {
                rt.run(black_box("return #lur.html.sanitize(page)"))
                    .unwrap();
            });
        });
    }
}

criterion_group!(
    benches,
    vm_cold_start,
    trivial_script,
    compute_loop_hook_overhead,
    async_map_limit,
    async_all_small,
    async_race_small,
    async_all_small_capped,
    async_all_nested_capped,
    state_fetch_hit,
    state_fetch_concurrent_miss,
    kv_incr,
    coroutine_wrap_generator,
    coroutine_resume_loop,
    serve_dispatch_by_globals,
    serve_dispatch_global_loop,
    sqlite_calls,
    html_sanitize
);
criterion_main!(benches);
