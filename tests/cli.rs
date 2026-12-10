use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use assert_cmd::Command;
use predicates::prelude::*;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// Empty XDG config dir so the developer's real `~/.config/lur/config` never
/// leaks into a test. Discovery tests override `XDG_CONFIG_HOME` themselves.
fn empty_xdg() -> &'static Path {
    static DIR: OnceLock<tempfile::TempDir> = OnceLock::new();
    DIR.get_or_init(|| tempfile::tempdir().unwrap()).path()
}

fn lur() -> Command {
    let mut c = Command::cargo_bin("lur").expect("binary builds");
    c.env("XDG_CONFIG_HOME", empty_xdg());
    c
}

/// Write a config into a fresh temp dir; keep the returned dir alive.
fn write_config(contents: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config");
    std::fs::write(&path, contents).unwrap();
    (dir, path)
}

#[test]
fn runs_a_script_and_exits_zero() {
    lur().arg(fixture("ok.lua")).assert().code(0);
}

#[test]
fn maps_returned_number_to_exit_code() {
    lur().arg(fixture("exit3.lua")).assert().code(3);
}

#[test]
fn script_error_exits_one_with_traceback() {
    lur()
        .arg(fixture("raise.lua"))
        .assert()
        .code(1)
        .stderr(predicate::str::contains("boom"));
}

#[test]
fn timeout_exits_124() {
    lur()
        .arg(fixture("loop.lua"))
        .arg("--timeout")
        .arg("50ms")
        .assert()
        .code(124);
}

#[test]
fn out_of_memory_exits_137() {
    lur()
        .arg(fixture("alloc.lua"))
        .arg("--memory")
        .arg("2m") // 2 MiB
        .assert()
        .code(137);
}

#[test]
fn stdout_write_emits_raw_bytes_without_newline() {
    lur()
        .arg(fixture("stdout.lua"))
        .assert()
        .code(0)
        .stdout(predicate::eq("ABC"));
}

#[test]
fn stdin_read_all_returns_every_byte() {
    lur()
        .arg(fixture("stdin_all.lua"))
        .write_stdin("hello world")
        .assert()
        .code(0)
        .stdout(predicate::eq("hello world"));
}

#[test]
fn stdin_read_n_returns_up_to_n_bytes() {
    lur()
        .arg(fixture("stdin_n.lua"))
        .write_stdin("abcdef")
        .assert()
        .code(0)
        .stdout(predicate::eq("abc"));
}

#[test]
fn stdin_lines_iterates_newline_stripped_lines() {
    lur()
        .arg(fixture("stdin_lines.lua"))
        .write_stdin("a\nb\nc\n")
        .assert()
        .code(0)
        .stdout(predicate::eq("a,b,c"));
}

#[test]
fn script_args_expose_flags_and_positional() {
    lur()
        .arg(fixture("args.lua"))
        .args(["--name", "alice", "--mode=fast", "input.txt", "--verbose"])
        .assert()
        .code(0);
}

#[test]
fn fs_read_works_with_an_allow_fs_read_grant() {
    let dir = tempfile::tempdir().unwrap();
    let f = dir.path().join("f.txt");
    std::fs::write(&f, b"granted").unwrap();

    lur()
        .arg("--allow-fs-read")
        .arg(dir.path())
        .arg(fixture("read_arg.lua"))
        .arg(&f)
        .assert()
        .code(0)
        .stdout(predicate::eq("granted"));
}

#[test]
fn fs_read_is_denied_by_default() {
    let dir = tempfile::tempdir().unwrap();
    let f = dir.path().join("f.txt");
    std::fs::write(&f, b"secret").unwrap();

    lur().arg(fixture("read_arg.lua")).arg(&f).assert().code(1);
}

