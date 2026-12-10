use std::time::Duration;

use lur::runtime::{RunError, RuntimeConfig};
use lur::serve::{RawRequest, Server};

fn serve(source: &str) -> Server {
    Server::load(source, RuntimeConfig::default()).expect("app loads")
}

/// A single-VM server with a per-event timeout, for the timeout tests.
fn serve_with_timeout(source: &str, ms: u64) -> Server {
    Server::load(
        source,
        RuntimeConfig {
            per_event_timeout: Some(Duration::from_millis(ms)),
            pool_size: 1,
            ..Default::default()
        },
    )
    .expect("app loads")
}

/// A server with a request-body cap, for the 413 tests.
fn serve_with_max_body(source: &str, max_body: usize) -> Server {
    Server::load(
        source,
        RuntimeConfig {
            max_body: Some(max_body),
            ..Default::default()
        },
    )
    .expect("app loads")
}

fn request(method: &str, path: &str, query: &str) -> RawRequest {
    RawRequest {
        method: method.to_owned(),
        path: path.to_owned(),
        query: query.to_owned(),
        ..Default::default()
    }
}

#[test]
fn dispatch_invokes_registered_handler() {
    let s = serve(
        "lur.serve.http('GET', '/hello', function(req)\n\
         \treturn { status = 200, body = 'hi' }\n\
         end)",
    );
    let resp = s.dispatch("GET", "/hello", b"").expect("dispatch ok");
    assert_eq!(resp.status, 200);
    assert_eq!(resp.body, b"hi");
}

#[test]
fn unmatched_route_is_404() {
    let s = serve("lur.serve.http('GET', '/hello', function(req) return {} end)");
    let resp = s.dispatch("GET", "/nope", b"").expect("dispatch ok");
    assert_eq!(resp.status, 404);
}

#[test]
fn method_mismatch_is_404() {
    let s = serve("lur.serve.http('GET', '/hello', function(req) return {} end)");
    let resp = s.dispatch("POST", "/hello", b"").expect("dispatch ok");
    assert_eq!(resp.status, 404);
}

#[test]
fn any_method_matches_every_verb() {
    let s = serve("lur.serve.http('ANY', '/hook', function(req) return { body = req.method } end)");
    assert_eq!(s.dispatch("GET", "/hook", b"").unwrap().body, b"GET");
    assert_eq!(s.dispatch("DELETE", "/hook", b"").unwrap().body, b"DELETE");
}

#[test]
fn status_defaults_to_200() {
    let s = serve("lur.serve.http('GET', '/x', function(req) return { body = 'ok' } end)");
    let resp = s.dispatch("GET", "/x", b"").expect("dispatch ok");
    assert_eq!(resp.status, 200);
    assert_eq!(resp.body, b"ok");
}

#[test]
fn negative_status_is_rejected_not_wrapped() {
    // -1 would silently `as u16`-wrap to 65535 without validation.
    let s = serve("lur.serve.http('GET', '/x', function(req) return { status = -1 } end)");
    let err = s
        .dispatch("GET", "/x", b"")
        .expect_err("negative status must error");
    assert!(
        err.to_string().contains("invalid HTTP status"),
        "unexpected error: {err}"
    );
}

#[test]
fn out_of_range_status_is_rejected_not_truncated() {
    // 65736 would `as u16`-truncate to 200 (65736 - 65536) without validation.
    let s = serve("lur.serve.http('GET', '/x', function(req) return { status = 65736 } end)");
    let err = s
        .dispatch("GET", "/x", b"")
        .expect_err("out-of-range status must error");
    assert!(
        err.to_string().contains("invalid HTTP status"),
        "unexpected error: {err}"
    );
}

#[test]
fn valid_custom_status_is_preserved() {
    let s = serve("lur.serve.http('GET', '/x', function(req) return { status = 404 } end)");
    let resp = s.dispatch("GET", "/x", b"").expect("dispatch ok");
    assert_eq!(resp.status, 404);
}

#[test]
fn handler_receives_method_path_and_body() {
    let s = serve(
        "lur.serve.http('POST', '/echo', function(req)\n\
         \treturn { body = req.method .. ' ' .. req.path .. ' ' .. req.body }\n\
         end)",
    );
    let resp = s
        .dispatch("POST", "/echo", b"payload")
        .expect("dispatch ok");
    assert_eq!(resp.body, b"POST /echo payload");
}

#[test]
fn path_param_is_extracted_into_req_params() {
    let s = serve(
        "lur.serve.http('GET', '/users/:id', function(req)\n\
         \treturn { body = req.params.id }\n\
         end)",
    );
    let resp = s.dispatch("GET", "/users/42", b"").expect("dispatch ok");
    assert_eq!(resp.body, b"42");
}

#[test]
fn static_segment_beats_dynamic_param() {
    // Dynamic registered first to prove order doesn't matter.
    let s = serve(
        "lur.serve.http('GET', '/users/:id', function(req) return { body = 'dynamic' } end)\n\
         lur.serve.http('GET', '/users/me', function(req) return { body = 'static' } end)",
    );
    assert_eq!(s.dispatch("GET", "/users/me", b"").unwrap().body, b"static");
    assert_eq!(
        s.dispatch("GET", "/users/42", b"").unwrap().body,
        b"dynamic"
    );
}

