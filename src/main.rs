mod watchdog;

use std::ffi::{OsStr, OsString};
use std::io::Write as _;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use clap::Parser;
use lur::capabilities::http::{
    DEFAULT_HTTP_CACHE_MAX_BYTES, DEFAULT_HTTP_CACHE_MAX_ENTRIES, HttpCache,
};
use lur::capabilities::text::{DEFAULT_REPLACER_MAX_BYTES, ReplacerStore};
use lur::config::{Config, Profile, expand_tilde};
use lur::policy::Policy;
use lur::runtime::{
    DEFAULT_CLIENT_TIMEOUT_MS, DEFAULT_MAX_HTTP_BODY_BYTES, DEFAULT_MEMORY_LIMIT_BYTES,
    DEFAULT_SHUTDOWN_GRACE_MS, RunError, Runtime, RuntimeConfig,
};
use lur::serve::Server;
use lur::units::{parse_duration, parse_size};
use tracing_subscriber::{
    Layer as _, Registry, filter::Targets, fmt::format::FmtSpan, layer::Filter,
    layer::SubscriberExt, util::SubscriberInitExt,
};

/// Writes one line to stderr. Unlike `eprintln!`, a closed stderr (`lur … 2>&1 | true`)
/// is ignored instead of turning the failure being reported into a panic.
macro_rules! report {
    ($($arg:tt)*) => {{
        let _ = writeln!(std::io::stderr(), $($arg)*);
    }};
}

/// Log output format for `lur serve`.
#[derive(Clone, Copy, Debug, Default, clap::ValueEnum)]
enum LogFormat {
    #[default]
    Full,
    Compact,
    Pretty,
    Json,
}

/// Used when `RUST_LOG` is unset or unparsable.
const DEFAULT_FILTER: &str = "error,lur=info";

/// Log output where a closed pipe is not an error. The log layer reports a failed write with
/// `eprintln!`, which panics when stderr is a closed pipe too (`lur serve app.lua 2>&1 | head`).
/// Nobody is left to read the line, so dropping it is right; any other write error still surfaces.
struct IgnoreBrokenPipe<W>(W);

impl<W: std::io::Write> std::io::Write for IgnoreBrokenPipe<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self.0.write(buf) {
            Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => Ok(buf.len()),
            other => other,
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        match self.0.flush() {
            Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => Ok(()),
            other => other,
        }
    }
}

/// Server mode only; one-shot reports errors with `report!`.
fn init_tracing(format: LogFormat) {
    // `Targets` over `EnvFilter`: same `RUST_LOG` syntax without the regex
    // engine, whose span/field filtering nothing here needs. An unparsable
    // directive falls back to the default instead of failing startup; note a
    // bare word (`RUST_LOG=nonsense`) parses as a target and silences the log.
    let filter: Targets = std::env::var("RUST_LOG")
        .ok()
        .and_then(|directives| directives.parse().ok())
        .unwrap_or_else(|| DEFAULT_FILTER.parse().expect("the default filter parses"));
    let span_events =
        <Targets as Filter<Registry>>::max_level_hint(&filter).map_or(FmtSpan::CLOSE, |l| {
            if l >= tracing::Level::DEBUG {
                FmtSpan::CLOSE
            } else {
                FmtSpan::NONE
            }
        });
    // no-color.org: only a non-empty `NO_COLOR` disables colour.
    let use_ansi = std::env::var_os("NO_COLOR").is_none_or(|v| v.is_empty());
    let layer = tracing_subscriber::fmt::layer()
        .with_span_events(span_events)
        .with_ansi(use_ansi)
        .with_writer(|| IgnoreBrokenPipe(std::io::stdout()))
        .log_internal_errors(true);
    let layer = match format {
        LogFormat::Full => layer.with_filter(filter).boxed(),
        LogFormat::Compact => layer.compact().with_filter(filter).boxed(),
        LogFormat::Pretty => layer.pretty().with_filter(filter).boxed(),
        LogFormat::Json => layer.json().with_filter(filter).boxed(),
    };
    tracing_subscriber::registry().with(layer).init();
}