#[test]
fn env_returns_value_when_allowlisted() {
    lur()
        .arg("--allow-env")
        .arg("LUR_TEST_VAR")
        .arg(fixture("env_read.lua"))
        .arg("LUR_TEST_VAR")
        .env("LUR_TEST_VAR", "secret-value")
        .assert()
        .code(0)
        .stdout(predicate::eq("secret-value"));
}

#[test]
fn env_returns_nil_when_not_allowlisted() {
    // Denied reads as nil, indistinguishable from unset.
    lur()
        .arg(fixture("env_read.lua"))
        .arg("LUR_TEST_VAR")
        .env("LUR_TEST_VAR", "secret-value")
        .assert()
        .code(0)
        .stdout(predicate::eq("nil"));
}

#[test]
fn loose_profile_grants_env_without_allowlist() {
    lur()
        .arg("--loose")
        .arg(fixture("env_read.lua"))
        .arg("LUR_TEST_VAR")
        .env("LUR_TEST_VAR", "secret-value")
        .assert()
        .code(0)
        .stdout(predicate::eq("secret-value"));
}

#[test]
fn loose_profile_grants_fs_read_without_allowlist() {
    let dir = tempfile::tempdir().unwrap();
    let f = dir.path().join("f.txt");
    std::fs::write(&f, b"granted").unwrap();

    lur()
        .arg("--loose")
        .arg(fixture("read_arg.lua"))
        .arg(&f)
        .assert()
        .code(0)
        .stdout(predicate::eq("granted"));
}

#[test]
fn strict_and_loose_are_mutually_exclusive() {
    lur()
        .arg("--strict")
        .arg("--loose")
        .arg(fixture("ok.lua"))
        .assert()
        .code(2);
}

#[test]
fn config_env_grant_is_honored() {
    let (_d, cfg) = write_config("[allow]\nenv = [\"LUR_TEST_VAR\"]\n");
    lur()
        .arg("--config")
        .arg(&cfg)
        .arg(fixture("env_read.lua"))
        .arg("LUR_TEST_VAR")
        .env("LUR_TEST_VAR", "secret-value")
        .assert()
        .code(0)
        .stdout(predicate::eq("secret-value"));
}

#[test]
fn config_default_profile_loose_is_permissive() {
    let (_d, cfg) = write_config("default_profile = \"loose\"\n");
    lur()
        .arg("--config")
        .arg(&cfg)
        .arg(fixture("env_read.lua"))
        .arg("LUR_TEST_VAR")
        .env("LUR_TEST_VAR", "v")
        .assert()
        .code(0)
        .stdout(predicate::eq("v"));
}

#[test]
fn strict_flag_overrides_config_loose() {
    // Scalar settings are last-wins.
    let (_d, cfg) = write_config("default_profile = \"loose\"\n");
    lur()
        .arg("--config")
        .arg(&cfg)
        .arg("--strict")
        .arg(fixture("env_read.lua"))
        .arg("LUR_TEST_VAR")
        .env("LUR_TEST_VAR", "v")
        .assert()
        .code(0)
        .stdout(predicate::eq("nil"));
}

#[test]
fn config_and_flag_env_grants_are_unioned() {
    let (_d, cfg) = write_config("[allow]\nenv = [\"FROM_CONFIG\"]\n");
    lur()
        .arg("--config")
        .arg(&cfg)
        .arg("--allow-env")
        .arg("FROM_FLAG")
        .arg(fixture("env_read.lua"))
        .arg("FROM_FLAG")
        .env("FROM_FLAG", "flagval")
        .assert()
        .code(0)
        .stdout(predicate::eq("flagval"));

    let (_d2, cfg2) = write_config("[allow]\nenv = [\"FROM_CONFIG\"]\n");
    lur()
        .arg("--config")
        .arg(&cfg2)
        .arg("--allow-env")
        .arg("FROM_FLAG")
        .arg(fixture("env_read.lua"))
        .arg("FROM_CONFIG")
        .env("FROM_CONFIG", "cfgval")
        .assert()
        .code(0)
        .stdout(predicate::eq("cfgval"));
}