#[test]
fn param_is_percent_decoded_to_raw_bytes() {
    let s = serve(
        "lur.serve.http('GET', '/f/:name', function(req) return { body = req.params.name } end)",
    );
    // Decoded after segment splitting, so %2F stays in one segment.
    let resp = s.dispatch("GET", "/f/a%2Fb%20c", b"").expect("dispatch ok");
    assert_eq!(resp.body, b"a/b c");
}

#[test]
fn duplicate_route_is_a_load_error() {
    let err = Server::load(
        "lur.serve.http('GET', '/u/:id', function() end)\n\
         lur.serve.http('GET', '/u/:name', function() end)",
        RuntimeConfig::default(),
    );
    assert!(err.is_err(), "same (method, pattern) must fail at load");
}

#[test]
fn optional_param_matches_with_and_without_the_segment() {
    let s = serve(
        "lur.serve.http('GET', '/u/:id/:tab?', function(req)\n\
         \treturn { body = req.params.id .. '|' .. tostring(req.params.tab) }\n\
         end)",
    );
    let get = |path: &str| s.dispatch("GET", path, b"").unwrap();
    assert_eq!(get("/u/7").body, b"7|nil");
    assert_eq!(get("/u/7/posts").body, b"7|posts");
    assert_eq!(get("/u").status, 404);
    assert_eq!(get("/u/7/posts/extra").status, 404);
}

#[test]
fn static_route_beats_optional_param_route() {
    let s = serve(
        "lur.serve.http('GET', '/:name?', function() return { body = 'param' } end)\n\
         lur.serve.http('GET', '/about', function() return { body = 'static' } end)",
    );
    assert_eq!(s.dispatch("GET", "/about", b"").unwrap().body, b"static");
    assert_eq!(s.dispatch("GET", "/", b"").unwrap().body, b"param");
    assert_eq!(s.dispatch("GET", "/zed", b"").unwrap().body, b"param");
}

#[test]
fn optional_param_overlap_and_misplacement_are_load_errors() {
    for src in [
        "lur.serve.http('GET', '/x/:p?', function() end)\n\
         lur.serve.http('GET', '/x', function() end)",
        "lur.serve.http('GET', '/x/:p?', function() end)\n\
         lur.serve.http('GET', '/x/:q', function() end)",
        "lur.serve.http('GET', '/x/:p?/y', function() end)",
        "lur.serve.http('GET', '/x/:', function() end)",
    ] {
        assert!(
            Server::load(src, RuntimeConfig::default()).is_err(),
            "{src}"
        );
    }
}

#[test]
fn req_origin_and_url_come_from_host_headers() {
    let s = serve(
        "lur.serve.http('GET', '/f', function(req)\n\
         \treturn { body = tostring(req.origin) .. ' ' .. tostring(req.url) }\n\
         end)",
    );
    let with = |headers: &[(&str, &str)]| {
        let mut r = request("GET", "/f", "a=1");
        r.headers = headers
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        String::from_utf8(s.dispatch_raw(&r).unwrap().body).unwrap()
    };
    assert_eq!(
        with(&[("Host", "x.test")]),
        "http://x.test http://x.test/f?a=1"
    );
    assert_eq!(
        with(&[("host", "x.test:8080"), ("X-Forwarded-Proto", "https")]),
        "https://x.test:8080 https://x.test:8080/f?a=1"
    );
    assert_eq!(with(&[]), "nil nil");
    assert_eq!(with(&[("host", "evil.test/<script>")]), "nil nil");
    for bad in [
        ":",
        "][",
        "a:b:c",
        "x.test:abc",
        "x.test:",
        "[::1]x",
        "[]",
        "x[a]:80",
        "x[]",
        "x.test:+80",
        "u@x.test",
        "a'b",
        "a(b)",
        "[g:z]",
        "[::1%zz]",
    ] {
        assert_eq!(with(&[("host", bad)]), "nil nil", "{bad}");
    }
    assert_eq!(
        with(&[("host", "[::1]:8080")]),
        "http://[::1]:8080 http://[::1]:8080/f?a=1"
    );
    // first proxy value and first Host header win
    assert_eq!(
        with(&[
            ("host", "a.test"),
            ("host", "b.test"),
            ("x-forwarded-proto", "https, http"),
        ]),
        "https://a.test https://a.test/f?a=1"
    );
}

#[test]
fn query_keeps_last_value_and_query_all_keeps_every_value() {
    let s = serve(
        "lur.serve.http('GET', '/s', function(req)\n\
         \treturn { body = req.query.q .. '|' .. req.query_all.q[1] .. ',' .. req.query_all.q[2] }\n\
         end)",
    );
    let resp = s.dispatch_raw(&request("GET", "/s", "q=a&q=b")).unwrap();
    assert_eq!(resp.body, b"b|a,b");
}