/// Capability and limit flags shared by one-shot and server mode.
#[derive(clap::Args)]
struct CommonFlags {
    /// Memory cap (e.g. `128m`, `512k`; 0 means unlimited).
    #[arg(long = "memory", value_name = "SIZE", default_value_t = DEFAULT_MEMORY_LIMIT_BYTES, value_parser = parse_size)]
    memory: usize,

    /// Cap on a buffered lur.http response body (e.g. `16m`).
    #[arg(long, value_name = "SIZE", default_value_t = DEFAULT_MAX_HTTP_BODY_BYTES, value_parser = parse_size)]
    max_http_body: usize,

    /// Max cached lur.http responses before the least recently used are evicted (0 = unlimited).
    #[arg(long, value_name = "N", default_value_t = DEFAULT_HTTP_CACHE_MAX_ENTRIES)]
    http_cache_max_entries: usize,

    /// Max total size of cached lur.http responses (e.g. `64m`; 0 = unlimited).
    #[arg(long, value_name = "SIZE", default_value_t = DEFAULT_HTTP_CACHE_MAX_BYTES, value_parser = parse_size)]
    http_cache_max_bytes: usize,

    /// Max live size of lur.text replacers: per VM for unkeyed ones, per process for `opts.key` ones (e.g. `64m`; 0 = unlimited).
    #[arg(long, value_name = "SIZE", default_value_t = DEFAULT_REPLACER_MAX_BYTES, value_parser = parse_size)]
    replacer_max_bytes: usize,

    /// Max lur.state entries; only `evictable` ones are dropped for room, else the write raises (0 = unlimited).
    #[arg(long, value_name = "N", default_value_t = 0)]
    state_max_entries: usize,

    /// Max total size of lur.state (e.g. `64m`; 0 = unlimited).
    #[arg(long, value_name = "SIZE", default_value_t = 0, value_parser = parse_size)]
    state_max_bytes: usize,

    /// Alias for `--loose`: full fs, env, and network access, private IPs included.
    #[arg(short = 'A', long = "allow-all")]
    allow_all: bool,

    /// Select the strict profile — deny by default (the shipped default).
    #[arg(long, conflicts_with = "loose")]
    strict: bool,

    /// Select the loose profile — full access (same as `-A`).
    #[arg(long)]
    loose: bool,

    /// Add a readable path root (repeatable).
    #[arg(long = "allow-fs-read", value_name = "PATH")]
    allow_fs_read: Vec<PathBuf>,

    /// Add a writable path root (repeatable).
    #[arg(long = "allow-fs-write", value_name = "PATH")]
    allow_fs_write: Vec<PathBuf>,

    /// Add a path to both the read and write allowlists (repeatable).
    #[arg(long = "allow-fs", value_name = "PATH")]
    allow_fs: Vec<PathBuf>,

    /// Add an environment-variable name to the allowlist (repeatable).
    #[arg(long = "allow-env", value_name = "NAME")]
    allow_env: Vec<String>,

    /// Add a network host (`host` or `host:port`) to the allowlist (repeatable).
    #[arg(long = "allow-net", value_name = "HOST")]
    allow_net: Vec<String>,

    /// Permit connections to loopback/private/link-local and cloud-metadata IPs (off by default).
    #[arg(long = "allow-private")]
    allow_private: bool,

    /// `SQLite` path or `postgres://` URL for lur.db / lur.kv.
    #[arg(long = "db", value_name = "PATH|URL")]
    db: Option<PathBuf>,

    /// Cap on concurrently in-flight lur.async.* tasks per VM (unbounded if omitted).
    #[arg(long = "max-concurrency", value_name = "N", value_parser = parse_max_concurrency)]
    max_concurrency: Option<usize>,

    /// Load a policy config file (default: `$XDG_CONFIG_HOME/lur/config`, else
    /// `~/.config/lur/config`).
    #[arg(long = "config", value_name = "FILE")]
    config: Option<PathBuf>,

    /// Ignore the user config file (no standing grants).
    #[arg(long = "no-config", conflicts_with = "config")]
    no_config: bool,
}