#[test]
fn default_location_config_is_discovered_and_no_config_ignores_it() {
    let xdg = tempfile::tempdir().unwrap();
    let lur_dir = xdg.path().join("lur");
    std::fs::create_dir_all(&lur_dir).unwrap();
    std::fs::write(
        lur_dir.join("config"),
        "[allow]\nenv = [\"LUR_TEST_VAR\"]\n",
    )
    .unwrap();

    lur()
        .env("XDG_CONFIG_HOME", xdg.path())
        .arg(fixture("env_read.lua"))
        .arg("LUR_TEST_VAR")
        .env("LUR_TEST_VAR", "v")
        .assert()
        .code(0)
        .stdout(predicate::eq("v"));

    lur()
        .env("XDG_CONFIG_HOME", xdg.path())
        .arg("--no-config")
        .arg(fixture("env_read.lua"))
        .arg("LUR_TEST_VAR")
        .env("LUR_TEST_VAR", "v")
        .assert()
        .code(0)
        .stdout(predicate::eq("nil"));
}

/// A working directory that holds configs where an empty or relative
/// `HOME` / `XDG_CONFIG_HOME` would point.
fn cwd_with_configs() -> tempfile::TempDir {
    let cwd = tempfile::tempdir().unwrap();
    for dir in [".config/lur", "rel/lur"] {
        let dir = cwd.path().join(dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("config"), "[allow]\nenv = [\"LUR_TEST_VAR\"]\n").unwrap();
    }
    cwd
}

/// Runs the env fixture in `cwd` and returns what the script saw.
fn read_var_in(cwd: &Path, vars: &[(&str, &str)]) -> String {
    let output = lur()
        .current_dir(cwd)
        .envs(vars.iter().copied())
        .arg(fixture("env_read.lua"))
        .arg("LUR_TEST_VAR")
        .env("LUR_TEST_VAR", "v")
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn config_discovery_ignores_empty_and_relative_base_dirs() {
    let cwd = cwd_with_configs();
    for vars in [
        [("XDG_CONFIG_HOME", ""), ("HOME", "")],
        [("XDG_CONFIG_HOME", ""), ("HOME", ".")],
        [("XDG_CONFIG_HOME", "rel"), ("HOME", "")],
    ] {
        assert_eq!(read_var_in(cwd.path(), &vars), "nil", "{vars:?}");
    }
}

#[test]
fn relative_xdg_config_home_falls_back_to_home() {
    let cwd = cwd_with_configs();
    let home = cwd.path().to_str().unwrap();
    let vars = [("XDG_CONFIG_HOME", "missing"), ("HOME", home)];
    assert_eq!(read_var_in(cwd.path(), &vars), "v");
}

#[test]
fn tilde_in_config_without_an_absolute_home_exits_two() {
    let (dir, cfg) = write_config("[allow]\nfs_read = [\"~/data\"]\n");
    std::fs::create_dir(dir.path().join("data")).unwrap();
    for home in ["", "."] {
        lur()
            .current_dir(dir.path())
            .env("HOME", home)
            .arg("--config")
            .arg(&cfg)
            .arg(fixture("ok.lua"))
            .assert()
            .code(2)
            .stderr(predicate::str::contains("cannot expand `~`"));
    }
}

#[test]
fn invalid_net_rule_exits_two() {
    lur()
        .arg("--allow-net")
        .arg("[::1]:99999")
        .arg(fixture("ok.lua"))
        .assert()
        .code(2)
        .stderr(predicate::str::contains(
            "invalid net allowlist rule `[::1]:99999`",
        ));

    let (_dir, cfg) = write_config("[allow]\nnet = [\"http://example.com\"]\n");
    lur()
        .arg("--config")
        .arg(&cfg)
        .arg(fixture("ok.lua"))
        .assert()
        .code(2)
        .stderr(predicate::str::contains("invalid net allowlist rule"));
}

#[test]
fn relative_fs_flag_resolves_against_the_working_directory() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("data")).unwrap();
    std::fs::write(dir.path().join("data/f.txt"), b"granted").unwrap();

    lur()
        .current_dir(dir.path())
        .arg("--no-config")
        .arg("--allow-fs-read")
        .arg("./data")
        .arg(fixture("read_arg.lua"))
        .arg("data/f.txt")
        .assert()
        .code(0)
        .stdout(predicate::eq("granted"));
}