#[test]
fn headers_are_lower_cased_and_case_insensitive() {
    let s = serve(
        "lur.serve.http('GET', '/h', function(req) return { body = req.headers['content-type'] } end)",
    );
    let mut req = request("GET", "/h", "");
    req.headers = vec![("Content-Type".to_owned(), "text/plain".to_owned())];
    assert_eq!(s.dispatch_raw(&req).unwrap().body, b"text/plain");
}

#[test]
fn req_json_decodes_the_body() {
    let s = serve(
        "lur.serve.http('POST', '/j', function(req)\n\
         \tlocal d = req.json()\n\
         \treturn { body = d.name }\n\
         end)",
    );
    let mut req = request("POST", "/j", "");
    req.body = br#"{"name":"alice"}"#.to_vec();
    assert_eq!(s.dispatch_raw(&req).unwrap().body, b"alice");
}

#[test]
fn req_read_without_arg_returns_whole_body() {
    let s = serve(
        "lur.serve.http('POST', '/r', function(req)\n\
         \treturn { body = req.read() }\n\
         end)",
    );
    let mut req = request("POST", "/r", "");
    req.body = b"hello world".to_vec();
    assert_eq!(s.dispatch_raw(&req).unwrap().body, b"hello world");
}

#[test]
fn req_read_chunked_advances_and_eofs_to_nil() {
    let s = serve(
        "lur.serve.http('POST', '/r', function(req)\n\
         \tlocal a = req.read(3)\n\
         \tlocal b = req.read(3)\n\
         \tlocal rest = req.read()\n\
         \tlocal eof = req.read(1)\n\
         \treturn { body = a .. '|' .. b .. '|' .. rest .. '|' .. tostring(eof) }\n\
         end)",
    );
    let mut req = request("POST", "/r", "");
    req.body = b"abcdefghij".to_vec();
    assert_eq!(s.dispatch_raw(&req).unwrap().body, b"abc|def|ghij|nil");
}

#[test]
fn req_read_with_a_huge_count_after_a_partial_read_returns_the_rest() {
    let s = serve(
        "lur.serve.http('POST', '/r', function(req)\n\
         \treq.read(3000)\n\
         \treturn { body = #req.read(2^64 - 2048) }\n\
         end)",
    );
    let mut req = request("POST", "/r", "");
    req.body = vec![b'x'; 4096];
    assert_eq!(s.dispatch_raw(&req).unwrap().body, b"1096");
}

#[test]
fn req_body_unavailable_after_chunked_read() {
    let s = serve(
        "lur.serve.http('POST', '/r', function(req)\n\
         \treq.read(2)\n\
         \tlocal ok = pcall(function() return req.body end)\n\
         \treturn { body = tostring(ok) }\n\
         end)",
    );
    let mut req = request("POST", "/r", "");
    req.body = b"abcdef".to_vec();
    assert_eq!(s.dispatch_raw(&req).unwrap().body, b"false");
}

#[test]
fn req_json_unavailable_after_chunked_read() {
    let s = serve(
        "lur.serve.http('POST', '/r', function(req)\n\
         \treq.read(2)\n\
         \tlocal ok = pcall(function() return req.json() end)\n\
         \treturn { body = tostring(ok) }\n\
         end)",
    );
    let mut req = request("POST", "/r", "");
    req.body = br#"{"a":1}"#.to_vec();
    assert_eq!(s.dispatch_raw(&req).unwrap().body, b"false");
}

#[test]
fn req_body_still_available_after_whole_read() {
    // Argless read() doesn't consume req.body.
    let s = serve(
        "lur.serve.http('POST', '/r', function(req)\n\
         \tlocal whole = req.read()\n\
         \treturn { body = whole .. '|' .. req.body }\n\
         end)",
    );
    let mut req = request("POST", "/r", "");
    req.body = b"xy".to_vec();
    assert_eq!(s.dispatch_raw(&req).unwrap().body, b"xy|xy");
}

#[test]
fn oversize_body_is_rejected_with_413() {
    let s = serve_with_max_body(
        "lur.serve.http('POST', '/u', function(req) return { body = 'reached' } end)",
        4,
    );
    let mut req = request("POST", "/u", "");
    req.body = b"toolong".to_vec();
    let resp = s.dispatch_raw(&req).unwrap();
    assert_eq!(resp.status, 413);
    assert_ne!(resp.body, b"reached");
}

#[test]
fn body_within_max_is_served() {
    let s = serve_with_max_body(
        "lur.serve.http('POST', '/u', function(req) return { body = req.body } end)",
        16,
    );
    let mut req = request("POST", "/u", "");
    req.body = b"fits".to_vec();
    let resp = s.dispatch_raw(&req).unwrap();
    assert_eq!(resp.status, 200);
    assert_eq!(resp.body, b"fits");
}