/// `lur` — run a sandboxed Lua (Luau) script. Run `lur docs` to print the embedded usage guide.
#[derive(Parser)]
#[command(name = "lur", version = env!("GIT_VERSION"), about)]
struct Cli {
    /// Path to the script to run.
    script: PathBuf,

    /// Wall-clock time limit (e.g. `5s`, `500ms`, `2m`; no limit if omitted).
    #[arg(long, value_name = "DUR", value_parser = parse_duration)]
    timeout: Option<Duration>,

    #[command(flatten)]
    common: CommonFlags,

    /// Arguments passed to the script (exposed as `lur.args`).
    #[arg(
        trailing_var_arg = true,
        allow_hyphen_values = true,
        value_name = "ARGS"
    )]
    script_args: Vec<String>,
}

/// `lur serve` — run `app.lua` as a long-running HTTP server.
#[derive(Parser)]
#[command(name = "lur serve", about = "Run app.lua as a long-running server")]
struct ServeCli {
    /// Path to the server application script.
    app: PathBuf,

    /// Address to bind (loopback by default; the container image sets
    /// `BIND=0.0.0.0:8080`).
    #[arg(
        long,
        value_name = "ADDR",
        env = "BIND",
        default_value = "127.0.0.1:8080"
    )]
    bind: SocketAddr,

    /// Number of pre-warmed VMs, capping concurrent requests (default: CPU count).
    #[arg(long, value_name = "N", default_value_t = default_pool_size())]
    pool_size: usize,

    /// Time limit (e.g. `5s`) on a request's wait for a free VM, and again on its
    /// handler; exceeding either gets a 503.
    #[arg(long, value_name = "DUR", value_parser = parse_duration)]
    timeout: Option<Duration>,

    /// Disconnect a client that takes this long to send a request head (which includes
    /// leaving a connection idle), pauses this long in a request body, or leaves a
    /// response write blocked this long, as a very slow reader does (`0` waits for ever).
    #[arg(long = "client-timeout", value_name = "DUR", default_value = "30s", value_parser = parse_duration)]
    client_timeout: Duration,

    /// Max request-body size (e.g. `2m`); a larger request gets a 413.
    #[arg(long = "max-body", value_name = "SIZE", value_parser = parse_size)]
    max_body: Option<usize>,

    /// Grace period for draining in-flight work on SIGTERM/SIGINT (e.g. `10s`).
    #[arg(long = "shutdown-grace", value_name = "DUR", default_value = "10s", value_parser = parse_duration)]
    shutdown_grace: Duration,

    /// Log output format.
    #[arg(long, env = "LOG_FORMAT", default_value = "full")]
    log_format: LogFormat,

    #[command(flatten)]
    common: CommonFlags,
}

fn default_pool_size() -> usize {
    std::thread::available_parallelism().map_or(1, std::num::NonZero::get)
}

/// `--max-concurrency` must be at least 1: a zero-permit semaphore would park
/// every task until the timeout.
fn parse_max_concurrency(s: &str) -> Result<usize, String> {
    match s.parse::<usize>() {
        Ok(0) => Err("must be at least 1".to_owned()),
        Ok(n) => Ok(n),
        Err(e) => Err(format!("invalid number: {e}")),
    }
}

/// `--config` must exist; the default location is optional.
fn load_config(flags: &CommonFlags) -> Result<Config, String> {
    if flags.no_config {
        return Ok(Config::empty());
    }
    if let Some(path) = &flags.config {
        return Config::load(path).map_err(|e| e.to_string());
    }
    match default_config_path() {
        Some(path) if path.exists() => Config::load(&path).map_err(|e| e.to_string()),
        _ => Ok(Config::empty()),
    }
}

/// The directory an environment variable names. An empty or relative value
/// would resolve against the working directory, so it counts as unset.
fn base_dir(var: &str) -> Option<PathBuf> {
    std::env::var_os(var)
        .map(PathBuf::from)
        .filter(|dir| dir.is_absolute())
}