#[test]
fn relative_path_in_config_exits_two_under_any_profile() {
    let (dir, cfg) = write_config("[allow]\nfs_read = [\"./data\"]\n");
    std::fs::create_dir(dir.path().join("data")).unwrap();
    for profile in ["--strict", "--loose"] {
        lur()
            .current_dir(dir.path())
            .arg(profile)
            .arg("--config")
            .arg(&cfg)
            .arg(fixture("ok.lua"))
            .assert()
            .code(2)
            .stderr(predicate::str::contains(
                "allow.fs_read: `./data` is a relative path",
            ));
    }
}

#[test]
fn wrong_allow_type_in_config_exits_two_under_any_profile() {
    let (_dir, cfg) = write_config("[allow]\nenv = \"LUR_TEST_VAR\"\n");
    for profile in ["--strict", "--loose"] {
        lur()
            .arg(profile)
            .arg("--config")
            .arg(&cfg)
            .arg(fixture("ok.lua"))
            .assert()
            .code(2)
            .stderr(predicate::str::contains(
                "allow.env must be an array of strings",
            ));
    }
}

#[test]
fn unknown_config_key_exits_two_under_any_profile() {
    for (contents, key) in [
        ("fs_read = [\"/tmp\"]\n", "`fs_read`"),
        ("[allow]\nfs_raed = [\"/tmp\"]\n", "`allow.fs_raed`"),
    ] {
        let (_dir, cfg) = write_config(contents);
        for profile in ["--strict", "--loose"] {
            lur()
                .arg(profile)
                .arg("--config")
                .arg(&cfg)
                .arg(fixture("ok.lua"))
                .assert()
                .code(2)
                .stderr(predicate::str::contains(format!("unknown key {key}")));
        }
    }
}

#[test]
fn env_rule_containing_equals_exits_two_without_echoing_the_value() {
    let refused = || {
        predicate::str::contains("invalid env allowlist name `LUR_TEST_VAR=...`")
            .and(predicate::str::contains("hunter2").not())
    };
    lur()
        .arg("--allow-env")
        .arg("LUR_TEST_VAR=hunter2")
        .arg(fixture("ok.lua"))
        .assert()
        .code(2)
        .stderr(refused());

    let (_dir, cfg) = write_config("[allow]\nenv = [\"LUR_TEST_VAR=hunter2\"]\n");
    lur()
        .arg("--config")
        .arg(&cfg)
        .arg(fixture("ok.lua"))
        .assert()
        .code(2)
        .stderr(refused());
}

#[test]
fn loose_profile_does_not_check_env_allowlist_names() {
    lur()
        .arg("--loose")
        .arg("--no-config")
        .arg("--allow-env")
        .arg("LUR_TEST_VAR=x")
        .arg(fixture("ok.lua"))
        .assert()
        .code(0);
}

#[test]
fn max_concurrency_caps_inflight_async_tasks() {
    lur()
        .arg("--max-concurrency")
        .arg("2")
        .arg(fixture("async_peak.lua"))
        .assert()
        .code(0)
        .stdout(predicate::eq("2"));
}

#[test]
fn max_concurrency_one_runs_a_task_that_waits_on_tasks_of_its_own() {
    lur()
        .arg("--max-concurrency")
        .arg("1")
        .arg("--timeout")
        .arg("5s")
        .arg(fixture("async_nested.lua"))
        .assert()
        .code(0)
        .stdout(predicate::eq("inner"));
}

