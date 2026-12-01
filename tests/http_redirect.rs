//! `lur.http` redirects: what each hop sends, and when a chain stops.

use std::fmt::Write;
use std::sync::Arc;
use std::time::Duration;

use lur::policy::Policy;
use lur::runtime::{Runtime, RuntimeConfig};
use wiremock::{Request, ResponseTemplate};

mod common;
use common::Server;

/// The request as the server saw it, one `name=value` per line.
fn echo(req: &Request) -> ResponseTemplate {
    let mut seen = format!("method={}\npath={}\n", req.method, req.url.path());
    for (name, value) in &req.headers {
        let value = value.to_str().expect("ascii header");
        writeln!(seen, "{name}={value}").expect("write to a String");
    }
    let body = String::from_utf8_lossy(&req.body);
    writeln!(seen, "body={body}").expect("write to a String");
    ResponseTemplate::new(200).set_body_string(seen)
}

fn hop(status: u16, location: &str) -> ResponseTemplate {
    ResponseTemplate::new(status).insert_header("Location", location)
}

/// Redirects each listed path with `status` and echoes every other request.
fn server(status: u16, hops: &[(&'static str, String)]) -> Server {
    let hops = hops.to_vec();
    Server::start(move |req: &Request| {
        match hops.iter().find(|(path, _)| *path == req.url.path()) {
            Some((_, location)) => hop(status, location),
            None => echo(req),
        }
    })
}

fn url(srv: &Server, path: &str) -> String {
    format!("http://127.0.0.1:{}{path}", srv.port())
}

/// Two servers on different ports are two origins.
fn run(script: &str) -> Result<(), String> {
    let policy = Policy::strict()
        .with_net(vec!["127.0.0.1".to_string()])
        .unwrap()
        .allow_private();
    Runtime::with_config(RuntimeConfig {
        policy: Arc::new(policy),
        ..Default::default()
    })
    .expect("runtime builds")
    .run(script)
    .map_err(|e| e.to_string())
}

/// Gets `url` with every origin-bound header, then runs `checks` on the echo,
/// bound to `seen`.
fn run_with_credentials(url: &str, checks: &str) -> Result<(), String> {
    run(&format!(
        "local seen = lur.http.get('{url}', {{ headers = {{\n\
           Authorization = 'Bearer s3cret', Cookie = 'sid=s3cret',\n\
           ['Proxy-Authorization'] = 'Basic s3cret', Host = 'internal.example',\n\
         }} }}).body\n{checks}"
    ))
}

const NOTHING_ORIGIN_BOUND: &str = "assert(not seen:find('s3cret', 1, true), seen)\n\
     assert(not seen:find('authorization=', 1, true), seen)\n\
     assert(not seen:find('internal.example', 1, true), seen)";

#[test]
fn a_cross_origin_hop_gets_no_origin_bound_header() {
    let other = server(302, &[]);
    let origin = server(302, &[("/r", url(&other, "/end"))]);
    run_with_credentials(&url(&origin, "/r"), NOTHING_ORIGIN_BOUND).unwrap();
}

#[test]
fn dropped_headers_stay_dropped_on_later_hops() {
    let other = server(302, &[("/1", "/2".to_string())]);
    let origin = server(302, &[("/r", url(&other, "/1"))]);
    let checks = format!("assert(seen:find('path=/2', 1, true), seen)\n{NOTHING_ORIGIN_BOUND}");
    run_with_credentials(&url(&origin, "/r"), &checks).unwrap();
}

#[test]
fn url_userinfo_does_not_follow_a_chain_to_another_origin() {
    let other = server(302, &[("/1", "/2".to_string())]);
    let origin = server(302, &[("/r", url(&other, "/1"))]);
    let port = origin.port();
    run(&format!(
        "local seen = lur.http.get('http://user:pw@127.0.0.1:{port}/r').body\n\
         assert(seen:find('path=/2', 1, true), seen)\n\
         assert(not seen:find('authorization=', 1, true), seen)\n\
         assert(not seen:find('user:pw', 1, true), seen)"
    ))
    .unwrap();
}

#[test]
fn returning_to_the_origin_does_not_restore_headers() {
    // The origin's location is only known once it listens, so it redirects by
    // query: `/r?<next>`.
    let origin = Server::start(|req: &Request| match req.url.path() {
        "/r" => hop(302, req.url.query().expect("next hop")),
        "/back" => hop(302, "/end"),
        _ => echo(req),
    });
    let other = server(302, &[("/away", url(&origin, "/back"))]);
    let start = format!("{}{}", url(&origin, "/r?"), url(&other, "/away"));
    let checks = format!("assert(seen:find('path=/end', 1, true), seen)\n{NOTHING_ORIGIN_BOUND}");
    run_with_credentials(&start, &checks).unwrap();
}

#[test]
fn same_origin_hops_keep_the_callers_headers() {
    let origin = server(302, &[("/r", "/1".to_string()), ("/1", "/end".to_string())]);
    let checks = "for _, line in ipairs({ 'authorization=Bearer s3cret', 'cookie=sid=s3cret',\n\
           'proxy-authorization=Basic s3cret', 'host=internal.example', 'path=/end' }) do\n\
           assert(seen:find(line, 1, true), line .. ' missing from ' .. seen)\n\
         end";
    run_with_credentials(&url(&origin, "/r"), checks).unwrap();
}

#[test]
fn referer_names_the_previous_hop_only() {
    let other = server(302, &[("/1", "/2".to_string())]);
    let origin = server(302, &[("/r", url(&other, "/1"))]);
    let start = url(&origin, "/r");
    let previous = url(&other, "/1");
    run(&format!(
        "local seen = lur.http.get('{start}').body\n\
         assert(seen:find('referer={previous}\\n', 1, true), seen)"
    ))
    .unwrap();
}

#[test]
fn post_becomes_get_without_a_body_on_301_302_and_303() {
    for status in [301, 302, 303] {
        let origin = server(status, &[("/r", "/end".to_string())]);
        let start = url(&origin, "/r");
        run(&format!(
            "local seen = lur.http.post('{start}', {{ json = {{ a = 1 }} }}).body\n\
             assert(seen:find('method=GET', 1, true), seen)\n\
             assert(seen:find('body=\\n', 1, true), seen)\n\
             assert(not seen:find('content-type=', 1, true), seen)"
        ))
        .unwrap_or_else(|e| panic!("{status}: {e}"));
    }
}

#[test]
fn only_303_rewrites_other_methods() {
    for (status, method) in [(301, "PUT"), (302, "PUT"), (303, "GET")] {
        let origin = server(status, &[("/r", "/end".to_string())]);
        let start = url(&origin, "/r");
        run(&format!(
            "local seen = lur.http.put('{start}', {{ body = 'keep' }}).body\n\
             assert(seen:find('method={method}', 1, true), seen)"
        ))
        .unwrap_or_else(|e| panic!("{status}: {e}"));
    }
}

#[test]
fn status_307_and_308_resend_method_and_body_across_origins() {
    for status in [307, 308] {
        let other = server(status, &[]);
        let origin = server(status, &[("/r", url(&other, "/end"))]);
        let start = url(&origin, "/r");
        run(&format!(
            "local seen = lur.http.post('{start}', {{ json = {{ a = 1 }} }}).body\n\
             assert(seen:find('method=POST', 1, true), seen)\n\
             assert(seen:find('body={{\"a\":1}}', 1, true), seen)\n\
             assert(seen:find('content-type=application/json', 1, true), seen)"
        ))
        .unwrap_or_else(|e| panic!("{status}: {e}"));
    }
}

#[test]
fn a_3xx_that_cannot_be_followed_is_returned() {
    let srv = Server::start(|req: &Request| match req.url.path() {
        "/choices" => hop(300, "/end"),
        "/nowhere" => ResponseTemplate::new(302),
        _ => echo(req),
    });
    for (path, status) in [("/choices", 300), ("/nowhere", 302)] {
        let start = url(&srv, path);
        run(&format!(
            "assert(lur.http.get('{start}').status == {status})"
        ))
        .unwrap_or_else(|e| panic!("{path}: {e}"));
    }
}

#[test]
fn a_chain_stops_after_ten_requests() {
    let srv = server(302, &[("/loop", "/loop".to_string())]);
    let start = url(&srv, "/loop");
    let err = run(&format!("lur.http.get('{start}')")).expect_err("endless chain");
    assert!(err.contains("error following redirect"), "{err}");
    assert!(err.contains("too many redirects"), "{err}");
    assert_eq!(srv.hits(), 10);
}

#[test]
fn a_denied_target_says_why() {
    let srv = server(302, &[("/r", "http://evil.example:9/".to_string())]);
    let start = url(&srv, "/r");
    let err = run(&format!("lur.http.get('{start}')")).expect_err("denied target");
    assert!(err.contains("error following redirect"), "{err}");
    assert!(err.contains("not allowed by the policy"), "{err}");
}

#[test]
fn a_non_http_target_is_an_error() {
    let srv = server(302, &[("/r", "ftp://127.0.0.1/file".to_string())]);
    let start = url(&srv, "/r");
    let err = run(&format!("lur.http.get('{start}')")).expect_err("ftp target");
    assert!(err.contains("not http or https"), "{err}");
}

#[test]
fn opts_timeout_covers_the_whole_chain() {
    let srv = Server::start(|_: &Request| hop(302, "/slow").set_delay(Duration::from_millis(300)));
    let start = url(&srv, "/slow");
    run(&format!("lur.http.get('{start}', {{ timeout = 700 }})")).expect_err("over the budget");
    assert!(srv.hits() <= 3, "{} requests", srv.hits());
}