/// `$XDG_CONFIG_HOME/lur/config`, else `~/.config/lur/config`.
fn default_config_path() -> Option<PathBuf> {
    let base = base_dir("XDG_CONFIG_HOME")
        .or_else(|| base_dir("HOME").map(|home| home.join(".config")))?;
    Some(base.join("lur").join("config"))
}

/// Flags override the config's profile; allowlists are the union of config
/// and flags.
fn build_policy(flags: &CommonFlags, config: &Config) -> Result<Policy, String> {
    if resolve_profile(flags, config) == Profile::Loose {
        return Policy::loose().map_err(|e| e.to_string());
    }

    let allow = collect_allowlists(flags, config)?;
    let mut policy = Policy::from_roots(&allow.read, &allow.write)
        .map_err(|e| format!("invalid fs allowlist path: {e}"))?
        .with_env(allow.env)
        .map_err(|e| e.to_string())?
        .with_net(allow.net)
        .map_err(|e| e.to_string())?;
    if flags.allow_private {
        policy = policy.allow_private();
    }
    Ok(policy)
}

/// Flags win over the config; with neither, the profile is strict.
fn resolve_profile(flags: &CommonFlags, config: &Config) -> Profile {
    if flags.allow_all || flags.loose {
        return Profile::Loose;
    }
    if flags.strict {
        return Profile::Strict;
    }
    config.default_profile.unwrap_or(Profile::Strict)
}

struct Allowlists {
    read: Vec<PathBuf>,
    write: Vec<PathBuf>,
    env: Vec<String>,
    net: Vec<String>,
}

/// Config fs paths may use `~`.
fn expand_roots(roots: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    let home = base_dir("HOME");
    roots
        .iter()
        .map(|root| expand_tilde(root, home.as_deref()).map_err(|e| e.to_string()))
        .collect()
}

fn collect_allowlists(flags: &CommonFlags, config: &Config) -> Result<Allowlists, String> {
    let mut read = expand_roots(&config.fs_read)?;
    read.extend(flags.allow_fs_read.iter().cloned());
    let mut write = expand_roots(&config.fs_write)?;
    write.extend(flags.allow_fs_write.iter().cloned());
    for p in &flags.allow_fs {
        read.push(p.clone());
        write.push(p.clone());
    }

    let mut env = config.env.clone();
    env.extend(flags.allow_env.iter().cloned());
    let mut net = config.net.clone();
    net.extend(flags.allow_net.iter().cloned());

    Ok(Allowlists {
        read,
        write,
        env,
        net,
    })
}

fn build_config(flags: &CommonFlags, args: Vec<String>) -> Result<RuntimeConfig, String> {
    let config = load_config(flags)?;
    let policy = Arc::new(build_policy(flags, &config)?);
    Ok(RuntimeConfig {
        memory_limit: flags.memory,
        args,
        policy,
        max_http_body: flags.max_http_body,
        max_body: None,
        db_path: flags.db.clone(),
        memory_db: Arc::default(),
        pool_size: 1,
        per_event_timeout: None,
        client_timeout: Some(Duration::from_millis(DEFAULT_CLIENT_TIMEOUT_MS)),
        state: Arc::new(lur::capabilities::state::StateStore::with_limits(
            lur::capabilities::state::Limits {
                max_entries: flags.state_max_entries,
                max_bytes: flags.state_max_bytes,
            },
        )),
        http_cache: Arc::new(HttpCache::with_limits(
            flags.http_cache_max_entries,
            flags.http_cache_max_bytes,
        )),
        replacers: Arc::new(ReplacerStore::with_limit(flags.replacer_max_bytes)),
        shutdown_grace: Duration::from_millis(DEFAULT_SHUTDOWN_GRACE_MS),
        max_concurrency: flags.max_concurrency,
        chunk_name: None,
    })
}

fn main() -> ExitCode {
    // Subcommands are peeked manually so `lur script.lua [args]` stays untouched.
    // `args_os`: a path that is not UTF-8 is clap's to report, not a panic here.
    let argv: Vec<OsString> = std::env::args_os().collect();
    let subcommand = argv.get(1).map(OsString::as_os_str);
    if subcommand == Some(OsStr::new("serve")) {
        let serve_argv = std::iter::once(argv[0].clone()).chain(argv.iter().skip(2).cloned());
        return run_serve(ServeCli::parse_from(serve_argv));
    }
    if subcommand == Some(OsStr::new("docs")) {
        return print_docs();
    }
    run_one_shot(Cli::parse())
}

