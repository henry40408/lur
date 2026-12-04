//! `--timeout` and the standard streams: a peer that sends nothing or reads nothing must not
//! keep the process alive.

#![cfg(unix)]

use std::io::{PipeReader, PipeWriter, Read, Write};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use rustix::io::ioctl_fionbio;

/// Far longer than any script here needs, so reaching it means the run did not end.
const LIMIT: Duration = Duration::from_secs(20);

/// Larger than any pipe buffer.
const FLOOD: &str = "string.rep('x', 4194304)";

/// What a run that ended by itself says, and what one that had to be ended says.
const TIMED_OUT: &str = "lur: script exceeded its time limit\n";
const ENDED: &str = "lur: still running past the time limit, exiting\n";

struct Script {
    _dir: tempfile::TempDir,
    child: Child,
}

/// Run `source` under `--timeout timeout` with all three streams piped and left alone.
fn start(source: &str, timeout: &str) -> Script {
    start_writing_to(source, timeout, Stdio::piped())
}

fn start_writing_to(source: &str, timeout: &str, stdout: Stdio) -> Script {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.lua");
    std::fs::write(&path, source).unwrap();
    let child = Command::new(env!("CARGO_BIN_EXE_lur"))
        .args(["--no-config", "--timeout", timeout])
        .arg(&path)
        .stdin(Stdio::piped())
        .stdout(stdout)
        .stderr(Stdio::piped())
        .spawn()
        .expect("lur starts");
    Script { _dir: dir, child }
}