#[test]
fn max_concurrency_zero_is_rejected() {
    lur()
        .arg("--max-concurrency")
        .arg("0")
        .arg(fixture("ok.lua"))
        .assert()
        .failure()
        .stderr(predicate::str::contains("must be at least 1"));
}

#[test]
fn async_tasks_are_uncapped_by_default() {
    // Uncapped: peak == task count (6).
    lur()
        .arg(fixture("async_peak.lua"))
        .assert()
        .code(0)
        .stdout(predicate::eq("6"));
}

#[test]
fn lur_log_reaches_stderr() {
    lur()
        .arg(fixture("log.lua"))
        .assert()
        .code(0)
        .stderr(predicate::str::contains("hello from script"));
}

#[test]
fn missing_script_exits_with_a_clear_error() {
    lur()
        .arg(fixture("does-not-exist.lua"))
        .assert()
        .code(2)
        .stderr(predicate::str::contains("does-not-exist.lua"));
}

/// `--version` is stamped by build.rs (`GIT_VERSION` → `git describe` → `dev`),
/// never the Cargo.toml `version`; pin the shape, not a literal.
#[test]
fn version_flag_reports_a_build_stamped_version() {
    let out = lur().arg("--version").output().expect("runs");
    assert!(out.status.success());
    let stdout = String::from_utf8(out.stdout).expect("utf8");
    let version = stdout
        .strip_prefix("lur ")
        .expect("starts with 'lur '")
        .trim();
    assert!(!version.is_empty(), "version stamp is non-empty");
    assert_ne!(version, "0.1.0", "does not fall back to the Cargo version");
}

#[test]
fn serve_never_loads_the_app_as_bytecode() {
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path().join("app.lua");
    std::fs::write(&app, "\u{3}").unwrap();
    lur()
        .arg("serve")
        .arg(&app)
        .timeout(std::time::Duration::from_secs(10))
        .assert()
        .code(1)
        .stderr(predicate::str::contains("binary chunk"));
}

#[test]
fn max_concurrency_beyond_what_a_semaphore_holds_still_runs() {
    lur()
        .arg("--max-concurrency")
        .arg(u64::MAX.to_string())
        .arg(fixture("ok.lua"))
        .assert()
        .code(0);
}

#[cfg(unix)]
#[test]
fn a_non_utf8_argument_is_an_error_not_a_panic() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let missing = OsStr::from_bytes(b"\xff.lua");
    for args in [vec![missing], vec![OsStr::new("serve"), missing]] {
        lur()
            .args(args)
            .assert()
            .code(2)
            .stderr(predicate::str::contains("cannot read"));
    }
}

/// Runs `lur` with the read end of one of its output pipes already closed.
fn run_with_closed_pipe(args: &[&Path], close_stdout: bool) -> std::process::Output {
    use std::process::{Command, Stdio};
    let mut child = Command::new(assert_cmd::cargo::cargo_bin("lur"))
        .args(args)
        .env("XDG_CONFIG_HOME", empty_xdg())
        .env("NO_COLOR", "1")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("lur starts");
    if close_stdout {
        drop(child.stdout.take());
    } else {
        drop(child.stderr.take());
    }
    child.wait_with_output().expect("lur exits")
}

#[test]
fn docs_to_a_closed_stdout_exits_one_without_a_panic() {
    // The guide is larger than a pipe buffer, so the write meets the closed pipe.
    let out = run_with_closed_pipe(&[Path::new("docs")], true);
    assert_eq!(out.status.code(), Some(1));
    assert!(!String::from_utf8_lossy(&out.stderr).contains("panicked"));
}

#[test]
fn a_failure_report_to_a_closed_stderr_keeps_the_failure_code() {
    let out = run_with_closed_pipe(&[&fixture("raise.lua")], false);
    assert_eq!(out.status.code(), Some(1));
}