fn print_docs() -> ExitCode {
    const GUIDE: &str = include_str!("../docs/GUIDE.md");
    let guide = lur::docs::render_width(
        GUIDE,
        lur::color::stdout_color(),
        lur::docs::terminal_width(),
    );
    let mut stdout = std::io::stdout().lock();
    match stdout
        .write_all(guide.as_bytes())
        .and_then(|()| stdout.flush())
    {
        Ok(()) => ExitCode::SUCCESS,
        // The reader went away (`lur docs | head`): nobody is left to tell.
        Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::FAILURE,
        Err(e) => {
            report!("lur: cannot write the guide: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run_serve(cli: ServeCli) -> ExitCode {
    init_tracing(cli.log_format);

    let source = match std::fs::read_to_string(&cli.app) {
        Ok(s) => s,
        Err(e) => {
            report!("lur: cannot read {}: {e}", cli.app.display());
            return ExitCode::from(2);
        }
    };

    let mut config = match build_config(&cli.common, Vec::new()) {
        Ok(c) => c,
        Err(e) => {
            report!("lur: {e}");
            return ExitCode::from(2);
        }
    };
    config.pool_size = cli.pool_size;
    config.per_event_timeout = cli.timeout;
    config.client_timeout = (!cli.client_timeout.is_zero()).then_some(cli.client_timeout);
    config.max_body = cli.max_body;
    config.shutdown_grace = cli.shutdown_grace;
    config.chunk_name = Some(cli.app.display().to_string());

    let server = match Server::load(&source, config) {
        Ok(s) => s,
        Err(e) => {
            report!("lur: {e}");
            return ExitCode::FAILURE;
        }
    };

    match server.run(cli.bind) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            report!("lur: server error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run_one_shot(cli: Cli) -> ExitCode {
    let source = match std::fs::read_to_string(&cli.script) {
        Ok(s) => s,
        Err(e) => {
            report!("lur: cannot read {}: {e}", cli.script.display());
            return ExitCode::from(2);
        }
    };

    let mut config = match build_config(&cli.common, cli.script_args) {
        Ok(c) => c,
        Err(e) => {
            report!("lur: {e}");
            return ExitCode::from(2);
        }
    };
    config.chunk_name = Some(cli.script.display().to_string());
    let rt = match Runtime::with_config(config) {
        Ok(rt) => rt,
        Err(e) => {
            report!("lur: {e}");
            return ExitCode::FAILURE;
        }
    };

    if let Some(limit) = cli.timeout {
        watchdog::start(limit);
    }
    let outcome = rt.run_to_exit_code(&source, cli.timeout);
    let code = one_shot_exit_code(outcome, &source, &cli.script.display().to_string());
    rt.shutdown();
    code
}

fn one_shot_exit_code(outcome: Result<i32, RunError>, source: &str, chunk: &str) -> ExitCode {
    match outcome {
        #[allow(
            clippy::cast_sign_loss,
            reason = "process exit codes are u8; truncation is the intended Unix semantics"
        )]
        Ok(code) => ExitCode::from(code as u8),
        Err(RunError::Timeout) => {
            report!("lur: script exceeded its time limit");
            ExitCode::from(124)
        }
        Err(RunError::OutOfMemory) => {
            report!("lur: script exceeded its memory limit");
            ExitCode::from(137)
        }
        Err(RunError::Script(e)) => {
            report!(
                "{}",
                lur::diagnostics::render(source, chunk, &e.to_string(), lur::color::stderr_color())
            );
            ExitCode::FAILURE
        }
        Err(RunError::Init(e)) => {
            report!("lur: {e}");
            ExitCode::FAILURE
        }
        Err(RunError::AsyncRuntime(e)) => {
            report!("lur: {e}");
            ExitCode::FAILURE
        }
    }
}