fn wait_within_limit(child: &mut Child) -> ExitStatus {
    let started = Instant::now();
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status;
        }
        if started.elapsed() > LIMIT {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("still running after {LIMIT:?}");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Everything left in a stream of a process that has ended.
fn read_all(mut stream: impl Read) -> String {
    let mut text = String::new();
    stream.read_to_string(&mut text).unwrap();
    text
}

fn assert_times_out(source: &str) {
    let mut script = start(source, "1s");
    assert_eq!(wait_within_limit(&mut script.child).code(), Some(124));
}

/// The run itself noticed its deadline; the watchdog, which also ends in 124, did not have to.
fn assert_read_times_out(source: &str) {
    let mut script = start(source, "1s");
    assert_eq!(wait_within_limit(&mut script.child).code(), Some(124));
    assert_eq!(read_all(script.child.stderr.take().unwrap()), TIMED_OUT);
}

/// A pipe with no room left, so that anything written to it waits.
fn full_pipe() -> (PipeReader, PipeWriter) {
    let (reader, mut writer) = std::io::pipe().unwrap();
    ioctl_fionbio(&writer, true).unwrap();
    for size in [4096, 1] {
        while writer.write(&[b'.'; 4096][..size]).is_ok() {}
    }
    ioctl_fionbio(&writer, false).unwrap();
    (reader, writer)
}

/// Send `input`, close stdin, and return stdout of a run that must succeed.
fn output_of(source: &str, input: &[u8]) -> Vec<u8> {
    let mut script = start(source, "10s");
    script.child.stdin.take().unwrap().write_all(input).unwrap();
    let mut stdout = script.child.stdout.take().unwrap();
    let reader = std::thread::spawn(move || {
        let mut out = Vec::new();
        stdout.read_to_end(&mut out).unwrap();
        out
    });
    assert_eq!(wait_within_limit(&mut script.child).code(), Some(0));
    reader.join().unwrap()
}

#[test]
fn reading_all_of_a_silent_stdin_times_out() {
    assert_read_times_out("lur.stdin.read()");
}

#[test]
fn reading_some_of_a_silent_stdin_times_out() {
    assert_read_times_out("lur.stdin.read(10)");
}

#[test]
fn reading_lines_of_a_silent_stdin_times_out() {
    assert_read_times_out("for _ in lur.stdin.lines() do end");
}

#[test]
fn catching_the_read_error_does_not_outlive_the_timeout() {
    assert_read_times_out("while true do pcall(lur.stdin.read) end");
}

#[test]
fn writing_to_an_unread_stdout_times_out() {
    assert_times_out(&format!("lur.stdout.write({FLOOD})"));
}

#[test]
fn printing_to_an_unread_stdout_times_out() {
    assert_times_out(&format!("print({FLOOD})"));
}

/// Stuck inside C stdio, part way through the loop.
#[test]
fn many_prints_to_an_unread_stdout_time_out() {
    assert_times_out("for _ = 1, 100000 do print('hello world') end while true do end");
}

/// The report of the timeout itself goes to the same full stderr.
#[test]
fn logging_to_an_unread_stderr_times_out() {
    assert_times_out("while true do lur.log.error(string.rep('x', 1000)) end");
}

#[test]
fn reporting_a_script_error_to_an_unread_stderr_does_not_outlive_the_limit() {
    assert_times_out(&format!("error({FLOOD})"));
}

#[test]
fn a_stuck_run_says_why_it_was_ended() {
    let mut script = start(&format!("lur.stdout.write({FLOOD})"), "1s");
    assert_eq!(wait_within_limit(&mut script.child).code(), Some(124));
    assert_eq!(read_all(script.child.stderr.take().unwrap()), ENDED);
}

/// `print` leaves its line in C stdio, so the script returns and only the flush on the way
/// out is stuck.
#[test]
fn a_flush_on_the_way_out_that_cannot_finish_is_ended() {
    let (_unread, stdout) = full_pipe();
    let mut script = start_writing_to("print('x')", "1s", stdout.into());
    assert_eq!(wait_within_limit(&mut script.child).code(), Some(124));
    assert_eq!(read_all(script.child.stderr.take().unwrap()), ENDED);
}

/// The stuck stream is not the one holding what was printed.
#[test]
fn what_was_printed_before_a_stuck_write_is_not_lost() {
    let source = format!("print('before') lur.log.error({FLOOD})");
    let mut script = start(&source, "1s");
    assert_eq!(wait_within_limit(&mut script.child).code(), Some(124));
    assert_eq!(read_all(script.child.stdout.take().unwrap()), "before\n");
}

/// Longer than some systems let one `poll` call wait.
#[test]
fn stdin_is_read_under_a_very_long_timeout() {
    let mut script = start("lur.stdout.write(lur.stdin.read())", "1000h");
    script.child.stdin.take().unwrap().write_all(b"hi").unwrap();
    assert_eq!(wait_within_limit(&mut script.child).code(), Some(0));
    assert_eq!(read_all(script.child.stdout.take().unwrap()), "hi");
}

#[test]
fn stdin_calls_share_one_buffer() {
    let source = "
        local next_line = lur.stdin.lines()
        local function show(value) lur.stdout.write(tostring(value) .. '|') end
        show(next_line())
        show(lur.stdin.read(3))
        show(next_line())
        show(lur.stdin.read())
        show(lur.stdin.read(1))
        show(next_line())
    ";
    assert_eq!(
        output_of(source, b"first\r\nsecond\nrest\nof it\n"),
        b"first|sec|ond|rest\nof it\n|nil|nil|"
    );
}

#[test]
fn a_slow_producer_within_the_timeout_is_read_whole() {
    let mut script = start("lur.stdout.write(lur.stdin.read())", "10s");
    let mut stdin = script.child.stdin.take().unwrap();
    for part in ["one ", "two ", "three"] {
        stdin.write_all(part.as_bytes()).unwrap();
        std::thread::sleep(Duration::from_millis(100));
    }
    drop(stdin);
    assert_eq!(wait_within_limit(&mut script.child).code(), Some(0));
    assert_eq!(
        read_all(script.child.stdout.take().unwrap()),
        "one two three"
    );
}

#[test]
fn output_larger_than_the_pipe_arrives_whole_when_it_is_read() {
    let out = output_of(&format!("print({FLOOD}) lur.stdout.write({FLOOD})"), b"");
    assert_eq!(out.len(), 2 * 4_194_304 + 1);
}
