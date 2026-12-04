//! End-to-end test for `lur serve`: spawn the real binary, bind a port, and
//! drive it with a raw HTTP/1.1 request.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command};
use std::time::{Duration, Instant};

/// Grab an ephemeral port, then release it so the child can bind it.
fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

/// Connect with retries until the server is accepting, or panic after a budget.
fn wait_until_up(addr: &str) -> TcpStream {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Ok(stream) = TcpStream::connect(addr) {
            return stream;
        }
        assert!(Instant::now() < deadline, "server never came up at {addr}");
        std::thread::sleep(Duration::from_millis(25));
    }
}

/// Kill the child on drop so a failed assertion doesn't leak the process.
struct Reaper(Child);
impl Reaper {
    fn pid(&self) -> u32 {
        self.0.id()
    }

    /// Poll for the child to exit within `budget`, returning its status.
    fn wait_within(&mut self, budget: Duration) -> Option<std::process::ExitStatus> {
        let deadline = Instant::now() + budget;
        loop {
            match self.0.try_wait() {
                Ok(Some(status)) => return Some(status),
                Ok(None) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(20));
                }
                _ => return None,
            }
        }
    }
}
impl Drop for Reaper {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// SIGTERM via `kill`, avoiding a signal crate.
fn send_sigterm(pid: u32) {
    Command::new("kill")
        .arg("-TERM")
        .arg(pid.to_string())
        .status()
        .expect("send SIGTERM");
}

/// Spawn `lur serve` on a fresh port; keep the returned tempdir alive.
fn spawn_server(app_src: &str) -> (String, Reaper, tempfile::TempDir) {
    spawn_server_args(app_src, &[])
}

/// As [`spawn_server`], with extra CLI arguments (e.g. `--pool-size`).
fn spawn_server_args(app_src: &str, extra: &[&str]) -> (String, Reaper, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path().join("app.lua");
    std::fs::write(&app, app_src).unwrap();

    let addr = format!("127.0.0.1:{}", free_port());
    let bin = assert_cmd::cargo::cargo_bin("lur");
    let child = Command::new(bin)
        .arg("serve")
        .arg("--bind")
        .arg(&addr)
        .args(extra)
        .arg(&app)
        .spawn()
        .expect("spawn lur serve");
    (addr, Reaper(child), dir)
}

/// Send a raw request and read the whole response (server closes on `Connection: close`).
fn round_trip(addr: &str, request: &str) -> String {
    let mut stream = wait_until_up(addr);
    stream.write_all(request.as_bytes()).unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    response
}

#[test]
fn serve_answers_an_http_request() {
    let (addr, _reaper, _dir) = spawn_server(
        "lur.serve.http('GET', '/ping', function(req)\n\
         \treturn { status = 200, body = 'pong' }\n\
         end)",
    );

    let response = round_trip(
        &addr,
        "GET /ping HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );

    assert!(
        response.starts_with("HTTP/1.1 200"),
        "status line: {response:?}"
    );
    assert!(response.contains("pong"), "body missing: {response:?}");
}

#[test]
fn serve_threads_param_query_and_header_to_the_handler() {
    let (addr, _reaper, _dir) = spawn_server(
        "lur.serve.http('GET', '/users/:id', function(req)\n\
         \treturn { body = req.params.id .. ' ' .. req.query.q .. ' ' .. req.headers['x-test'] }\n\
         end)",
    );

    let response = round_trip(
        &addr,
        "GET /users/99?q=hi HTTP/1.1\r\nHost: localhost\r\nX-Test: yo\r\nConnection: close\r\n\r\n",
    );

    assert!(
        response.starts_with("HTTP/1.1 200"),
        "status line: {response:?}"
    );
    assert!(
        response.ends_with("99 hi yo"),
        "body should echo param/query/header: {response:?}"
    );
}

#[test]
fn cron_fires_on_schedule_over_http() {
    // A 1s cron bumps a kv counter that an HTTP route reads back.
    let db_dir = tempfile::tempdir().unwrap();
    let db = db_dir.path().join("cron.db");
    let (addr, _reaper, _dir) = spawn_server_args(
        "lur.serve.cron('* * * * * *', function()\n\
         \tlocal n = (tonumber(lur.kv.get('c')) or 0) + 1\n\
         \tlur.kv.set('c', tostring(n))\n\
         end)\n\
         lur.serve.http('GET', '/c', function() return { body = lur.kv.get('c') or '0' } end)",
        &["--db", db.to_str().unwrap()],
    );
    drop(wait_until_up(&addr));

    std::thread::sleep(Duration::from_millis(3500));
    let response = round_trip(
        &addr,
        "GET /c HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );

    let body = response.rsplit("\r\n\r\n").next().unwrap_or("").trim();
    let count: i32 = body.parse().unwrap_or(0);
    assert!(
        count >= 2,
        "a 1s cron should have fired at least twice in ~3.5s, got {count} ({response:?})"
    );
}

#[test]
fn handler_exceeding_per_event_timeout_returns_503_over_http() {
    let (addr, _reaper, _dir) = spawn_server_args(
        "lur.serve.http('GET', '/slow', function(req)\n\
         \tlur.async.sleep(5000)\n\
         \treturn { body = 'never' }\n\
         end)",
        &["--timeout", "50ms"],
    );

    let response = round_trip(
        &addr,
        "GET /slow HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );

    assert!(
        response.starts_with("HTTP/1.1 503"),
        "a timed-out handler should yield 503: {response:?}"
    );
}

#[test]
fn oversize_body_is_rejected_with_413_over_http() {
    let (addr, _reaper, _dir) = spawn_server_args(
        "lur.serve.http('POST', '/u', function(req) return { body = 'reached' } end)",
        &["--max-body", "4"],
    );

    let body = "toolong"; // 7 bytes > 4
    let request = format!(
        "POST /u HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len(),
        body
    );
    let response = round_trip(&addr, &request);

    assert!(
        response.starts_with("HTTP/1.1 413"),
        "an oversize body should yield 413: {response:?}"
    );
    assert!(
        !response.contains("reached"),
        "the handler must not run for an oversize body: {response:?}"
    );
}

#[test]
fn oversize_chunked_body_is_rejected_with_413_over_http() {
    // No Content-Length to check up front: the cap must hold while reading.
    let (addr, _reaper, _dir) = spawn_server_args(
        "lur.serve.http('POST', '/u', function(req) return { body = 'reached' } end)",
        &["--max-body", "4"],
    );
    let chunk = "x".repeat(64);
    let request = format!(
        "POST /u HTTP/1.1\r\nHost: localhost\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n{:x}\r\n{chunk}\r\n0\r\n\r\n",
        chunk.len()
    );
    let response = round_trip(&addr, &request);

    assert!(response.starts_with("HTTP/1.1 413"), "{response:?}");
    assert!(!response.contains("reached"), "{response:?}");
}

#[test]
fn sigterm_closes_idle_keep_alive_connections_promptly() {
    // The default grace is 10 s; an idle keep-alive client must not make the
    // server wait for it.
    let (addr, mut reaper, _dir) =
        spawn_server("lur.serve.http('GET', '/ping', function() return { body = 'pong' } end)");
    let mut stream = wait_until_up(&addr);
    stream
        .write_all(b"GET /ping HTTP/1.1\r\nHost: x\r\n\r\n")
        .unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let mut seen = Vec::new();
    let mut buf = [0u8; 256];
    while !seen.ends_with(b"pong") {
        let n = stream.read(&mut buf).expect("read the response");
        assert!(n > 0, "connection closed early: {seen:?}");
        seen.extend_from_slice(&buf[..n]);
    }

    // The connection is now idle but open.
    send_sigterm(reaper.pid());
    let status = reaper
        .wait_within(Duration::from_secs(3))
        .expect("an idle keep-alive connection must not hold up shutdown");
    assert!(status.success(), "{status:?}");
}

#[test]
fn sigterm_drains_in_flight_request_then_exits_cleanly() {
    // SIGTERM mid-request: the request completes, then the process exits 0.
    let (addr, mut reaper, _dir) = spawn_server(
        "lur.serve.http('GET', '/slow', function()\n\
         \tlur.async.sleep(400)\n\
         \treturn { body = 'drained' }\n\
         end)",
    );
    let mut stream = wait_until_up(&addr);
    stream
        .write_all(b"GET /slow HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n")
        .unwrap();

    std::thread::sleep(Duration::from_millis(120));
    send_sigterm(reaper.pid());

    let mut resp = String::new();
    stream.read_to_string(&mut resp).unwrap();
    assert!(
        resp.contains("drained"),
        "in-flight request should drain to completion: {resp:?}"
    );

    let status = reaper
        .wait_within(Duration::from_secs(5))
        .expect("server should exit after draining");
    assert!(
        status.success(),
        "graceful shutdown should exit 0, got {status:?}"
    );
}

#[test]
fn pool_serves_concurrent_requests_in_parallel() {
    // 2-VM pool: two 200ms requests finish in ~200ms, not ~400ms.
    let (addr, _reaper, _dir) = spawn_server_args(
        "lur.serve.http('GET', '/slow', function(req)\n\
         \tlur.async.sleep(200)\n\
         \treturn { body = 'done' }\n\
         end)",
        &["--pool-size", "2"],
    );
    drop(wait_until_up(&addr));

    let request = "GET /slow HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n";
    let start = Instant::now();
    let threads: Vec<_> = (0..2)
        .map(|_| {
            let addr = addr.clone();
            std::thread::spawn(move || round_trip(&addr, request))
        })
        .collect();
    for t in threads {
        let resp = t.join().unwrap();
        assert!(resp.contains("done"), "handler response: {resp:?}");
    }
    let elapsed = start.elapsed();

    assert!(
        elapsed < Duration::from_millis(350),
        "two 200ms requests on a 2-VM pool should overlap, took {elapsed:?}"
    );
}

#[test]
fn serve_writes_handler_response_headers() {
    let (addr, _reaper, _dir) = spawn_server(
        "lur.serve.http('GET', '/h', function(req)\n\
         \treturn { headers = { ['Content-Type'] = 'text/plain', ['Set-Cookie'] = { 'a=1', 'b=2' } }, body = 'ok' }\n\
         end)\n\
         lur.serve.http('GET', '/bad', function(req)\n\
         \treturn { headers = { ['X-A'] = 'a\\r\\nX-Injected: 1' }, body = 'no' }\n\
         end)",
    );
    let request = |path: &str| {
        round_trip(
            &addr,
            &format!("GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"),
        )
    };

    let ok = request("/h").to_ascii_lowercase();
    assert!(ok.starts_with("http/1.1 200"), "{ok:?}");
    assert!(ok.contains("\r\ncontent-type: text/plain\r\n"), "{ok:?}");
    assert!(ok.contains("\r\nset-cookie: a=1\r\n"), "{ok:?}");
    assert!(ok.contains("\r\nset-cookie: b=2\r\n"), "{ok:?}");

    // CRLF in a value is a 500, never a split response.
    let bad = request("/bad");
    assert!(bad.starts_with("HTTP/1.1 500"), "{bad:?}");
    assert!(!bad.contains("X-Injected"), "{bad:?}");
}

#[test]
fn serve_keeps_answering_when_its_log_output_is_a_closed_pipe() {
    // `lur serve app.lua 2>&1 | head`, after `head` has gone. A failed log write must not
    // take the process (or the request that logged) down with it.
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path().join("app.lua");
    std::fs::write(
        &app,
        "lur.serve.http('GET', '/', function() error('boom') end)",
    )
    .unwrap();
    let addr = format!("127.0.0.1:{}", free_port());
    let mut child = Command::new(assert_cmd::cargo::cargo_bin("lur"))
        .arg("serve")
        .arg("--bind")
        .arg(&addr)
        .arg(&app)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn lur serve");
    drop(child.stdout.take());
    drop(child.stderr.take());
    let _reaper = Reaper(child);

    let response = round_trip(
        &addr,
        "GET / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
    );

    assert!(
        response.starts_with("HTTP/1.1 500"),
        "status line: {response:?}"
    );
}
