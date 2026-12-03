//! The time limit also ends work done in native code, which the VM interrupt
//! never reaches.

use std::sync::mpsc;
use std::time::{Duration, Instant};

use lur::runtime::{RunError, Runtime, RuntimeConfig};
use lur::serve::Server;

const BUDGET: Duration = Duration::from_millis(200);

/// Well above what a call cut off at the deadline needs on a slow runner, well
/// below what each of these calls takes when left to finish.
const PROMPT: Duration = Duration::from_secs(3);

/// Room for the large inputs, so that time and not memory ends each run.
const MEMORY: usize = 512 * 1024 * 1024;

fn runtime() -> Runtime {
    Runtime::with_memory_limit(MEMORY).expect("runtime builds")
}

fn assert_cut_off_in(rt: &Runtime, src: &str) {
    let started = Instant::now();
    let err = rt
        .run_with_timeout(src, BUDGET)
        .expect_err("the call must be cut off");
    let elapsed = started.elapsed();
    assert!(matches!(err, RunError::Timeout), "got {err:?}");
    assert!(elapsed < PROMPT, "took {elapsed:?}");
}

fn assert_cut_off(src: &str) {
    assert_cut_off_in(&runtime(), src);
}

#[test]
fn parsing_deeply_nested_html_is_cut_off() {
    assert_cut_off(r#"lur.html.parse(string.rep("<div>", 40000))"#);
}

#[test]
fn sanitizing_deeply_nested_html_is_cut_off() {
    assert_cut_off(r#"lur.html.sanitize(string.rep("<div>", 40000))"#);
}

#[test]
fn writing_out_sanitized_html_is_cut_off() {
    assert_cut_off(r#"lur.html.sanitize(string.rep("&", 400000))"#);
}

#[test]
fn serializing_a_node_is_cut_off() {
    let rt = runtime();
    rt.run(r#"doc = lur.html.parse(string.rep("&", 400000))"#)
        .expect("parses");
    assert_cut_off_in(&rt, "doc:html()");
    assert_cut_off_in(&rt, "doc:inner_html()");
}

#[test]
fn a_css_query_is_cut_off() {
    let rt = runtime();
    rt.run(r#"doc = lur.html.parse(string.rep("<p></p>", 30000))"#)
        .expect("parses");
    assert_cut_off_in(&rt, r#"doc:select(string.rep("x,", 6000) .. "x")"#);
    assert_cut_off_in(
        &rt,
        r#"doc:select_one("body"):select(string.rep("x,", 6000) .. "x")"#,
    );
}

#[test]
fn a_query_with_costly_elements_is_cut_off() {
    let rt = runtime();
    rt.run(r#"doc = lur.html.parse(string.rep("<i></i>", 2000) .. "<u></u>")"#)
        .expect("parses");
    assert_cut_off_in(&rt, r#"doc:select(":has(~ u ~ i)")"#);
}

#[test]
fn encoding_shared_tables_as_json_is_cut_off() {
    assert_cut_off("local t = {} for _ = 1, 21 do t = { t, t } end lur.json.encode(t)");
}

#[test]
fn validating_against_a_shared_schema_is_cut_off() {
    assert_cut_off(
        r"local v = lur.validate
        local schema, value = v.int(), 1
        for _ = 1, 21 do
            schema = v.object({ a = schema, b = schema })
            value = { a = value, b = value }
        end
        v.try(schema, value)",
    );
}

#[test]
fn nested_descendant_steps_in_an_xml_path_stay_fast() {
    let started = Instant::now();
    runtime()
        .run(
            r#"local doc = lur.xml.parse(string.rep("<a>", 12000) .. string.rep("</a>", 12000))
            local found = doc:select("//a//a//a")
            assert(#found == 11998, #found)"#,
        )
        .expect("query runs");
    let elapsed = started.elapsed();
    assert!(elapsed < PROMPT, "took {elapsed:?}");
}

/// Dispatches on another thread, so that a call that never ends fails the test
/// instead of hanging it.
fn status_within_prompt(source: &str) -> u16 {
    let server = Server::load(
        source,
        RuntimeConfig {
            per_event_timeout: Some(BUDGET),
            pool_size: 1,
            ..Default::default()
        },
    )
    .expect("app loads");
    let (done, wait) = mpsc::channel();
    std::thread::spawn(move || {
        let status = server.dispatch("GET", "/x", b"").map(|r| r.status);
        done.send(status).ok();
    });
    wait.recv_timeout(PROMPT)
        .expect("the request must end")
        .expect("dispatch ok")
}

#[test]
fn decoding_the_response_runs_under_the_time_limit() {
    for field in ["status", "body", "headers"] {
        let source = format!(
            "lur.serve.http('GET', '/x', function()
                return setmetatable({{}}, {{ __index = function(_, key)
                    if key == '{field}' then while true do end end
                end }})
            end)"
        );
        assert_eq!(status_within_prompt(&source), 503, "field {field}");
    }
}