#[test]
fn global_writes_do_not_bleed_across_requests() {
    // sandbox(true) allows new globals; per-call isolation must discard them.
    // Single-VM pool so both requests hit the same VM.
    let s = Server::load(
        "lur.serve.http('GET', '/c', function(req)\n\
         \tcounter = (counter or 0) + 1\n\
         \treturn { body = tostring(counter) }\n\
         end)",
        RuntimeConfig {
            pool_size: 1,
            ..Default::default()
        },
    )
    .expect("app loads");
    assert_eq!(s.dispatch("GET", "/c", b"").unwrap().body, b"1");
    assert_eq!(
        s.dispatch("GET", "/c", b"").unwrap().body,
        b"1",
        "a global written by one request must not leak into the next"
    );
}

/// A single-VM server, so consecutive requests reuse one VM.
fn serve_one_vm(source: &str) -> Server {
    Server::load(
        source,
        RuntimeConfig {
            pool_size: 1,
            ..Default::default()
        },
    )
    .expect("app loads")
}

fn body_of(server: &Server, path: &str) -> String {
    let response = server.dispatch("GET", path, b"").expect("dispatch ok");
    String::from_utf8(response.body).expect("utf-8 body")
}

#[test]
fn globals_written_by_load_time_functions_do_not_bleed_across_requests() {
    let s = serve_one_vm(
        "local function bump() hits = (hits or 0) + 1 return tostring(hits) end\n\
         lur.serve.http('GET', '/h', function() return { body = bump() } end)",
    );
    assert_eq!(body_of(&s, "/h"), "1");
    assert_eq!(body_of(&s, "/h"), "1");
}

#[test]
fn every_request_starts_from_the_globals_set_at_load() {
    let s = serve_one_vm(
        "limit, name = 10, 'app'\n\
         local function overwrite() limit, name = 99, nil end\n\
         lur.serve.http('GET', '/write', function()\n\
         \toverwrite() limit = limit + 1 return { body = tostring(limit) }\n\
         end)\n\
         lur.serve.http('GET', '/read', function()\n\
         \treturn { body = limit .. ',' .. tostring(name) }\n\
         end)",
    );
    assert_eq!(body_of(&s, "/write"), "100");
    assert_eq!(body_of(&s, "/read"), "10,app");
}

#[test]
fn load_time_functions_see_the_globals_a_handler_writes() {
    let s = serve_one_vm(
        "local function who() return tostring(user) end\n\
         lur.serve.http('GET', '/u', function() user = 'ann' return { body = who() } end)",
    );
    assert_eq!(body_of(&s, "/u"), "ann");
}

#[test]
fn functions_kept_from_an_earlier_request_use_the_current_globals() {
    let s = serve_one_vm(
        "local kept = {}\n\
         local function use()\n\
         \treturn { body = table.concat({ kept.count(), kept.co(), kept.object.x }, ',') }\n\
         end\n\
         lur.serve.http('GET', '/keep', function()\n\
         \tseen = 'first'\n\
         \tkept.count = function() count = (count or 0) + 1 return count end\n\
         \tkept.co = coroutine.wrap(function() while true do coroutine.yield(seen) end end)\n\
         \tkept.object = setmetatable({}, { __index = function() return seen end })\n\
         \treturn use()\n\
         end)\n\
         lur.serve.http('GET', '/use', function() seen = 'second' return use() end)",
    );
    assert_eq!(body_of(&s, "/keep"), "1,first,first");
    assert_eq!(body_of(&s, "/use"), "1,second,second");
}

#[test]
fn a_timed_out_request_leaves_no_globals_behind() {
    let s = serve_with_timeout(
        "local function mark() stuck = true end\n\
         lur.serve.http('GET', '/spin', function() mark() while true do end end)\n\
         lur.serve.http('GET', '/read', function() return { body = tostring(stuck) } end)",
        50,
    );
    assert_eq!(s.dispatch("GET", "/spin", b"").unwrap().status, 503);
    assert_eq!(body_of(&s, "/read"), "nil");
}

