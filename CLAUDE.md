# CLAUDE.md

`lur` is a sandboxed Luau runtime in Rust: one binary, one-shot (`lur script.lua`) and server
(`lur serve app.lua`) modes over a shared core. [README.md](README.md) (CLI, sandbox, `lur.*`
API) and [ARCHITECTURE.md](ARCHITECTURE.md) (modules, lifecycles, invariants) are authoritative
— read them before non-trivial work.

## Commands

```sh
cargo nextest run                              # all tests (NOT cargo test)
cargo nextest run unmatched_route              # tests whose name contains a substring
cargo nextest run --test serve_http            # one integration test file
cargo nextest run -E 'test(route)'             # tests matching a filterset
cargo clippy --all-targets -- -D warnings      # lint gate
cargo fmt --all                                # required before committing
cargo bench --bench runtime                    # before/after for perf changes
cargo deny check                               # advisories/licenses/bans/sources
docker compose up -d                           # Postgres for tests/pg.rs (skipped locally if down)
```

CI blocks on fmt, clippy, nextest, and `cargo deny`; the Codecov upload and
benchmark alerts are informational, but a failing test or bench still fails its job.

## Invariants (see ARCHITECTURE.md for why)

Violating these compiles but breaks the sandbox or the pool.

- **`build_lua` order** (`src/runtime.rs`): strip `require`/`getfenv`/`setfenv`/`loadstring`
  → `capabilities::install` (also replaces `coroutine.resume`/`wrap`) → `sandbox(true)` →
  deadline interrupt → memory cap.
- **One flat `lur` table**, filled in fixed order by `capabilities::install`
  (`src/capabilities/mod.rs`); each `src/capabilities/<name>.rs` owns its slice. `fs`/`http`/
  `env` take `Arc<Policy>`; `serve`'s `Registry` is `None` in one-shot.
- **Two-layer timeout**: deadline interrupt (CPU-bound) + `tokio::time::timeout` (async I/O),
  in `Runtime::guarded` and `call_handler`.
- **Pool isolation** (`src/serve.rs`): `checkout()` restores the globals `app.lua` left at
  load before each request/cron run. Never add shared mutable global state on a pooled VM.
- **Security**: `lur.fs` canonicalizes before the allowlist check; `lur.http` checks every
  redirect hop and blocks private IPs unless `--allow-private`; `lur.env` returns `nil` for
  denied and unset alike. Default profile is `strict`.
- **Dynamic SQL** is wrapped in `sqlx::AssertSqlSafe` in `src/capabilities/storage/{sqlite,postgres}.rs`;
  user values go in bind params (`?` / `$n`), never into the SQL string.

## Conventions

- Edition 2024; toolchain pinned in `rust-toolchain.toml`. No `rust-version` is declared —
  don't add one on a toolchain bump.
- Version string: `build.rs` bakes in `GIT_VERSION` (env var, unless blank or `dev`), else
  `git describe --tags --always --dirty`, else `dev`. Docker builds pass it as a build arg
  because `.dockerignore` excludes `.git`.
- Releases use `gh release create --generate-notes`; never edit the manifest `version` or add a
  `CHANGELOG.md`.
- GitHub Actions are pinned by commit SHA with the tag as a trailing comment.
- Integration tests: one file per surface under `tests/`; unit tests inline.
- Design rationale, rejected alternatives, and known limitations live in the module's `//!`
  docs or the matching [ARCHITECTURE.md](ARCHITECTURE.md) section; update them when making a
  non-obvious design call.
- Docs ship with the change: a user-visible behaviour or `lur.*` API change updates, in the
  same change, [README.md](README.md) (reference) and [docs/GUIDE.md](docs/GUIDE.md) (examples;
  every `lua` block is a test in `tests/guide.rs`). A change to an invariant, module or
  lifecycle updates [ARCHITECTURE.md](ARCHITECTURE.md).