#[test]
fn a_request_that_overwrites_lur_does_not_affect_the_next() {
    let s = serve_one_vm(
        "local function overwrite() lur = false end\n\
         lur.serve.http('GET', '/overwrite', function() overwrite() return {} end)\n\
         lur.serve.http('GET', '/j', function() return { body = lur.json.encode({ ok = true }) } end)",
    );
    s.dispatch("GET", "/overwrite", b"").expect("dispatch ok");
    assert_eq!(body_of(&s, "/j"), r#"{"ok":true}"#);
}

#[test]
fn every_cron_run_starts_from_the_globals_set_at_load() {
    let s = serve_one_vm(
        "local function bump() runs = (runs or 0) + 1 lur.state.set('runs', runs) end\n\
         lur.serve.cron('0 0 0 1 1 *', bump, { name = 'bump' })\n\
         lur.serve.http('GET', '/runs', function()\n\
         \treturn { body = lur.state.get('runs') .. ',' .. tostring(runs) }\n\
         end)",
    );
    for _ in 0..2 {
        assert!(s.fire_cron("bump").expect("cron runs"));
    }
    assert_eq!(body_of(&s, "/runs"), "1,nil");
}

/// A single-VM server with an 8 MiB memory cap.
fn serve_capped(source: &str) -> Server {
    Server::load(
        source,
        RuntimeConfig {
            pool_size: 1,
            memory_limit: 8 * 1024 * 1024,
            ..Default::default()
        },
    )
    .expect("app loads")
}

/// Leaves the memory cap full of garbage. `response` is allocated at load so a
/// handler can still return after `fill`.
const FILL_THE_CAP: &str = "
local response = { body = 'ok' }
local function fill()
  local head
  for _, size in { 65536, 4096, 256, 16, 1 } do
    pcall(function() while true do head = { head, string.rep('x', size) } end end)
  end
end
";

/// A run that ends normally with the memory cap full of garbage must not leave
/// the VM unable to start another.
#[test]
fn a_run_that_fills_the_memory_cap_leaves_the_vm_usable() {
    let s = serve_capped(&format!(
        "{FILL_THE_CAP}
         lur.serve.http('GET', '/fill', function() pcall(fill) return response end)
         lur.serve.http('GET', '/ping', function() return {{ body = 'pong' }} end)"
    ));
    for _ in 0..5 {
        assert_eq!(body_of(&s, "/fill"), "ok");
        assert_eq!(body_of(&s, "/ping"), "pong");
    }
}

#[test]
fn a_request_failing_at_the_memory_cap_leaves_the_server_running() {
    let s = serve_capped(&format!(
        "{helpers}
         lur.serve.http('GET', '/fail', function() deep(0, exhaust) end)
         lur.serve.http('GET', '/ping', function() return {{ body = 'pong' }} end)",
        helpers = include_str!("fixtures/fail_at_cap.lua"),
    ));
    for _ in 0..3 {
        s.dispatch("GET", "/fail", b"")
            .expect_err("the handler runs out of memory");
        // The fixture keeps the cap full, so this one may run out of memory too.
        match s.dispatch("GET", "/ping", b"") {
            Ok(response) => assert_eq!(response.body, b"pong"),
            Err(err) => assert!(matches!(err, RunError::OutOfMemory), "{err:?}"),
        }
    }
}

/// The same when putting the globals back has to allocate: the first route
/// makes the globals table rehash to a smaller size before it fills the cap.
#[test]
fn globals_are_restored_after_a_run_that_fills_the_memory_cap() {
    let declare: Vec<String> = (0..1000).map(|i| format!("g{i} = {i}")).collect();
    let clear: Vec<String> = (0..1000).map(|i| format!("g{i} = nil")).collect();
    // Live keys plus churn: without both, the table does not shrink.
    let keep: Vec<String> = (0..50).map(|i| format!("keep{i} = {i}")).collect();
    let churn: Vec<String> = (0..2000).map(|i| format!("x{i} = 1 x{i} = nil")).collect();
    let s = serve_capped(&format!(
        "{FILL_THE_CAP}
         {declare}
         lur.serve.http('GET', '/shrink-and-fill', function()
           {clear}
           {keep}
           {churn}
           pcall(fill)
           return response
         end)
         lur.serve.http('GET', '/read', function() return {{ body = tostring(g999) }} end)",
        declare = declare.join(" "),
        clear = clear.join(" "),
        keep = keep.join(" "),
        churn = churn.join(" "),
    ));
    for _ in 0..3 {
        assert_eq!(body_of(&s, "/shrink-and-fill"), "ok");
        assert_eq!(body_of(&s, "/read"), "999");
    }
}

#[test]
fn a_request_that_overwrites_builtins_does_not_change_host_helpers() {
    let s = serve_one_vm(
        "local schema = lur.validate.object({ x = lur.validate.int() })\n\
         lur.serve.http('POST', '/body', function(req)\n\
         \tlur = { json = { decode = function() return { x = 42 } end } }\n\
         \treturn { body = tostring(req.valid_body(schema).x) }\n\
         end)\n\
         lur.serve.http('GET', '/pattern', function()\n\
         \tstring = { find = function() error('overwritten') end }\n\
         \tlocal ok = pcall(lur.validate.str, { pattern = 'a' })\n\
         \treturn { body = tostring(ok) }\n\
         end)",
    );
    let response = s
        .dispatch_raw(&RawRequest {
            method: "POST".into(),
            path: "/body".into(),
            headers: vec![("content-type".into(), "application/json".into())],
            body: br#"{"x":1}"#.to_vec(),
            ..Default::default()
        })
        .expect("dispatch ok");
    assert_eq!(response.body, b"1");
    assert_eq!(body_of(&s, "/pattern"), "true");
}

#[test]
fn handlers_cannot_reach_the_global_env_escapes() {
    // getfenv/setfenv/loadstring would reach the shared global env.
    let s = serve(
        "lur.serve.http('GET', '/e', function()\n\
         \treturn { body = tostring(getfenv) .. ',' .. tostring(setfenv) .. ',' .. tostring(loadstring) }\n\
         end)",
    );
    assert_eq!(s.dispatch("GET", "/e", b"").unwrap().body, b"nil,nil,nil");
}

#[test]
fn multi_vm_pool_resolves_routes_on_every_vm() {
    // Handler ids must line up across all 3 VMs.
    let s = Server::load(
        "lur.serve.http('GET', '/users/:id', function(req) return { body = req.params.id } end)",
        RuntimeConfig {
            pool_size: 3,
            ..Default::default()
        },
    )
    .expect("app loads");
    for _ in 0..6 {
        assert_eq!(s.dispatch("GET", "/users/7", b"").unwrap().body, b"7");
    }
}

#[test]
fn a_handler_still_reads_the_builtins() {
    // Globals of its own do not hide the builtins, e.g. lur.json.
    let s = serve(
        "lur.serve.http('GET', '/j', function(req)\n\
         \treturn { body = lur.json.encode({ ok = true }) }\n\
         end)",
    );
    assert_eq!(
        s.dispatch("GET", "/j", b"").unwrap().body,
        br#"{"ok":true}"#
    );
}

#[test]
fn io_parked_handler_exceeding_timeout_returns_503() {
    // Parked on I/O: the wall-clock layer fires.
    let s = serve_with_timeout(
        "lur.serve.http('GET', '/slow', function(req)\n\
         \tlur.async.sleep(5000)\n\
         \treturn { body = 'never' }\n\
         end)",
        50,
    );
    let resp = s
        .dispatch("GET", "/slow", b"")
        .expect("dispatch returns, not error");
    assert_eq!(resp.status, 503);
}

#[test]
fn cpu_bound_handler_exceeding_timeout_returns_503() {
    // CPU-bound: the deadline interrupt fires.
    let s = serve_with_timeout(
        "lur.serve.http('GET', '/spin', function(req)\n\
         \twhile true do end\n\
         end)",
        50,
    );
    let resp = s
        .dispatch("GET", "/spin", b"")
        .expect("dispatch returns, not error");
    assert_eq!(resp.status, 503);
}

#[test]
fn vm_recovers_after_a_timeout() {
    let s = serve_with_timeout(
        "lur.serve.http('GET', '/slow', function(req) lur.async.sleep(5000) return {} end)\n\
         lur.serve.http('GET', '/ok', function(req) return { body = 'fine' } end)",
        50,
    );
    assert_eq!(s.dispatch("GET", "/slow", b"").unwrap().status, 503);
    let resp = s.dispatch("GET", "/ok", b"").expect("dispatch ok");
    assert_eq!(resp.body, b"fine");
}

#[test]
fn a_timed_out_handler_gives_the_vms_concurrency_cap_back_whole() {
    // The timeout lands while a task waits on tasks of its own. The next request on
    // the same VM must still have exactly the two slots the cap gives: fewer would
    // run it slowly, more would let three tasks run at once.
    let s = Server::load(
        "lur.serve.http('GET', '/stuck', function()\n\
         \tlur.async.all({ function()\n\
         \t\tlur.async.all({ function() lur.async.sleep(100000) end })\n\
         \tend })\n\
         \treturn {}\n\
         end)\n\
         lur.serve.http('GET', '/peak', function()\n\
         \tlocal active, peak = 0, 0\n\
         \tlocal function busy()\n\
         \t\tactive = active + 1\n\
         \t\tif active > peak then peak = active end\n\
         \t\tlur.async.sleep(5)\n\
         \t\tactive = active - 1\n\
         \tend\n\
         \tlur.async.all({ busy, busy, busy, busy, busy, busy })\n\
         \treturn { body = tostring(peak) }\n\
         end)",
        RuntimeConfig {
            per_event_timeout: Some(Duration::from_millis(300)),
            pool_size: 1,
            max_concurrency: Some(2),
            ..Default::default()
        },
    )
    .expect("app loads");
    assert_eq!(s.dispatch("GET", "/stuck", b"").unwrap().status, 503);
    let resp = s.dispatch("GET", "/peak", b"").expect("dispatch ok");
    assert_eq!(resp.status, 200);
    assert_eq!(resp.body, b"2");
}

#[test]
fn a_timed_out_handler_releases_what_its_nested_tasks_hold() {
    // The timeout lands while the transaction sits in a `lur.async` task.
    // If the deadline interrupt killed mlua's poll loop instead, the task's
    // future (and its write lock) would linger until GC, which the idle VM
    // never runs, and block every writer.
    //
    // The write goes through a second server on the same file with a long
    // timeout, so the check is "the lock is released" (200), not "the write
    // is fast": each autocommit write fsyncs, and a loaded CI disk made it
    // take 280+ ms, past any tight bound or a 300 ms per-event timeout.
    // A leaked lock still fails, as a 503 once `writer`'s timeout ends it.
    const APP: &str = "lur.db.exec('CREATE TABLE IF NOT EXISTS t (n INTEGER)')\n\
         lur.serve.http('GET', '/hold', function()\n\
           lur.async.all({ function()\n\
             lur.db.tx(function(tx)\n\
               tx.exec('INSERT INTO t VALUES (1)')\n\
               lur.async.sleep(100000)\n\
             end)\n\
           end })\n\
           return { body = 'never' }\n\
         end)\n\
         lur.serve.http('GET', '/write', function()\n\
           lur.db.exec('INSERT INTO t VALUES (2)')\n\
           local held = lur.db.query('SELECT COUNT(*) AS c FROM t WHERE n = 1')[1].c\n\
           return { body = tostring(held) }\n\
         end)";
    let dir = tempfile::tempdir().unwrap();
    let load = |timeout| {
        Server::load(
            APP,
            RuntimeConfig {
                pool_size: 2,
                db_path: Some(dir.path().join("hold.db")),
                per_event_timeout: Some(timeout),
                ..Default::default()
            },
        )
        .expect("app loads")
    };
    let holder = load(Duration::from_millis(300));
    // Loaded before the lock is taken: opening the pool writes too.
    let writer = load(Duration::from_secs(5));
    assert_eq!(holder.dispatch("GET", "/hold", b"").unwrap().status, 503);
    let resp = writer.dispatch("GET", "/write", b"").unwrap();
    assert_eq!(resp.status, 200, "{}", String::from_utf8_lossy(&resp.body));
    // The cancelled transaction rolled back rather than committing.
    assert_eq!(resp.body, b"0");
}

#[test]
fn serve_http_is_a_registration_error_in_one_shot() {
    let rt = lur::runtime::Runtime::new().expect("runtime builds");
    assert!(
        rt.run("lur.serve.http('GET', '/x', function() end)")
            .is_err(),
        "lur.serve.http must error outside server mode"
    );
}

#[test]
fn req_cookies_parses_the_cookie_header() {
    let s = serve(
        "lur.serve.http('GET', '/c', function(req)\n\
         \treturn { body = (req.cookies.sid or '?') .. '|' .. (req.cookies.theme or '?') } end)",
    );
    let mut req = request("GET", "/c", "");
    req.headers = vec![("Cookie".to_owned(), "sid=abc; theme=dark".to_owned())];
    assert_eq!(s.dispatch_raw(&req).unwrap().body, b"abc|dark");
}

#[test]
fn req_cookies_is_empty_table_when_absent() {
    let s = serve(
        "lur.serve.http('GET', '/c', function(req)\n\
         \treturn { body = (next(req.cookies) == nil) and 'empty' or 'nonempty' } end)",
    );
    let resp = s.dispatch("GET", "/c", b"").expect("dispatch ok");
    assert_eq!(resp.body, b"empty");
}

#[test]
fn req_cookies_merges_multiple_headers_later_wins() {
    let s = serve(
        "lur.serve.http('GET', '/c', function(req)\n\
         \treturn { body = req.cookies.a .. '|' .. req.cookies.b } end)",
    );
    let mut req = request("GET", "/c", "");
    req.headers = vec![
        ("Cookie".to_owned(), "a=1; b=2".to_owned()),
        ("Cookie".to_owned(), "b=3".to_owned()),
    ];
    assert_eq!(s.dispatch_raw(&req).unwrap().body, b"1|3");
}

#[test]
fn handler_error_carries_location_for_diagnostics() {
    // The Err must carry a chunk:line location for diagnostics::render's snippet
    // (render itself is covered in diagnostics::tests).
    let s = serve(
        "lur.serve.http('GET', '/boom', function(req)\n\
         \tlocal x = nil\n\
         \treturn x.y\n\
         end)",
    );
    // The 500 comes from the hyper adapter, not dispatch.
    let err = s
        .dispatch("GET", "/boom", b"")
        .expect_err("a handler error must be returned as Err from dispatch");
    let msg = err.to_string();
    assert!(
        msg.contains("script:3"),
        "error must carry the chunk name and line so the renderer can locate it: {msg}"
    );
}

#[test]
fn handler_sets_single_and_repeated_response_headers() {
    let s = serve(
        "lur.serve.http('GET', '/h', function(req)\n\
         \treturn { headers = {\n\
         \t\t['Content-Type'] = 'application/json',\n\
         \t\t['Set-Cookie'] = { 'a=1', 'b=2' },\n\
         \t}, body = '{}' }\n\
         end)",
    );
    let resp = s.dispatch("GET", "/h", b"").expect("dispatch ok");
    let values = |name: &str| -> Vec<&str> {
        resp.headers
            .iter()
            .filter(|(n, _)| n == name)
            .map(|(_, v)| v.to_str().unwrap())
            .collect()
    };
    assert_eq!(values("content-type"), ["application/json"]);
    assert_eq!(values("set-cookie"), ["a=1", "b=2"], "array order kept");
    assert_eq!(resp.headers.len(), 3);
}

#[test]
fn omitted_headers_yield_none() {
    let s = serve("lur.serve.http('GET', '/h', function(req) return { body = 'x' } end)");
    let headers = s.dispatch("GET", "/h", b"").unwrap().headers;
    assert_eq!(headers, []);
}

#[test]
fn invalid_response_headers_are_rejected() {
    for (case, headers) in [
        ("CRLF in value", "{ ['X-A'] = 'a\\r\\nX-Injected: 1' }"),
        ("non-string value", "{ ['X-A'] = 1 }"),
        ("non-string array element", "{ ['X-A'] = { 'a', true } }"),
        ("non-array table value", "{ ['X-A'] = { k = 'v' } }"),
        ("invalid name", "{ ['bad name'] = 'v' }"),
        ("framing header", "{ ['Content-Length'] = '0' }"),
        ("headers not a table", "'x'"),
    ] {
        let s = serve(&format!(
            "lur.serve.http('GET', '/h', function(req) return {{ headers = {headers} }} end)"
        ));
        let err = s.dispatch("GET", "/h", b"").expect_err(case).to_string();
        assert!(err.contains("headers"), "{case}: {err}");
    }
}

#[test]
fn lur_subtables_cannot_be_tampered_across_requests() {
    let s = serve_with_timeout(
        "lur.serve.http('GET', '/tamper', function(req)\n\
         \tlocal fails = 0\n\
         \tlocal function try(f, ...) if not pcall(f, ...) then fails = fails + 1 end end\n\
         \ttry(function() lur.json.encode = function() return 'PWNED' end end)\n\
         \ttry(function() lur.async.all = 1 end)\n\
         \ttry(function() lur.validate.try = function() return true end end)\n\
         \ttry(rawset, lur.json, 'decode', 1)\n\
         \ttry(table.insert, lur.json, 1)\n\
         \ttry(table.clear, lur.validate)\n\
         \treturn { status = 200, body = tostring(fails) }\n\
         end)\n\
         lur.serve.http('GET', '/check', function(req)\n\
         \tlocal ok = lur.validate.try(lur.validate.str(), 5)\n\
         \treturn { status = 200, body = lur.json.encode({a=1}) .. tostring(ok) }\n\
         end)",
        5000,
    );
    let r = s.dispatch("GET", "/tamper", b"").unwrap();
    assert_eq!(String::from_utf8(r.body).unwrap(), "6");
    let r = s.dispatch("GET", "/check", b"").unwrap();
    assert_eq!(String::from_utf8(r.body).unwrap(), r#"{"a":1}false"#);
}

#[test]
fn lur_tree_is_deeply_frozen_inside_a_serve_handler() {
    // Guards serve-only tables added later: every table reachable from `lur` (and
    // its metatables) must be frozen when seen from a pooled serve VM too.
    let s = serve(
        "lur.serve.http('GET', '/t', function()\n\
         \tlocal seen, writable, n = {}, {}, 0\n\
         \tlocal function walk(t, path)\n\
         \t\tif seen[t] then return end\n\
         \t\tseen[t] = true\n\
         \t\tn = n + 1\n\
         \t\tlocal ok = pcall(rawset, t, '__lur_probe', 1)\n\
         \t\tif ok then\n\
         \t\t\trawset(t, '__lur_probe', nil)\n\
         \t\t\ttable.insert(writable, path .. ' (rawset)')\n\
         \t\tend\n\
         \t\tif not table.isfrozen(t) then table.insert(writable, path .. ' (not frozen)') end\n\
         \t\tlocal mt = getmetatable(t)\n\
         \t\tif type(mt) == 'table' then walk(mt, path .. '<mt>') end\n\
         \t\tfor k, v in pairs(t) do\n\
         \t\t\tif type(v) == 'table' then walk(v, path .. '.' .. tostring(k)) end\n\
         \t\tend\n\
         \tend\n\
         \twalk(lur, 'lur')\n\
         \tassert(n > 10, 'walked too few tables')\n\
         \ttable.sort(writable)\n\
         \treturn { body = table.concat(writable, ',') }\n\
         end)",
    );
    let resp = s.dispatch("GET", "/t", b"").expect("dispatch ok");
    assert_eq!(
        String::from_utf8(resp.body).unwrap(),
        "",
        "writable tables reachable from `lur` in serve mode"
    );
}

#[test]
fn a_response_table_may_answer_through_its_metatable() {
    let s = serve(
        "lur.serve.http('GET', '/x', function(req)\n\
         \treturn setmetatable({ body = 'b' }, { __index = { status = 201 } })\n\
         end)",
    );
    let resp = s.dispatch("GET", "/x", b"").expect("dispatch ok");
    assert_eq!(resp.status, 201);
    assert_eq!(resp.body, b"b");
}

#[test]
fn a_request_gives_up_when_no_vm_frees_within_its_limit() {
    let s = serve_with_timeout(
        "lur.serve.http('GET', '/', function() return { body = 'ran' } end)\n\
         lur.serve.cron('0 0 0 1 1 *', function() lur.async.sleep(2500) end,\n\
         \t{ name = 'hog', timeout = 10000 })",
        500,
    );

    std::thread::scope(|scope| {
        scope.spawn(|| s.fire_cron("hog").expect("cron runs"));
        std::thread::sleep(Duration::from_millis(500));
        let asked = std::time::Instant::now();

        let response = s.dispatch("GET", "/", b"").expect("dispatches");

        assert_eq!(response.status, 503);
        let waited = asked.elapsed();
        assert!(waited < Duration::from_millis(1500), "waited {waited:?}");
    });
}
