window.BENCHMARK_DATA = {
  "lastUpdate": 1797263999404,
  "repoUrl": "https://github.com/henry40408/lur",
  "entries": {
    "lur criterion": [
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7ade5d669d60a283301558235f0c206fefffb917",
          "message": "ci: GitHub Actions — fmt/clippy/nextest gates + criterion perf gate (#25)\n\nThe repo had no CI. Add a workflow (push to main + every PR):\n\n- lint: cargo fmt --check and clippy -D warnings;\n- test: cargo nextest run;\n- perf: benchmark-action/github-action-benchmark gates regressions.\n  cargo bench emits the libtest \"bencher\" format (criterion\n  --output-format bencher); a push to main records the moving baseline\n  on gh-pages, and each PR compares to it, failing (fail-on-alert) when a\n  benchmark exceeds the alert-threshold. The threshold is a deliberately\n  loose 1.5x: wall-clock on shared runners is noisy, so this catches\n  clear regressions without flaking; tighten once the history shows the\n  noise floor.\n\nEvery `uses:` is pinned to a full commit SHA (not a movable tag) to\nresist supply-chain attacks, each annotated with its version; all are\nwell past the 7-day cooldown.\n\nCo-authored-by: Claude Opus 4.8 <noreply@anthropic.com>",
          "timestamp": "2026-06-27T14:57:48+08:00",
          "tree_id": "1dd11cf1f2ab7efbd4c4a3ddcb15a2617f1fa555",
          "url": "https://github.com/henry40408/lur/commit/7ade5d669d60a283301558235f0c206fefffb917"
        },
        "date": 1782543668723,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 226826,
            "range": "± 5614",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5244,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 210353,
            "range": "± 3307",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "afdc7fdb29058be4f5bfd5d9fa2bbb9aec6d486e",
          "message": "ci: make the perf benchmark informational, not a hard gate (#27)\n\nThe github-action-benchmark gate compares against a baseline recorded on\na different shared runner, and wall-clock variance there is large: a\nno-op change (the dependabot PR, identical runtime code) measured 1.85x\nvs the baseline and tripped the 1.5x threshold — a false positive.\n\nSet fail-on-alert: false so the benchmark comparison is still posted as a\nPR comment and job summary (useful signal) but never blocks a merge.\nlint (fmt + clippy) and test (nextest) remain hard gates. A deterministic\nhard perf gate would need instruction-level measurement (e.g. CodSpeed),\nwhich is a larger change left for later.\n\nCo-authored-by: Claude Opus 4.8 <noreply@anthropic.com>",
          "timestamp": "2026-06-27T15:12:01+08:00",
          "tree_id": "840224206e68c0c03600f105e8ff0c17a3957028",
          "url": "https://github.com/henry40408/lur/commit/afdc7fdb29058be4f5bfd5d9fa2bbb9aec6d486e"
        },
        "date": 1782544380872,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 256878,
            "range": "± 2758",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5333,
            "range": "± 26",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 207122,
            "range": "± 5763",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "15487f806e1936693d1708528c0dd541f9498951",
          "message": "ci: Dependabot for cargo + github-actions with a 7-day cooldown (#26)\n\nWeekly update checks for Cargo crates and the SHA-pinned GitHub Actions.\nA `cooldown.default-days: 7` mirrors the project's supply-chain policy\n(CLAUDE.md): a new release is not proposed until it has been published\nfor at least 7 days, so a malicious or broken release has time to be\ncaught and yanked first. Updates are grouped per ecosystem to avoid PR\nspam.\n\nCo-authored-by: Claude Opus 4.8 <noreply@anthropic.com>",
          "timestamp": "2026-06-27T15:14:04+08:00",
          "tree_id": "1e4642e19fb79be81a14dc06e4e9776a9b305ede",
          "url": "https://github.com/henry40408/lur/commit/15487f806e1936693d1708528c0dd541f9498951"
        },
        "date": 1782544514453,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 262655,
            "range": "± 2800",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5330,
            "range": "± 155",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 207674,
            "range": "± 4825",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "aa91bac2d2912951f21351464fd3df2498683cd0",
          "message": "chore(deps): bump the actions group with 2 updates (#29)\n\nBumps the actions group with 2 updates: [actions/checkout](https://github.com/actions/checkout) and [taiki-e/install-action](https://github.com/taiki-e/install-action).\n\n\nUpdates `actions/checkout` from 6.0.3 to 7.0.0\n- [Release notes](https://github.com/actions/checkout/releases)\n- [Changelog](https://github.com/actions/checkout/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/actions/checkout/compare/df4cb1c069e1874edd31b4311f1884172cec0e10...9c091bb21b7c1c1d1991bb908d89e4e9dddfe3e0)\n\nUpdates `taiki-e/install-action` from 2.62.0 to 2.82.1\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/0e09747a63ae497bf945b3dcaf38fef0050d0109...8b3c737da4b541bf0fb5a3e0488ff20535badac9)\n\n---\nupdated-dependencies:\n- dependency-name: actions/checkout\n  dependency-version: 7.0.0\n  dependency-type: direct:production\n  update-type: version-update:semver-major\n  dependency-group: actions\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.82.1\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: actions\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-06-27T15:18:37+08:00",
          "tree_id": "f7d956a370b590a09a5dc618239a2e4aa67c80cb",
          "url": "https://github.com/henry40408/lur/commit/aa91bac2d2912951f21351464fd3df2498683cd0"
        },
        "date": 1782544788741,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 223180,
            "range": "± 6514",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5173,
            "range": "± 88",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 391747,
            "range": "± 5596",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "fc8d6d41ecbe38c09a5cb07cd0b57e850ddf2018",
          "message": "chore(deps): bump sqlx from 0.8.6 to 0.9.0 in the cargo group (#28)\n\n* chore(deps): bump sqlx from 0.8.6 to 0.9.0 in the cargo group\n\nBumps the cargo group with 1 update: [sqlx](https://github.com/launchbadge/sqlx).\n\n\nUpdates `sqlx` from 0.8.6 to 0.9.0\n- [Changelog](https://github.com/transact-rs/sqlx/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/launchbadge/sqlx/compare/v0.8.6...v0.9.0)\n\n---\nupdated-dependencies:\n- dependency-name: sqlx\n  dependency-version: 0.9.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: cargo\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\n\n* fix(db): migrate lur.db to the sqlx 0.9 API\n\nsqlx 0.9 has two breaking changes that touch src/capabilities/db.rs:\n\n- SqliteArguments no longer carries a lifetime parameter — drop it from\n  the Query type alias.\n- query()/query_as() now require a SqlSafeStr to discourage SQL\n  injection; a runtime-built String no longer coerces. lur.db runs\n  script-authored SQL by design (user input is bound separately via `?`\n  placeholders, never concatenated), so wrap the dynamic statements in\n  sqlx::AssertSqlSafe — the explicit, audited opt-in. The static `lur_kv`\n  literals already satisfy the bound unchanged.\n\n141 tests pass (incl. lur.db / lur.kv / lur.db.tx); clippy -D warnings\nand fmt clean.\n\nCo-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>\n\n---------\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>\nCo-authored-by: Heng-Yi Wu <2316687+henry40408@users.noreply.github.com>\nCo-authored-by: Claude Opus 4.8 <noreply@anthropic.com>",
          "timestamp": "2026-06-27T15:30:28+08:00",
          "tree_id": "d28a8c1fa950b1438f886433243b5d052a248ed1",
          "url": "https://github.com/henry40408/lur/commit/fc8d6d41ecbe38c09a5cb07cd0b57e850ddf2018"
        },
        "date": 1782545517219,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 227118,
            "range": "± 4879",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5147,
            "range": "± 30",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 206162,
            "range": "± 2650",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "646ba7adbd39e9f9488646c1c3dbeb31276d7de2",
          "message": "ci: code coverage via cargo-llvm-cov, uploaded to Codecov (#30)\n\nAdd a coverage job: cargo-llvm-cov runs the suite through nextest with\nLLVM source-based instrumentation and emits lcov.info, which is uploaded\nto Codecov. Verified locally — 141 tests pass under instrumentation\n(~83% line / ~87% region coverage).\n\nCoverage is a signal, not a hard gate: codecov.yml marks the project and\npatch statuses informational, and the upload uses fail_ci_if_error:false,\nso neither a drop nor an upload hiccup blocks a merge (consistent with\nthe perf benchmark). The existing fmt/clippy/nextest jobs stay hard\ngates.\n\nNote: set a CODECOV_TOKEN repo secret (from codecov.io) so uploads are\nreliable; the public-repo tokenless path is a fallback.\n\nCo-authored-by: Claude Opus 4.8 <noreply@anthropic.com>",
          "timestamp": "2026-06-27T15:41:44+08:00",
          "tree_id": "7d4e7e2b4320b87b8dd2506ff9be68b8ef9ea81e",
          "url": "https://github.com/henry40408/lur/commit/646ba7adbd39e9f9488646c1c3dbeb31276d7de2"
        },
        "date": 1782546191261,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 256795,
            "range": "± 4910",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5063,
            "range": "± 45",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 206889,
            "range": "± 6574",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e39c017a725b3d63f6fca700870eba46ff172121",
          "message": "docs: add README, ARCHITECTURE, and MIT license (#31)\n\n* docs: add README with CLI reference and Lua API\n\nDocument the two run modes, the capability sandbox (strict/loose profiles,\nremoved Luau globals), the full CLI flag set with SIZE/DURATION grammar and\nconfig-file resolution, and the complete lur.* Lua API surface. Examples are\nverified against the built binary.\n\nCo-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>\n\n* docs: add MIT license\n\nAdd LICENSE.txt (MIT), declare the license in Cargo.toml, and point the\nREADME License section at it.\n\nCo-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>\n\n* docs: add ARCHITECTURE.md for developers\n\nAdd a developer-facing architecture guide covering the shared core (build_lua,\nsandbox ordering, the two-layer timeout), the capability/policy layer, the\none-shot and server execution paths (VM pool checkout, router with :param\nprecedence, request lifecycle, per-call isolation, cron, graceful shutdown),\nstate/storage, the async core, and config resolution. Link it from the README.\n\nAlso correct two README inaccuracies found while reading the code: routing\nsupports :param segments with static-beats-dynamic precedence (not exact-match),\nand handler responses honor status/body only (response headers are not yet\nwired). Both examples verified against the built binary.\n\nCo-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.8 <noreply@anthropic.com>",
          "timestamp": "2026-06-27T16:31:30+08:00",
          "tree_id": "a09ba65415d586e7b322682bea4ca1d4b52035b9",
          "url": "https://github.com/henry40408/lur/commit/e39c017a725b3d63f6fca700870eba46ff172121"
        },
        "date": 1782549158943,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 252805,
            "range": "± 3952",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5222,
            "range": "± 164",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 206202,
            "range": "± 5756",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "12bb0ab6be3f43b203fbb1f394c162053c16ff1f",
          "message": "chore: add cargo-deny supply-chain checks (#32)\n\nAdd deny.toml and a hard-gate `cargo-deny` CI job that checks advisories\n(RUSTSEC), bans, licenses, and sources on every push and PR. The license\nallowlist enumerates the permissive licenses present in the current graph;\nsources are restricted to crates.io; duplicate versions surface as warnings.\n\nAlso declare `license = \"MIT\"` in Cargo.toml so the crate itself passes the\nlicense check.\n\nCo-authored-by: Claude Opus 4.8 <noreply@anthropic.com>",
          "timestamp": "2026-06-27T16:34:13+08:00",
          "tree_id": "fc6f2bd2d10c7ed37ff6b0e0295d731a4d899b90",
          "url": "https://github.com/henry40408/lur/commit/12bb0ab6be3f43b203fbb1f394c162053c16ff1f"
        },
        "date": 1782549326560,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 261252,
            "range": "± 11771",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5291,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 208145,
            "range": "± 2803",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0d32e0b09842bf40bd516d3cd8f6779f982c0006",
          "message": "docs: add CLAUDE.md for Claude Code guidance (#33)\n\nAdd a concise CLAUDE.md pointing to the existing README/ARCHITECTURE docs,\nplus the commands and load-bearing sandbox/pool invariants that constrain\nedits.\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-06-27T18:47:08+08:00",
          "tree_id": "b9f16aa936e2393e2cc4305aa025ab6537a4033a",
          "url": "https://github.com/henry40408/lur/commit/0d32e0b09842bf40bd516d3cd8f6779f982c0006"
        },
        "date": 1782557307902,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 253618,
            "range": "± 4291",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5198,
            "range": "± 63",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 209492,
            "range": "± 6703",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4521cae1fa1ed708ddb751673408722409a16ef0",
          "message": "chore: adopt shared clippy lint set (#34)\n\nAdd the shared Embark-derived [lints.rust]/[lints.clippy] configuration to\nCargo.toml and resolve the resulting findings (idiomatic-Rust improvements:\ndoc_markdown, map_err_ignore, single_match_else, match_same_arms,\nunnested_or_patterns, needless_continue, map_unwrap_or). CI already runs clippy\nwith --all-targets.\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-06-27T22:42:04+08:00",
          "tree_id": "826f9a6ab91ff293bb26c7082fd29df5a8c9cd22",
          "url": "https://github.com/henry40408/lur/commit/4521cae1fa1ed708ddb751673408722409a16ef0"
        },
        "date": 1782571395850,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 255198,
            "range": "± 3657",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5342,
            "range": "± 31",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 206972,
            "range": "± 4355",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2067b6eb5abdc2c1659da3562e22d4e907412f18",
          "message": "ci: drop job-level name fields, use job keys for display (#36)\n\nStandardize CI job naming across repos: rely on the job key for the\nActions display name instead of an explicit `name:`. Removes the\njob-level names (fmt + clippy, nextest, coverage, perf gate, cargo-deny)\nso the convention matches the majority of sibling projects. Step-level\nnames are unaffected. No required status checks reference these contexts.\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-06-27T23:30:17+08:00",
          "tree_id": "54ddafb8d32312af19c1dc90b5ad260e43b2a1e4",
          "url": "https://github.com/henry40408/lur/commit/2067b6eb5abdc2c1659da3562e22d4e907412f18"
        },
        "date": 1782574278206,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 255021,
            "range": "± 4633",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5185,
            "range": "± 30",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 211199,
            "range": "± 2017",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "224ea4c1f791cf9ce3478e3f84c551de466ba057",
          "message": "build: add multi-arch musl Docker image and release workflow (#37)\n\nShip lur as a static-musl Docker image for linux/amd64 and linux/arm64.\n\n- Dockerfile cross-compiles with cargo-zigbuild: the builder is pinned to\n  the native build platform and zig targets each arch's musl triple, so no\n  qemu emulation is needed (arm64 builds at native speed). The runtime stage\n  is gcr.io/distroless/static (CA certs bundled, non-root, no shell).\n- scripts/docker-build.sh wraps buildx for local single-arch (--load) or\n  multi-arch (--push) builds.\n- .github/workflows/docker.yml builds and pushes to GHCR: :main tracks the\n  main branch, releases publish :X.Y.Z, :X.Y, and :latest. Actions are pinned\n  to commit SHAs.\n- README documents pulling and building the image.\n\nVerified locally: both arches build, run --version, complete a live HTTPS\nrequest through the distroless CA store, and run as non-root; images are\n~5.9MB. Single-invocation multi-arch build succeeds.\n\nCo-authored-by: Claude Opus 4.8 <noreply@anthropic.com>",
          "timestamp": "2026-06-27T23:51:41+08:00",
          "tree_id": "406a1eea5e5c8d52fb21dff86ae71d0c875b0c58",
          "url": "https://github.com/henry40408/lur/commit/224ea4c1f791cf9ce3478e3f84c551de466ba057"
        },
        "date": 1782575572501,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 254106,
            "range": "± 1922",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5345,
            "range": "± 88",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 207453,
            "range": "± 1026",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "111ae734b69919a8344dc722833e11e1b1dd13fe",
          "message": "ci: cache Docker build layers via GitHub Actions cache backend (#38)\n\nThe Docker workflow rebuilt the image from scratch on every run: the\nephemeral runner had no layer cache and build-push-action set no\ncache-from/cache-to. Add type=gha cache (mode=max) so layers like the\napt install, cargo-zigbuild build, and zig download are reused across\nruns.\n\nNote: this does not persist the in-Dockerfile cargo/target cache mounts,\nwhich are local to a runner and would need a separate mechanism.\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-06-28T00:47:31+08:00",
          "tree_id": "39b19caf9ed1f2ebc4943b47dbc1cd84fc689b97",
          "url": "https://github.com/henry40408/lur/commit/111ae734b69919a8344dc722833e11e1b1dd13fe"
        },
        "date": 1782578924461,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 255820,
            "range": "± 17001",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5276,
            "range": "± 100",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 207132,
            "range": "± 4167",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7f653bd20ccfda8e7ab8fa837b74f7902ec62fb1",
          "message": "feat: stamp lur --version with a layered version string (#40)\n\n`lur --version` reported the static Cargo.toml version (0.1.0) for every\nbuild. Resolve a meaningful, traceable version at compile time instead,\nlayered most-authoritative first:\n\n  1. the LUR_VERSION env var, if non-empty — the release workflow injects\n     the published tag, and the rolling :main image a <ref>-<short-sha>\n     marker;\n  2. else `git describe --tags --always --dirty` — local source builds get\n     <tag>-<n>-g<sha>[-dirty] (or a bare short sha);\n  3. else the literal \"dev\".\n\nA build.rs performs this resolution and emits it as a rustc-env that clap's\nversion attribute consumes via env!. The Docker build context excludes .git,\nso inside the image only steps 1 and 3 apply — which is why docker.yml\ncomputes the value (tag for a release, <ref>-<sha> otherwise) and passes it\nas a LUR_VERSION build-arg the Dockerfile exports into the cargo build.\nscripts/docker-build.sh forwards its TAG knob the same way.\n\nThis avoids depending on the Cargo.toml version field. The cli test pins the\noutput format and the override (lur <non-empty>, never 0.1.0) rather than a\nliteral, since the value is build-time-resolved. README documents the\nbehavior.\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-06-28T01:21:42+08:00",
          "tree_id": "866d4e9d8c3474d615a08f426319734622d4ea7a",
          "url": "https://github.com/henry40408/lur/commit/7f653bd20ccfda8e7ab8fa837b74f7902ec62fb1"
        },
        "date": 1782580975866,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 265221,
            "range": "± 11816",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5292,
            "range": "± 108",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 210879,
            "range": "± 6316",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7cbf91946f81667664eb313d94011dbc5c5dbf93",
          "message": "refactor: rename LUR_VERSION build env var to GIT_VERSION (#41)\n\nAdopt the sibling `noadd` project's convention so the version-stamp knob\nhas the same name across both repos. The build.rs env layer now also\ntreats the literal `dev` as unset (alongside empty), falling through to\n`git describe` — which lets the Dockerfile default `ARG GIT_VERSION=dev`\nwithout coincidentally stamping a real \"dev\" version.\n\nNo behavior change for releases or the rolling `:main` image: docker.yml\nstill injects the resolved value, and the Docker context excludes .git so\nan un-injected build resolves to \"dev\" as before.\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-06-28T01:41:41+08:00",
          "tree_id": "937e88a0fa1b9bcf2415642127bb5e93882af56c",
          "url": "https://github.com/henry40408/lur/commit/7cbf91946f81667664eb313d94011dbc5c5dbf93"
        },
        "date": 1782582168225,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 253280,
            "range": "± 18090",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5275,
            "range": "± 211",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 206940,
            "range": "± 1993",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "93e56dad3add704a3d3ea647ee0eb68ca74e505b",
          "message": "ci: drop blank lines between docker workflow steps (#42)\n\nEach step already begins with its own `- uses:`/`- id:` marker, so the blank\nlines between steps add nothing; keep only the top-level block separators.\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-06-28T16:13:29+08:00",
          "tree_id": "3bc052081a861f327abab8f2607fa1268664388b",
          "url": "https://github.com/henry40408/lur/commit/93e56dad3add704a3d3ea647ee0eb68ca74e505b"
        },
        "date": 1782634483774,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 255099,
            "range": "± 4239",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5204,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 206915,
            "range": "± 4471",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "edb54a779fe55a2182b88b6b43616ca5f4618c2e",
          "message": "chore(deps): bump codecov/codecov-action in the actions group (#39)\n\nBumps the actions group with 1 update: [codecov/codecov-action](https://github.com/codecov/codecov-action).\n\n\nUpdates `codecov/codecov-action` from 5.5.5 to 7.0.0\n- [Release notes](https://github.com/codecov/codecov-action/releases)\n- [Changelog](https://github.com/codecov/codecov-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/codecov/codecov-action/compare/0fb7174895f61a3b6b78fc075e0cd60383518dac...fb8b3582c8e4def4969c97caa2f19720cb33a72f)\n\n---\nupdated-dependencies:\n- dependency-name: codecov/codecov-action\n  dependency-version: 7.0.0\n  dependency-type: direct:production\n  update-type: version-update:semver-major\n  dependency-group: actions\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-06-28T16:18:48+08:00",
          "tree_id": "333d9da53611d67d8860dcc3bb876b6008f522d8",
          "url": "https://github.com/henry40408/lur/commit/edb54a779fe55a2182b88b6b43616ca5f4618c2e"
        },
        "date": 1782634796109,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 221860,
            "range": "± 6947",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5047,
            "range": "± 42",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 390377,
            "range": "± 1334",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "690fb54e056c45819ded410625c039cae0fee320",
          "message": "docs: unify README format (#43)\n\n* docs: add status badges to README\n\nBring lur's README in line with the sibling projects (comics, noadd,\nliftlog, rdrs) by adding the standard badge row: CI, Codecov, Release,\nLicense, Rust toolchain, Docker, Casual Maintenance, and Vibe Coded.\n\nThe Rust toolchain badge reads the channel from rust-toolchain.toml,\nwhich is added here pinned to `stable` to match lur's existing\nfloating-stable setup (CI uses dtolnay stable; the Docker base is\nrust:1-bookworm). This keeps the toolchain declarative without changing\nthe resolved version.\n\nCo-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>\n\n* docs: unify README header block and section naming\n\nAdd a one-line blockquote tagline under the title and normalize the\n\"Quick start\" heading to \"Quick Start\", matching the shared README\nformat adopted across the sibling projects.\n\nCo-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>\n\n* chore: pin rust-toolchain to 1.96.0\n\nPin the toolchain channel to a specific version instead of `stable`, so\nthe Rust toolchain badge and builds match the sibling projects (comics,\nnoadd, liftlog, rdrs all pin 1.96.0).\n\nCo-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.8 <noreply@anthropic.com>",
          "timestamp": "2026-06-28T17:11:11+08:00",
          "tree_id": "cb337af2296f8c3652f529b5dd28f2d91c6ebd9a",
          "url": "https://github.com/henry40408/lur/commit/690fb54e056c45819ded410625c039cae0fee320"
        },
        "date": 1782638079517,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 249092,
            "range": "± 2324",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5207,
            "range": "± 47",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 207266,
            "range": "± 1567",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "79acbfdbed7b70a4695927bf8dab04133d447012",
          "message": "feat: add lur.crypto capability (hashing, HMAC, hex, random, constant_eq) (#44)\n\n* docs: add lur.crypto design spec\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* docs: add lur.crypto implementation plan\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* feat(crypto): add lur.crypto module with hex encode/decode\n\n* feat(crypto): add sha256/sha512/sha1/md5 hashing\n\n* feat(crypto): add hmac_sha256/hmac_sha512/hmac_sha1\n\nAdds three HMAC functions to lur.crypto using hmac 0.12.1 (digest 0.10\ncompatible with existing sha2/sha1). Uses explicit per-algorithm closures\n(Hmac::<Sha256/Sha512/Sha1>::new_from_slice) rather than a generic helper\nbecause the D: Digest + BlockSizeUser bound requires additional CoreProxy\nconstraints that are fiddly to express generically. Tests assert RFC 4231\nJefe vectors for hmac_sha256/hmac_sha1 and byte-length for hmac_sha512.\n\n* feat(crypto): add constant_eq timing-safe comparison\n\n* feat(crypto): add random_bytes from the OS CSPRNG\n\n* docs(crypto): document lur.crypto and add end-to-end webhook test\n\n---------\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-06-28T23:06:37+08:00",
          "tree_id": "5ea846fe678fd64573f2f044f7b04170fae5266b",
          "url": "https://github.com/henry40408/lur/commit/79acbfdbed7b70a4695927bf8dab04133d447012"
        },
        "date": 1782659281673,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 231277,
            "range": "± 2665",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5347,
            "range": "± 30",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 206560,
            "range": "± 2375",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a6d587b4961e09f339c5a428447c5f19d0666510",
          "message": "feat(serve): let handlers set response headers (#45)\n\n* docs: add serve response headers design spec\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* docs: add serve response headers implementation plan\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-06-28T23:56:40+08:00",
          "tree_id": "27b838f523f96b6c18f3d38e0e28a0f987bd5e93",
          "url": "https://github.com/henry40408/lur/commit/a6d587b4961e09f339c5a428447c5f19d0666510"
        },
        "date": 1782662271727,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 228536,
            "range": "± 2119",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5275,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 392056,
            "range": "± 12333",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "21b92634c6fc693210c8ee85f8d64468b45ff4f4",
          "message": "feat: add lur.cookie capability (parse & serialize) (#46)\n\n* docs: add lur.cookie design spec\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* docs: add lur.cookie implementation plan\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* feat: add lur.cookie.parse\n\n* feat: add lur.cookie.serialize\n\n* docs: document lur.cookie\n\nAdd lur.cookie entry to the README Data & I/O section with parse/serialize\ninterface documentation, and update ARCHITECTURE capability-order line to\nreflect cookie's position after crypto in the build sequence.\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* test: broaden lur.cookie serialize rejection coverage; tighten max_age bound\n\n---------\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-06-29T22:37:11+08:00",
          "tree_id": "42642af28a1386e220fb043f6b943068f83d18fa",
          "url": "https://github.com/henry40408/lur/commit/21b92634c6fc693210c8ee85f8d64468b45ff4f4"
        },
        "date": 1782743903292,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 270313,
            "range": "± 2243",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5322,
            "range": "± 182",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 208178,
            "range": "± 926",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ed2d8a4367e3d824fca2c281818ee16dd7d1e891",
          "message": "feat(serve): expose parsed cookies as req.cookies (#47)\n\n* docs: add req.cookies design spec\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* docs: add req.cookies implementation plan\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* refactor: extract cookie_pairs as the shared cookie parser\n\n* feat(serve): expose parsed cookies as req.cookies\n\n* docs: include cookies in build_req rustdoc\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-06-29T23:17:06+08:00",
          "tree_id": "d3e6b383166a82f8d5e1b316790f77441cd42a9b",
          "url": "https://github.com/henry40408/lur/commit/ed2d8a4367e3d824fca2c281818ee16dd7d1e891"
        },
        "date": 1782746300116,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 269534,
            "range": "± 2465",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5271,
            "range": "± 541",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 242638,
            "range": "± 4954",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0ead9bfde77a993cb3a5bd5bb3a0d7ad236df2ae",
          "message": "feat: add lur.time capability (clocks + timestamp parsing) (#48)\n\n* docs: add lur.time design spec\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* docs: add lur.time implementation plan\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* feat: add lur.time clocks (now_ms, monotonic_ms)\n\n* feat: add lur.time parsers (parse_rfc3339, parse_http_date)\n\n* docs: document lur.time\n\n* refactor: tidy lur.time final-review nits\n\nMove httpdate to its correct alphabetical slot in Cargo.toml, order install_clocks before install_parsers, and note RFC 3339 requires an explicit offset.\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-06-29T23:59:21+08:00",
          "tree_id": "6f5aa93ce02c8163ddaa5f804fbb09b53826851b",
          "url": "https://github.com/henry40408/lur/commit/0ead9bfde77a993cb3a5bd5bb3a0d7ad236df2ae"
        },
        "date": 1782748832041,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 269529,
            "range": "± 3189",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5359,
            "range": "± 171",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 207965,
            "range": "± 2640",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "42e142cb96b19d05e20fdeff29a4b0e82607b6f1",
          "message": "feat(diagnostics): point errors at the user's script, render rustc-style (#49)\n\n* docs: add diagnostics design spec\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* docs: correct diagnostics spec exit-code description\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* docs: add diagnostics plan 1 (chunk naming + rendering)\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* feat(diagnostics): name script chunks from the CLI path\n\n* feat(diagnostics): rustc-style error renderer in one-shot mode\n\n* fix(diagnostics): reject line 0 in parse_location to avoid underflow\n\n* feat(diagnostics): render server handler/cron errors; document diagnostics\n\n* test(diagnostics): cover syntax-error path and column caret\n\nCloses the spec testing gap flagged in final review (item 8): the syntax-error render path and the column-present caret alignment were untested.\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-06-30T01:03:40+08:00",
          "tree_id": "2ee02b4e63336b59b21bb802f06c319d6bbdbe6f",
          "url": "https://github.com/henry40408/lur/commit/42e142cb96b19d05e20fdeff29a4b0e82607b6f1"
        },
        "date": 1782752732488,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 276725,
            "range": "± 2656",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5333,
            "range": "± 229",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 209736,
            "range": "± 5129",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "dd246ce6ce6d8af265efb1cf835b2ed7b6b52914",
          "message": "feat(diagnostics): lur-voiced capability argument errors (#50)\n\n* docs: add diagnostics plan 2 (capability arg messages)\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* feat(diagnostics): add argcheck helper for lur-voiced arg errors\n\n* feat(diagnostics): lur-voiced arg errors in lur.crypto\n\nMigrate all 8 create_function sites in lur.crypto to use\nargcheck::arg so type mismatches produce lur-voiced messages.\nThread fname through hash_fn<D>. Remove #[allow(dead_code)]\nfrom argcheck now that it has a real consumer.\n\nNote: in mlua+Luau, pcall errors from Rust are WrappedFailure\nuserdata (not plain strings); tostring() is required to get\nthe human-readable message in Lua assertions.\n\n* docs: fix plan 2 test idiom (tostring on pcall errors for luau)\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* feat(diagnostics): lur-voiced arg errors in base64/cookie/time/json\n\n* feat(diagnostics): lur-voiced arg errors in io/fs/env/log/state\n\n* docs: document lur-voiced capability argument errors\n\n---------\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-06-30T08:27:50+08:00",
          "tree_id": "b46e963adb9fb320f463f0f5426ff399f1e95e9f",
          "url": "https://github.com/henry40408/lur/commit/dd246ce6ce6d8af265efb1cf835b2ed7b6b52914"
        },
        "date": 1782779343826,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 272907,
            "range": "± 7732",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5141,
            "range": "± 175",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 207770,
            "range": "± 6834",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a030a1dfcbac09be59743fe81fe2c55b46bbd820",
          "message": "feat(diagnostics): colorize error output (NO_COLOR) + tidy #49 deferred polish (#51)\n\n* chore(diagnostics): unify error fallback payload and tidy #49 deferred polish\n\n- Out-of-range locations now fall back to `lur: {body}` like the\n  unparsable/line-zero cases, preserving the location text instead of\n  dropping it to just the message.\n- serve.rs: `as_deref().unwrap_or().to_owned()` over `clone().unwrap_or_else`.\n- ARCHITECTURE: regroup the diagnostics module-map row next to its\n  runtime/serve consumers and note the `lur: {body}` fallback.\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* feat(diagnostics): colorize error output, honoring NO_COLOR\n\nRender rustc-style diagnostics with ANSI color (bold-red `error:`/caret,\nbold-blue gutter and `-->`) when stderr is a TTY. Color is suppressed for\nnon-TTY stderr (pipe/redirect) and when NO_COLOR is set to a non-empty value\n(no-color.org de-facto standard).\n\n`render` gains a `color: bool`; the gate lives in `color_from_env` (pure,\nunit-tested truth table) wired by `stderr_color`. With color off every escape\nstring is empty, so plain output is byte-identical to before.\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-06-30T18:05:19+08:00",
          "tree_id": "a0ee4644194e2fd2b32a7c3bcecba0f95b651082",
          "url": "https://github.com/henry40408/lur/commit/a030a1dfcbac09be59743fe81fe2c55b46bbd820"
        },
        "date": 1782813988430,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 268241,
            "range": "± 6173",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5204,
            "range": "± 115",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 208210,
            "range": "± 1938",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c6da0b5aeb3ba298c268e79aa221a1126226791f",
          "message": "feat(docs): embedded `lur docs` cookbook — styled rendering + tested examples (#52)\n\n* docs(spec): guided-tour embedded `lur docs` cookbook design\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* docs(spec): render `lur docs` via pulldown-cmark + hand-rolled ANSI sink\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* docs(plan): guided-tour implementation plan; spec covers kv+async\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* refactor(color): extract shared NO_COLOR/TTY gate into src/color.rs\n\n* feat(docs): markdown renderer for lur docs over pulldown-cmark\n\n* feat(docs): add lur docs subcommand and guide skeleton\n\n* test(docs): run guide lua examples + assert capability coverage\n\n* docs(guide): json, base64, crypto, cookie, time sections\n\n* docs(guide): log, io, args, state, async sections\n\n* docs(guide): fs, env, db, kv sections\n\n* docs(guide): http, serve sections; document new modules\n\n* fix(docs): strengthen guide harness floor; tidy renderer per review\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* docs(spec): lur docs render overhaul — glamour-aligned layout + Lua highlight\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* docs(plan): lur docs render overhaul implementation plan\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* feat(docs): hand-rolled Lua syntax highlighter\n\n* feat(docs): glamour-aligned heading hierarchy and framed code blocks\n\n* fix(docs): indent wrapped body lines to section margin; review tidy\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* test(docs): function-level coverage guard; example every lur API\n\nA reflection-based guard walks the live lur table and asserts every exposed\nfunction is called in a guide code block, then fills the 8 gaps it surfaced\n(async.race/any, http.request/put/patch/delete/head, stdin.read).\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-06-30T22:30:58+08:00",
          "tree_id": "8e6c4e62080b2b3b1d3507238f39b222ae71661a",
          "url": "https://github.com/henry40408/lur/commit/c6da0b5aeb3ba298c268e79aa221a1126226791f"
        },
        "date": 1782830077013,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 272370,
            "range": "± 3407",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5367,
            "range": "± 97",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 207864,
            "range": "± 4350",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6f8220bb09e4345e85e8aea1bf5390538c86d1fb",
          "message": "fix(diagnostics): align caret under tab-indented source lines (#53)\n\nThe caret line padded with single spaces counted from the byte offset of\nthe first non-whitespace char. A leading tab is one byte but renders to a\ntab stop, so the caret drifted left of the statement on tab-indented code.\nMirror the source prefix character-for-character instead — keep tabs as\ntabs, count other chars (multibyte-safe) as single spaces — so the caret\nlands at the same terminal tab stop as the code it points at.\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-06-30T22:51:24+08:00",
          "tree_id": "9a03665c1de1825096d82fed113e55aa177a0a59",
          "url": "https://github.com/henry40408/lur/commit/6f8220bb09e4345e85e8aea1bf5390538c86d1fb"
        },
        "date": 1782831212452,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 276697,
            "range": "± 2379",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5268,
            "range": "± 330",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 207331,
            "range": "± 1640",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "47bedea2dd1439bb7b2e3265b0816a949b30c460",
          "message": "feat(storage): atomic operations for lur.kv & lur.state + db busy handling (#54)\n\n* docs(spec): storage atomic operations — kv/state parity + db busy handling\n\nDesign for: lur.kv atomic ops (incr/decr, add, cas, update) over SQLite,\nmatching primitives on lur.state (cas, add, decr; incr → integer), and\nbusy handling for lur.db (busy_timeout + BEGIN IMMEDIATE for tx/update).\nAlso fixes a latent lur.kv.get crash on non-BLOB cells via a type-aware\ndecoder.\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* docs(plan): storage atomic operations implementation plan\n\n8 tasks: extract kv module + type-aware get, db busy handling\n(busy_timeout + BEGIN IMMEDIATE), kv add/cas/incr/decr/update,\nstate integer incr + decr/cas/add, and docs.\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* refactor(kv): extract lur.kv into its own module; type-aware get\n\n* feat(db): busy_timeout + BEGIN IMMEDIATE write transactions\n\n* feat(kv): add (set-if-absent) and cas (compare-and-set)\n\n* feat(kv): integer incr/decr counters with a non-integer guard\n\n* fix(kv): voice incr_by errors per-function (incr/decr)\n\n* feat(kv): update (read-modify-write) with a re-entry guard\n\n* fix(kv): roll back update transaction on read/write/commit errors\n\n* feat(state): integer incr + decr (reject fractional/non-integer)\n\n* fix(kv): reject fractional incr/decr step (Luau truncates silently)\n\nCo-Authored-By: Claude Sonnet 4.6 <noreply@anthropic.com>\n\n* feat(state): add lur.state.cas (value-based CAS) and lur.state.add (set-if-absent)\n\n- Derive `PartialEq` on `Prim` to enable value comparison\n- Add `StateStore::cas_value(key, expected, new) -> bool`: snapshots current\n  value, compares by value (not version), then delegates to `compare_and_set`\n- Wire `lur.state.cas(key, expected, new)` and `lur.state.add(key, value)` into\n  the install function with `argcheck` key validation and re-entry guard\n- Add runnable assert-based examples for `cas` and `add` in docs/GUIDE.md\n- Add five integration tests covering all four nil/value combos and error voicing\n\n* refactor(state): use shared argcheck::integer_arg helper\n\n* docs: document kv/state atomic ops and db busy handling\n\n* fix(db): roll back tx on commit failure; test REAL decode; doc cas/update caveats\n\n---------\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-07-01T02:12:14+08:00",
          "tree_id": "8a27a83c98430fbc039d063879423980e11760fe",
          "url": "https://github.com/henry40408/lur/commit/47bedea2dd1439bb7b2e3265b0816a949b30c460"
        },
        "date": 1782843214768,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 291439,
            "range": "± 5771",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5207,
            "range": "± 60",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 210921,
            "range": "± 4445",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a6dfcef728fb7d15858b62d29b3eeadd7cf86f0f",
          "message": "test(kv): verify incr atomicity under concurrent writers (#55)\n\nTwo writer threads, each its own Runtime + SQLite pool pointing at one db\nfile, run a tight lur.kv.incr loop; the final counter must equal threads ×\nper-thread exactly, proving the single guarded upsert loses no update when\nWAL serializes concurrent writers (one writes, the other waits out the lock\nvia busy_timeout and retries). The counter is seeded in one thread first so\nthe workers contend on writes, not on the cold-open WAL-mode switch.\n\nTwo writers, not more: 3+ threads hammering one key can thundering-herd into\nbusy_timeout exhaustion on a slow CI runner — a SQLite write-contention\ncharacteristic, not an atomicity defect — and two writers already exercise\nthe serialize-and-retry path the claim is about.\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-07-01T02:26:44+08:00",
          "tree_id": "bcc9cd3e1760b7df02a2274b0d663502d3bdb3ec",
          "url": "https://github.com/henry40408/lur/commit/a6dfcef728fb7d15858b62d29b3eeadd7cf86f0f"
        },
        "date": 1782844082200,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 292465,
            "range": "± 5525",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5243,
            "range": "± 100",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 208231,
            "range": "± 8971",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "400b98b60c2cf081a7b19b8657e061c94cb2abc7",
          "message": "feat(storage): retry-with-jitter for SQLite write-lock contention (#56)\n\n* docs(spec): DB write retry-with-jitter design\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* docs(plan): DB write retry-with-jitter implementation plan\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* feat(storage): retry-with-jitter for db.exec busy contention\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* feat(storage): retry begin_immediate lock acquisition (db.tx, kv.update)\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* feat(storage): retry-with-jitter for kv add/cas/incr/decr; bump concurrency guard to 4 writers\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* docs(storage): describe db retry-with-jitter and 200ms busy_timeout\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* test(storage): run is_busy syntax-error check on a held connection\n\nThe pool (max 2) is fully checked out by the two lock-holding connections, so\nexecuting the non-busy syntax query against the pool blocked on connection\nacquisition for the full 30 s timeout and asserted against a PoolTimedOut error\nrather than a genuine syntax error. Run it on the already-held connection: the\ntest now exercises a real non-busy DB error and finishes in milliseconds.\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-07-01T09:18:30+08:00",
          "tree_id": "5c71c7a989d61b4c2b3edb241e8fdd4b554da809",
          "url": "https://github.com/henry40408/lur/commit/400b98b60c2cf081a7b19b8657e061c94cb2abc7"
        },
        "date": 1782868787653,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 263195,
            "range": "± 2931",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5200,
            "range": "± 308",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 206449,
            "range": "± 1548",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "31d220266aad6011134187a24d1e6e690ad8f57d",
          "message": "refactor(storage): extract backend seam (PostgreSQL support, Phase 1) (#57)\n\n* docs(spec): storage backend seam (Phase 1 of PostgreSQL support)\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* docs(plan): storage backend seam (PostgreSQL Phase 1) implementation plan\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* refactor(storage): move SQLite leaf helpers into storage/sqlite.rs\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* refactor(storage): add Backend seam and migrate lur.db onto it\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* fix(storage): bind kv.update value as BLOB via dedicated kv_update backend method\n\nFixes a TEXT-vs-BLOB storage-class regression from the generic bind path that broke lur.kv.cas on keys written via kv.update.\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* refactor(storage): migrate lur.kv onto Backend methods; drop transitional pool accessor\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* docs(storage): document the backend seam in ARCHITECTURE\n\nPerf gate: cargo bench --bench runtime after Tasks 1-3 vs. the pre-refactor\nbaseline shows all three benchmarks flat/within noise (vm_cold_start +1.3-1.8%,\ntrivial_script +0.3-0.85%, compute_loop_hook_overhead -1.2-0%) — well under the\n5% regression threshold, so no blocking regression.\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* fix(storage): scope kv.update reentrancy guard to the transform only\n\nThe IN_KV_UPDATE guard was spanning kv.update's whole transaction (begin/read/write/commit awaits), not just the user transform, so a sibling lur.async kv/db call polled while an update was parked on DB I/O was spuriously rejected as re-entry.\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* docs(spec): correct kv.update guard-scope equivalence premise\n\nThe earlier equivalence argument covered same-stack nesting but overlooked\nlur.async concurrent interleaving; require the narrow guard window instead.\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-07-01T11:43:26+08:00",
          "tree_id": "18fdf1f66aa49435a02642212166fd8a80d48358",
          "url": "https://github.com/henry40408/lur/commit/31d220266aad6011134187a24d1e6e690ad8f57d"
        },
        "date": 1782877486868,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 262209,
            "range": "± 6046",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5178,
            "range": "± 178",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 208100,
            "range": "± 3198",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "85f6f04297c535bb26b59d6f0631a6bb7d5f1203",
          "message": "feat(storage): PostgreSQL backend (PG support Phase 2) (#58)\n\n* docs(storage): design spec for PostgreSQL backend (Phase 2)\n\nAdds the Postgres variant behind the Phase 1 storage seam. Key decisions:\nnative placeholders per backend (no translation), kind-discriminated kv\nschema mapping the neutral model 1:1, retry stays SQLite-only, and the\nload-bearing correctness model — single-statement ops at READ COMMITTED,\ndb.tx/kv.update at SERIALIZABLE and documented as fallible (40001 surfaces;\ncaller decides retry/pcall). rustls TLS via sslmode; docker-compose.yaml +\nCI service for tests.\n\nCo-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>\n\n* docs(storage): Phase 2 implementation plan + spec refinements\n\nPlan decomposes the PostgreSQL backend into vertical slices (db.exec/query →\ndb.tx → kv → kv.update → SERIALIZABLE fallibility → docs), each independently\ntestable against a docker-compose Postgres. Spec refined to match sqlx reality:\nrow mapping is R1 (core types map, non-core raise a cast-to-text error, since\nsqlx returns binary and cannot generically stringify), and RuntimeConfig.db_path\nstays Option<PathBuf> with scheme detection internal to storage (preserves the\nunchanged-existing-tests constraint).\n\nCo-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>\n\n* build(storage): enable sqlx postgres + rustls, add PG compose & CI service\n\n* feat(storage): PostgreSQL backend db.exec/db.query behind the seam\n\n* feat(storage): db.tx over a SERIALIZABLE Postgres transaction\n\n* feat(storage): Postgres kv get/set/delete/add/cas/incr\n\n* docs(storage): restore begin() doc comment orphaned by kv insertion\n\n* feat(storage): Postgres kv.update (SERIALIZABLE read-modify-write)\n\nImplements PgBackend::kv_update: a BEGIN ISOLATION LEVEL SERIALIZABLE\ntransaction on a pinned connection that reads the current value\n(type-aware, via kv_row_to_bytes), calls the Lua transform, then\nwrites the returned string as kind=0 bytes (cas-comparable) or deletes\non nil, committing or rolling back and re-raising on any error. No\nretry — a 40001 conflict surfaces to the caller unchanged (SQLite-only\nretry stays as-is). Replaces the last \"not yet implemented\" arm in\nstorage/mod.rs.\n\nAlso adds .config/nextest.toml to serialize the `pg` test binary: the\nnew kv_update tests run SERIALIZABLE transactions against the shared\nlur_kv table, and PostgreSQL's predicate locking can produce false-\npositive 40001 conflicts when those interleave with the other kv_*\npg tests running concurrently. Confirmed via repeated runs: reliably\ngreen serialized, reliably flaky (~every run) at default parallelism.\n\n* test(storage): Postgres SERIALIZABLE db.tx is fallible and pcall-catchable\n\n* docs(storage): document the PostgreSQL backend and fallible tx contract\n\n* ci(storage): add Postgres service to the coverage job\n\nThe coverage job runs the full suite (incl. tests/pg.rs) under llvm-cov\ninstrumentation. CI is set on every GitHub Actions job, so the pg tests'\nCI-hard-fail-when-unreachable path fired there because only the  job\nhad a Postgres service. Mirror that service onto the coverage job so the pg\ntests run (and get covered) instead of hard-failing.\n\nCo-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.8 <noreply@anthropic.com>",
          "timestamp": "2026-07-02T01:01:35+08:00",
          "tree_id": "055f4fe4579f94707857423ceb29cf2c16984078",
          "url": "https://github.com/henry40408/lur/commit/85f6f04297c535bb26b59d6f0631a6bb7d5f1203"
        },
        "date": 1782925396770,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 294326,
            "range": "± 6526",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5214,
            "range": "± 55",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 208278,
            "range": "± 7573",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8b70cd75029c8bbabdd876cc55cb2af78d5e53e4",
          "message": "fix: roll back cancelled db/kv transactions synchronously (#59)\n\n* docs(spec): transaction cancellation safety design\n\nFix two cancellation-during-transform resource leaks (backlog items 0\nand 0b): the IN_KV_UPDATE thread-local poison and the pinned connection\nleft mid-transaction. Design C: rollback-on-drop guard + synchronous\nRAII flag guard, preserving the existing isolation choices.\n\nCo-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>\n\n* docs(plan): transaction cancellation safety implementation plan\n\nThree tasks: (1) IN_KV_UPDATE RAII guard; (2) SQLite rollback-on-drop\nguard + kv_update refactor; (3) Postgres mirror + docs. Each with\ndeterministic single-connection regression tests.\n\nCo-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>\n\n* fix(kv): restore IN_KV_UPDATE via RAII guard on cancellation\n\nA kv.update transform cancelled mid-await left IN_KV_UPDATE stuck true,\npoisoning later kv/db calls on the pooled VM. Replace the manual\nset(true)/set(false) with an RAII guard whose Drop restores the prior\nvalue on every exit path (return, error, cancellation).\n\nCo-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>\n\n* fix(storage): roll back pinned SQLite tx on cancellation\n\nA db.tx body or kv.update transform cancelled mid-flight dropped the\npinned connection inside an open BEGIN IMMEDIATE, returning it to the\npool mid-transaction. Add a rollback-on-drop guard (Drop for\nSqliteTransaction + a PinnedTx wrapper for kv_update) that best-effort\nrolls back via a detached task so the connection returns clean.\n\nCo-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>\n\n* fix(storage): roll back pinned Postgres tx on cancellation\n\nMirror the SQLite cancellation-safety fix for Postgres, where a\ncancelled db.tx/kv.update left the connection idle-in-transaction holding\na SERIALIZABLE snapshot + row locks on the shared operator DB. Add\nDrop for PgTransaction + a PinnedTx wrapper for kv_update that detaches a\nbest-effort ROLLBACK. Adds a deterministic single-connection regression\ntest (in the pg-serial nextest group) and documents the invariant.\n\nCo-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>\n\n* fix(db): roll back run_tx transaction synchronously on cancellation\n\ndb.tx wrapped its Transaction in an Arc cloned into the exec/query Lua\nclosures, so a cancelled handler only dropped run_tx's local ref and the\nrollback was deferred to Luau GC — on Postgres holding SERIALIZABLE locks\non the shared DB until an idle VM's next GC. Hand the closures Weak refs so\nrun_tx holds the only strong Arc; cancellation drops it and fires\nTransaction::Drop (the detached ROLLBACK) synchronously, matching kv.update.\n\nAdd a run_tx-path regression test driving the real Arc/closure structure\nwith a single-connection pool.\n\nCo-Authored-By: Claude Opus 4.8 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.8 <noreply@anthropic.com>",
          "timestamp": "2026-07-02T08:58:18+08:00",
          "tree_id": "07bed2b89ec1a887476dce024d7e6ac7ec9c856a",
          "url": "https://github.com/henry40408/lur/commit/8b70cd75029c8bbabdd876cc55cb2af78d5e53e4"
        },
        "date": 1782953984722,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 294696,
            "range": "± 2473",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5187,
            "range": "± 442",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 209252,
            "range": "± 9020",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "829536c90a16702f4ce318336630010f85b00432",
          "message": "refactor: adopt tracing for serve-mode runtime events (#62)\n\nServe daemon runtime events (listening, connection error, shutdown\ndrain, handler error, cron timeout, cron error) now emit through\ntracing instead of eprintln!, gated by RUST_LOG (fallback\nerror,lur=info) and selectable via --log-format/LOG_FORMAT\n(full/compact/pretty/json). One-shot mode and user-facing CLI errors\nare unchanged and keep eprintln!.",
          "timestamp": "2026-07-05T20:53:13+08:00",
          "tree_id": "1acdff78c239156e865a8b4837d392f7714dd162",
          "url": "https://github.com/henry40408/lur/commit/829536c90a16702f4ce318336630010f85b00432"
        },
        "date": 1783256120671,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 261666,
            "range": "± 3749",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5179,
            "range": "± 88",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 206171,
            "range": "± 6958",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b3a4d81d03716dae1f238d4052ac95c03604e749",
          "message": "chore(deps): bump taiki-e/install-action in the actions group (#60)\n\nBumps the actions group with 1 update: [taiki-e/install-action](https://github.com/taiki-e/install-action).\n\n\nUpdates `taiki-e/install-action` from 2.82.1 to 2.82.5\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/8b3c737da4b541bf0fb5a3e0488ff20535badac9...bffeee26d4db9be238a4ea78d8826604ebcb594d)\n\n---\nupdated-dependencies:\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.82.5\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: actions\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-07-05T21:19:27+08:00",
          "tree_id": "bd7d4f8fdd805089469b383bc07df5e03f85e571",
          "url": "https://github.com/henry40408/lur/commit/b3a4d81d03716dae1f238d4052ac95c03604e749"
        },
        "date": 1783257660071,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 299558,
            "range": "± 8748",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5341,
            "range": "± 96",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 207526,
            "range": "± 3391",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ed93c137a51d03b47108e99dba3a8218167e6ec9",
          "message": "chore(deps): bump the cargo group across 1 directory with 5 updates (#61)\n\n* chore(deps): bump the cargo group across 1 directory with 5 updates\n\nBumps the cargo group with 5 updates in the / directory:\n\n| Package | From | To |\n| --- | --- | --- |\n| [getrandom](https://github.com/rust-random/getrandom) | `0.2.17` | `0.4.3` |\n| [hmac](https://github.com/RustCrypto/MACs) | `0.12.1` | `0.13.0` |\n| [md-5](https://github.com/RustCrypto/hashes) | `0.10.6` | `0.11.0` |\n| [sha1](https://github.com/RustCrypto/hashes) | `0.10.6` | `0.11.0` |\n| [sha2](https://github.com/RustCrypto/hashes) | `0.10.9` | `0.11.0` |\n\n\n\nUpdates `getrandom` from 0.2.17 to 0.4.3\n- [Changelog](https://github.com/rust-random/getrandom/blob/master/CHANGELOG.md)\n- [Commits](https://github.com/rust-random/getrandom/compare/v0.2.17...v0.4.3)\n\nUpdates `hmac` from 0.12.1 to 0.13.0\n- [Commits](https://github.com/RustCrypto/MACs/compare/hmac-v0.12.1...hmac-v0.13.0)\n\nUpdates `md-5` from 0.10.6 to 0.11.0\n- [Commits](https://github.com/RustCrypto/hashes/compare/md-5-v0.10.6...md2-v0.11.0)\n\nUpdates `sha1` from 0.10.6 to 0.11.0\n- [Commits](https://github.com/RustCrypto/hashes/compare/sha1-v0.10.6...sha1-v0.11.0)\n\nUpdates `sha2` from 0.10.9 to 0.11.0\n- [Commits](https://github.com/RustCrypto/hashes/compare/sha2-v0.10.9...sha2-v0.11.0)\n\n---\nupdated-dependencies:\n- dependency-name: getrandom\n  dependency-version: 0.4.3\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: cargo\n- dependency-name: hmac\n  dependency-version: 0.13.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: cargo\n- dependency-name: md-5\n  dependency-version: 0.11.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: cargo\n- dependency-name: sha1\n  dependency-version: 0.11.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: cargo\n- dependency-name: sha2\n  dependency-version: 0.11.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: cargo\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\n\n* fix(crypto): adapt to getrandom 0.4 and RustCrypto 0.11/0.13 APIs\n\nThe dependency bump renames getrandom::getrandom to getrandom::fill and\nmoves Mac::new_from_slice to the KeyInit trait. Update the call sites and\nimports so the crate compiles against the new versions.\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n---------\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>\nCo-authored-by: Heng-Yi Wu <2316687+henry40408@users.noreply.github.com>\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-07-05T21:27:11+08:00",
          "tree_id": "bd7158af59cf2271ef82e54b4d188dbcc9346b2c",
          "url": "https://github.com/henry40408/lur/commit/ed93c137a51d03b47108e99dba3a8218167e6ec9"
        },
        "date": 1783258133213,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 295638,
            "range": "± 3207",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5194,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 206353,
            "range": "± 3729",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3a556a888ee109e1e77e4e09f1ddfef3c5f0d54b",
          "message": "chore(deps): bump the actions group with 5 updates (#63)\n\n* chore(deps): bump the actions group with 5 updates\n\nBumps the actions group with 5 updates:\n\n| Package | From | To |\n| --- | --- | --- |\n| [taiki-e/install-action](https://github.com/taiki-e/install-action) | `2.82.5` | `2.82.8` |\n| [docker/setup-buildx-action](https://github.com/docker/setup-buildx-action) | `4.1.0` | `4.2.0` |\n| [docker/login-action](https://github.com/docker/login-action) | `4.2.0` | `4.4.0` |\n| [docker/metadata-action](https://github.com/docker/metadata-action) | `6.1.0` | `6.2.0` |\n| [docker/build-push-action](https://github.com/docker/build-push-action) | `7.2.0` | `7.3.0` |\n\n\nUpdates `taiki-e/install-action` from 2.82.5 to 2.82.8\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/bffeee26d4db9be238a4ea78d8826604ebcb594d...c93ccc03e00cd0e08e494f5fd058a6c55a6a1907)\n\nUpdates `docker/setup-buildx-action` from 4.1.0 to 4.2.0\n- [Release notes](https://github.com/docker/setup-buildx-action/releases)\n- [Commits](https://github.com/docker/setup-buildx-action/compare/d7f5e7f509e45cec5c76c4d5afdd7de93d0b3df5...bb05f3f5519dd87d3ba754cc423b652a5edd6d2c)\n\nUpdates `docker/login-action` from 4.2.0 to 4.4.0\n- [Release notes](https://github.com/docker/login-action/releases)\n- [Commits](https://github.com/docker/login-action/compare/650006c6eb7dba73a995cc03b0b2d7f5ca915bee...af1e73f918a031802d376d3c8bbc3fe56130a9b0)\n\nUpdates `docker/metadata-action` from 6.1.0 to 6.2.0\n- [Release notes](https://github.com/docker/metadata-action/releases)\n- [Commits](https://github.com/docker/metadata-action/compare/80c7e94dd9b9319bd5eb7a0e0fe9291e23a2a2e9...dc802804100637a589fabce1cb79ff13a1411302)\n\nUpdates `docker/build-push-action` from 7.2.0 to 7.3.0\n- [Release notes](https://github.com/docker/build-push-action/releases)\n- [Commits](https://github.com/docker/build-push-action/compare/f9f3042f7e2789586610d6e8b85c8f03e5195baf...53b7df96c91f9c12dcc8a07bcb9ccacbed38856a)\n\n---\nupdated-dependencies:\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.82.8\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: actions\n- dependency-name: docker/setup-buildx-action\n  dependency-version: 4.2.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: actions\n- dependency-name: docker/login-action\n  dependency-version: 4.4.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: actions\n- dependency-name: docker/metadata-action\n  dependency-version: 6.2.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: actions\n- dependency-name: docker/build-push-action\n  dependency-version: 7.3.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: actions\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\n\n* chore(deny): temporarily ignore RUSTSEC-2026-0204\n\ncrossbeam-epoch 0.9.18 (dev/bench-only, via criterion) trips\nRUSTSEC-2026-0204. The fix (>=0.9.20) was published 2026-07-06, still\ninside the 7-day dependency cooldown, so ignore the advisory to unblock\nCI. Tracked for removal once the update lands.\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n---------\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>\nCo-authored-by: Heng-Yi Wu <2316687+henry40408@users.noreply.github.com>\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-07-12T16:30:54+08:00",
          "tree_id": "b732972ddcd2a9f7b7a46f5075a6a66b59ba4803",
          "url": "https://github.com/henry40408/lur/commit/3a556a888ee109e1e77e4e09f1ddfef3c5f0d54b"
        },
        "date": 1783845290313,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 261443,
            "range": "± 3139",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4993,
            "range": "± 35",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 207189,
            "range": "± 3441",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2c28e97306952fd93a5a853cd302ffcbda93f4ac",
          "message": "chore(deps): bump crossbeam-epoch past RUSTSEC-2026-0204 cooldown (#65)\n\n* chore(deps): bump crossbeam-epoch past RUSTSEC-2026-0204 cooldown\n\ncrossbeam-epoch 0.9.18 -> 0.9.20 (pulled transitively via criterion for\nbenches). The fix for RUSTSEC-2026-0204 landed in 0.9.20, published\n2026-07-06, which is now past our 7-day dependency cooldown.\n\nDrop the temporary RUSTSEC-2026-0204 entry from the deny.toml advisories\nignore list (and its explanatory comment) now that the advisory is\nresolved by the bump.\n\nCloses #64.\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n* chore(deny): ignore yanked spin@0.9.8 until cooldown clears\n\nspin 0.9.8's back-catalog was yanked 2026-07-13 for a UB fix in Once's\ninto_inner family. We only reach spin via Mutex (flume/multer), so the UB\nis unreachable; this silences the yanked = \"deny\" gate until spin 0.9.9\nages out of the 7-day cooldown. Tracked in #66.\n\nCo-Authored-By: Claude Opus 4.8 (1M context) <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-07-14T16:06:36+08:00",
          "tree_id": "88b5dfc5303df938ea15b5054d61a5432adcafd5",
          "url": "https://github.com/henry40408/lur/commit/2c28e97306952fd93a5a853cd302ffcbda93f4ac"
        },
        "date": 1784016494391,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 294955,
            "range": "± 16419",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5100,
            "range": "± 187",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 206408,
            "range": "± 4894",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c8b7469f4c69f473d743381352ba8249db05458e",
          "message": "chore: default --bind to all interfaces (0.0.0.0:8080) (#67)\n\nChange the default listener address from 127.0.0.1:8080 to 0.0.0.0:8080\nso a reverse proxy in a separate container can reach the server\n(loopback is not reachable across container network namespaces),\naligning with the sibling services. The port is unchanged and --bind\nremains overridable. README is updated to match.\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-07-14T23:36:52+08:00",
          "tree_id": "e36df156e07bfa4ec9984af0b888bfb12e5f1f80",
          "url": "https://github.com/henry40408/lur/commit/c8b7469f4c69f473d743381352ba8249db05458e"
        },
        "date": 1784043512113,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 238617,
            "range": "± 4141",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4507,
            "range": "± 39",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 441579,
            "range": "± 4179",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "46f0d5c7340f77a57c1e35c7c9990849a89377dd",
          "message": "fix: default serve --bind to loopback; read BIND env (#68)\n\n`lur serve` bound 0.0.0.0:8080 by compile-time default, so a bare-metal run\nwith nothing set listened on all interfaces — exposed without a firewall.\nDefault to loopback instead.\n\nAlso wire the --bind arg to the BIND env var (it was CLI-only), and set\nBIND=0.0.0.0:8080 in the container image so the server is reachable by a\nreverse proxy there while staying overridable via -e / compose environment.\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-07-15T09:41:48+08:00",
          "tree_id": "67c44c9258be680431aa3db1a4e00e9cd3d9119b",
          "url": "https://github.com/henry40408/lur/commit/46f0d5c7340f77a57c1e35c7c9990849a89377dd"
        },
        "date": 1784079820979,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 296119,
            "range": "± 5619",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5183,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 213310,
            "range": "± 13462",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "56f33523531d04daddb4016788a2840d6d837709",
          "message": "chore(deps): bump taiki-e/install-action in the actions group (#70)\n\nBumps the actions group with 1 update: [taiki-e/install-action](https://github.com/taiki-e/install-action).\n\n\nUpdates `taiki-e/install-action` from 2.82.8 to 2.83.1\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/c93ccc03e00cd0e08e494f5fd058a6c55a6a1907...2ca9b94c269419b7b0c711c09d0b21c4e1d51145)\n\n---\nupdated-dependencies:\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.83.1\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: actions\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-07-19T01:21:07+08:00",
          "tree_id": "27d54687bcf3db84ce642717264d60799af00cdb",
          "url": "https://github.com/henry40408/lur/commit/56f33523531d04daddb4016788a2840d6d837709"
        },
        "date": 1784395530644,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 273246,
            "range": "± 3272",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5337,
            "range": "± 62",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 209604,
            "range": "± 6302",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4655243922a839dd32f5f7567d477810b1fff0c2",
          "message": "chore: converge clippy lint config onto lint groups (#72)\n\nReplace the frozen, itemised Embark lint list (pinned to the now-archived repo)\nwith a group-based config: `all` + `pedantic` as warn groups, the noisy /\nlow-signal pedantic lints opted back out, and the restriction + nursery lints\nkept itemised. Shorter, auto-tracks new pedantic lints, same signal.\n\n`cast_sign_loss` / `float_cmp` stay as warnings; the occurrences here were\naudited safe and annotated with `#[allow(..., reason = \"...\")]`. Other surfaced\nlints fixed in place: let-else conversions, `writeln!` instead of\n`push_str(&format!(..))`, `is_err()` instead of `!is_ok()`, explicit\n`Arc::default()`, and the machine-applicable pedantic autofixes.\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-07-20T08:15:37+08:00",
          "tree_id": "f774caf1cb1483e48dddadb0e94823eb9097eaeb",
          "url": "https://github.com/henry40408/lur/commit/4655243922a839dd32f5f7567d477810b1fff0c2"
        },
        "date": 1784506618042,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 209908,
            "range": "± 1950",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4152,
            "range": "± 105",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 165093,
            "range": "± 2975",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "eaf352359a1477af7f895b25638d827f024fabd9",
          "message": "fix: bump spin to 0.9.9 and drop yanked-ignore (#73)\n\nspin 0.9.8's back-catalog was yanked 2026-07-13 for a UB fix in the\n`Once::*into_inner*` APIs (unreachable for us — reached only transitively\nvia flume, which uses `spin::Mutex` only). The fix, spin 0.9.9, has now\ncleared the 7-day dependency cooldown.\n\n- `cargo update -p spin --precise 0.9.9` (satisfies flume's ^0.9; no sqlx bump)\n- Remove the `spin@0.9.8` entry from deny.toml's advisories ignore list\n- `cargo deny check advisories` passes without it\n\nCloses #66\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-07-22T06:45:26+08:00",
          "tree_id": "9725edd5973cf94f8b9dc7639126aaa4474a3209",
          "url": "https://github.com/henry40408/lur/commit/eaf352359a1477af7f895b25638d827f024fabd9"
        },
        "date": 1784674029693,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 241392,
            "range": "± 7806",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4740,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 451221,
            "range": "± 7130",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7779a9a65620d1d49925db9933babca6e6ba3b99",
          "message": "test: retry the two SQLite concurrent-writer tests under nextest (#74)\n\n`db_exec_survives_concurrent_writers` and `db_tx_survives_concurrent_writers`\nassert that `retry_busy` masks every SQLITE_BUSY under contention. On a heavily\nloaded CI runner the cumulative stall can briefly exceed the busy_timeout +\njittered-retry budget and surface a genuine busy error, making them\ntiming-sensitive (both passed on rerun in #73's CI).\n\nAdd a targeted nextest override giving only these two tests `retries = 2`. Each\nrun uses a fresh tempdir DB with no cross-run side effects, so a retry is\nidempotent and cannot mask a real regression; every other test keeps the\ndefault zero retries and the \"no busy error\" assertions are unchanged.\n\nRefs #66\n\nCo-authored-by: Claude Opus 4.8 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-07-22T07:03:03+08:00",
          "tree_id": "0a93dc059445670e3d4b795a4ebed5dbb276e211",
          "url": "https://github.com/henry40408/lur/commit/7779a9a65620d1d49925db9933babca6e6ba3b99"
        },
        "date": 1784675074029,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 201004,
            "range": "± 7366",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3952,
            "range": "± 146",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 373877,
            "range": "± 8564",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "fdf8a016ad8ba1d9444d1103c3945e4c42bd3661",
          "message": "chore(deps): bump the cargo group with 5 updates (#76)\n\nBumps the cargo group with 5 updates:\n\n| Package | From | To |\n| --- | --- | --- |\n| [clap](https://github.com/clap-rs/clap) | `4.6.1` | `4.6.2` |\n| [futures-util](https://github.com/rust-lang/futures-rs) | `0.3.32` | `0.3.33` |\n| [http-body-util](https://github.com/hyperium/http-body) | `0.1.3` | `0.1.4` |\n| [tokio](https://github.com/tokio-rs/tokio) | `1.52.3` | `1.53.0` |\n| [toml](https://github.com/toml-rs/toml) | `1.1.2+spec-1.1.0` | `1.1.3+spec-1.1.0` |\n\n\nUpdates `clap` from 4.6.1 to 4.6.2\n- [Release notes](https://github.com/clap-rs/clap/releases)\n- [Changelog](https://github.com/clap-rs/clap/blob/master/CHANGELOG.md)\n- [Commits](https://github.com/clap-rs/clap/compare/clap_complete-v4.6.1...clap_complete-v4.6.2)\n\nUpdates `futures-util` from 0.3.32 to 0.3.33\n- [Release notes](https://github.com/rust-lang/futures-rs/releases)\n- [Changelog](https://github.com/rust-lang/futures-rs/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/rust-lang/futures-rs/compare/0.3.32...0.3.33)\n\nUpdates `http-body-util` from 0.1.3 to 0.1.4\n- [Release notes](https://github.com/hyperium/http-body/releases)\n- [Commits](https://github.com/hyperium/http-body/compare/http-body-util-v0.1.3...http-body-util-v0.1.4)\n\nUpdates `tokio` from 1.52.3 to 1.53.0\n- [Release notes](https://github.com/tokio-rs/tokio/releases)\n- [Commits](https://github.com/tokio-rs/tokio/compare/tokio-1.52.3...tokio-1.53.0)\n\nUpdates `toml` from 1.1.2+spec-1.1.0 to 1.1.3+spec-1.1.0\n- [Commits](https://github.com/toml-rs/toml/compare/toml-v1.1.2...toml-v1.1.3)\n\n---\nupdated-dependencies:\n- dependency-name: clap\n  dependency-version: 4.6.2\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n- dependency-name: futures-util\n  dependency-version: 0.3.33\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n- dependency-name: http-body-util\n  dependency-version: 0.1.4\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n- dependency-name: tokio\n  dependency-version: 1.53.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: cargo\n- dependency-name: toml\n  dependency-version: 1.1.3+spec-1.1.0\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-07-26T09:55:11+08:00",
          "tree_id": "0537d0597339a15a3e5237554c8d39bb1a4b1a73",
          "url": "https://github.com/henry40408/lur/commit/fdf8a016ad8ba1d9444d1103c3945e4c42bd3661"
        },
        "date": 1785031074057,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 302398,
            "range": "± 2742",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5546,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 209016,
            "range": "± 5874",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4be2bb8267a32963ffe8fa353f81cd17ed0400fb",
          "message": "fix: voice Postgres 40001 by SQLSTATE and force the SSI conflict test (#77)\n\nThe Postgres backend never inspected SQLSTATE, so a serialization failure\nreached Lua as the driver's own prose behind a context prefix:\n\n    lur.db.tx: commit: error returned from database: could not serialize\n    access due to read/write dependencies among transactions\n\nThat prose is localized by the server's `lc_messages`; the SQLSTATE is not.\nA caller wanting to retry therefore had to match localized English text,\nwhich the Phase-2 design had claimed was already a lur-voiced error.\n\nAdd `is_serialization_failure` / `map_pg_error` (modeled on `is_busy` in\nstorage/sqlite.rs) and apply them at the seven sites that can surface a\n40001: `db.tx` exec/query/commit and `kv.update` read/write/commit. A 40001\nnow gets a stable, locale-independent tail that is byte-identical at every\nsite; every other error keeps its previous text. No retry is added — the\nPostgres transactional APIs stay strictly fallible, and `retry_busy` stays\nSQLite-only. The four `BEGIN` sites are untouched, as a BEGIN cannot raise\n40001.\n\nWith a stable message to assert against, close backlog item 2b: the only\nconflict test was probabilistic, proving no-fatal-under-stress and data\nintegrity but never that a conflict actually fired. The new test forces a\nclassic write skew and rendezvouses both transactions on a `lur.state`\nbarrier between their SELECT and UPDATE, so SSI must abort one side.\n`lur.state` is process-local, synchronous, and outside the SERIALIZABLE\nread/write set, so it cannot pollute conflict detection; a deadline guard\nmakes a broken barrier fail rather than hang CI. The existing probabilistic\ntest is kept — the two are complementary. A negative test pins that a\nnon-40001 error is not voiced as a serialization failure.\n\nMeasured while validating: the abort site splits roughly 50/50 between\nCOMMIT and the in-transaction UPDATE (13/12 over 25 rounds), so asserting\nonly the commit path would flake about half the time, and the docs' \"usually\nat COMMIT\" was overstating it. Both docs are corrected.\n\nCo-authored-by: Claude Opus 5 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-07-26T10:36:04+08:00",
          "tree_id": "222f60b3fd51d3c0dc01a8a716e928185cb7aaf4",
          "url": "https://github.com/henry40408/lur/commit/4be2bb8267a32963ffe8fa353f81cd17ed0400fb"
        },
        "date": 1785033443561,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 207871,
            "range": "± 1679",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4136,
            "range": "± 33",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 162452,
            "range": "± 2591",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f53051b922ebbb5f356320783bb7c9f9236035c1",
          "message": "chore(deps): bump the actions group with 2 updates (#75)\n\nBumps the actions group with 2 updates: [actions/checkout](https://github.com/actions/checkout) and [taiki-e/install-action](https://github.com/taiki-e/install-action).\n\n\nUpdates `actions/checkout` from 7.0.0 to 7.0.1\n- [Release notes](https://github.com/actions/checkout/releases)\n- [Changelog](https://github.com/actions/checkout/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/actions/checkout/compare/9c091bb21b7c1c1d1991bb908d89e4e9dddfe3e0...3d3c42e5aac5ba805825da76410c181273ba90b1)\n\nUpdates `taiki-e/install-action` from 2.83.1 to 2.83.4\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/2ca9b94c269419b7b0c711c09d0b21c4e1d51145...07b4745e0c39a41822af610387492e3e53aa222b)\n\n---\nupdated-dependencies:\n- dependency-name: actions/checkout\n  dependency-version: 7.0.1\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: actions\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.83.4\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: actions\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-07-26T14:53:19+08:00",
          "tree_id": "38b087653b540c3eb1921806ee98b9d5e8f83b56",
          "url": "https://github.com/henry40408/lur/commit/f53051b922ebbb5f356320783bb7c9f9236035c1"
        },
        "date": 1785048886008,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 305265,
            "range": "± 10129",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5523,
            "range": "± 29",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 209114,
            "range": "± 4379",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f09455769bb332e08fd98cba244427a66b9093f1",
          "message": "chore(deps): add rust-toolchain ecosystem, normalise dependabot config (#78)\n\nrust-toolchain.toml pins the compiler, so nothing moves it by accident —\nwhich also means nothing moves it at all. Dependabot now proposes bumps\non the same weekly schedule and 7-day cooldown as every other ecosystem.\nNo group: there is only ever one entry.\n\nAlso normalises the file to the shape shared across the Rust repos:\ngroups named after their ecosystem, a fixed order, patterns expanded to\nblock form, no comments. Drops open-pull-requests-limit, which never\nbound — every ecosystem groups into a single PR.",
          "timestamp": "2026-07-27T01:36:23+08:00",
          "tree_id": "13f1a9b1f797bb428ca5d4c727ae11a78931996b",
          "url": "https://github.com/henry40408/lur/commit/f09455769bb332e08fd98cba244427a66b9093f1"
        },
        "date": 1785087467047,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 271203,
            "range": "± 4139",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5254,
            "range": "± 73",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 208358,
            "range": "± 4239",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "54f6d63602b84484578d0e46da49014dd7686361",
          "message": "ci: one run per ref at a time (#81)\n\nBoth workflows already cancelled superseded runs, but unconditionally. A\n`release: published` build runs on the tag ref, so a re-published release\nwould cancel a build that is publishing one specific version. Superseding\nis right for a branch, where the tag means \"latest\" by definition; it is\nwrong for a release.\n\nThe group key moves from the hand-written `ci-` / `docker-` prefixes to\n`${{ github.workflow }}`, which is already distinct per workflow. Same\ngrouping, one shared block across every repository.\n\nCo-authored-by: Claude Opus 5 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-07-27T02:19:48+08:00",
          "tree_id": "73f6474e392ab2f99c9d4deaa9775109b8364ca1",
          "url": "https://github.com/henry40408/lur/commit/54f6d63602b84484578d0e46da49014dd7686361"
        },
        "date": 1785090204651,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 306543,
            "range": "± 12104",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5571,
            "range": "± 84",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 211766,
            "range": "± 5383",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a8f580c8b58b5b4a2a17456d9e469513135f8e2e",
          "message": "ci: derive the rolling tag from the default branch (#82)\n\nThe rolling tag was the literal `main`. Every sibling project now spells\nthe same concept as `type=raw,value=<name>,enable={{is_default_branch}}`,\nwith the value slot holding `{{branch}}` where the tag follows the branch\nand a literal `nightly` where it does not. This repository already had the\nright directive shape; only the value was hard-coded.\n\nNo behaviour change today: `{{branch}}` on the default branch is `main`.\nIt stops being hard-coded, so renaming the default branch renames the\nrolling tag with it rather than silently publishing a stale `:main`.\n\n`enable={{is_default_branch}}` is unchanged, which matters here because\nthis workflow also has `workflow_dispatch`: dispatching from a feature\nbranch still publishes nothing, as before. Spelling the rule as\n`type=ref,event=branch` instead -- the other obvious way to make the tag\nfollow the branch -- would have started publishing `:that-branch` images.\n\nCo-authored-by: Claude Opus 5 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-07-27T03:02:29+08:00",
          "tree_id": "8e8930c62adf2a1fe7ba2433a85e501e7b4f2b66",
          "url": "https://github.com/henry40408/lur/commit/a8f580c8b58b5b4a2a17456d9e469513135f8e2e"
        },
        "date": 1785092676828,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 209657,
            "range": "± 1734",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4128,
            "range": "± 87",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 164118,
            "range": "± 972",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1295812ecb778ae7d657bb38474c4836da98e658",
          "message": "chore(deps): bump rust-toolchain from 1.96.0 to 1.97.1 (#80)\n\nBumps [rust-toolchain](https://github.com/rust-lang/rust) from 1.96.0 to 1.97.1.\n- [Release notes](https://github.com/rust-lang/rust/releases)\n- [Changelog](https://github.com/rust-lang/rust/blob/main/RELEASES.md)\n- [Commits](https://github.com/rust-lang/rust/compare/1.96.0...1.97.1)\n\n---\nupdated-dependencies:\n- dependency-name: rust-toolchain\n  dependency-version: 1.97.1\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-07-28T01:02:24+08:00",
          "tree_id": "180f408e4237cda148bd176f6606701a87fffef2",
          "url": "https://github.com/henry40408/lur/commit/1295812ecb778ae7d657bb38474c4836da98e658"
        },
        "date": 1785172012846,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 279373,
            "range": "± 2856",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5337,
            "range": "± 76",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 209430,
            "range": "± 4130",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "78ad395ae71755e40a50cf6163552ffa1c069d68",
          "message": "chore: make rust-toolchain.toml the single source of the Rust version (#83)\n\nThe Rust version was declared in three places that drifted apart: the\nDockerfile base image tag, the dtolnay/rust-toolchain action pin in CI, and\nrust-toolchain.toml. The base image sat at `rust:1-bookworm` while the pin\nhad moved on, so every container build downloaded a second toolchain, and\nthe CI action installed a third that rustup then overrode.\n\nDrop the version from the base image and remove the CI action entirely.\nGitHub runners ship rustup, so the first cargo invocation materialises\nexactly what rust-toolchain.toml asks for — including the components, which\nthe removed `with:` blocks duplicated. cargo-llvm-cov installs\nllvm-tools-preview on its own; comics has run coverage that way for a while.\n\nThe toolchain install gets its own Docker layer keyed on rust-toolchain.toml\nso editing source no longer re-downloads the compiler.\n\nCo-authored-by: Claude Opus 5 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-08-01T15:14:36+08:00",
          "tree_id": "8ad05698a2e226142c9881c2c6a18fa5ac716b04",
          "url": "https://github.com/henry40408/lur/commit/78ad395ae71755e40a50cf6163552ffa1c069d68"
        },
        "date": 1785568715891,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 309147,
            "range": "± 2362",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5674,
            "range": "± 25",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 208461,
            "range": "± 1839",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "14b65af011c8d5bd9718cac47390fbbaebd60df4",
          "message": "chore(deps): bump the cargo group with 5 updates (#85)\n\nBumps the cargo group with 5 updates:\n\n| Package | From | To |\n| --- | --- | --- |\n| [base64](https://github.com/marshallpierce/rust-base64) | `0.22.1` | `0.23.0` |\n| [clap](https://github.com/clap-rs/clap) | `4.6.2` | `4.6.4` |\n| [hyper](https://github.com/hyperium/hyper) | `1.10.1` | `1.11.0` |\n| [serde_json](https://github.com/serde-rs/json) | `1.0.150` | `1.0.151` |\n| [tokio](https://github.com/tokio-rs/tokio) | `1.53.0` | `1.53.1` |\n\n\nUpdates `base64` from 0.22.1 to 0.23.0\n- [Changelog](https://github.com/marshallpierce/rust-base64/blob/master/RELEASE-NOTES.md)\n- [Commits](https://github.com/marshallpierce/rust-base64/compare/v0.22.1...v0.23.0)\n\nUpdates `clap` from 4.6.2 to 4.6.4\n- [Release notes](https://github.com/clap-rs/clap/releases)\n- [Changelog](https://github.com/clap-rs/clap/blob/master/CHANGELOG.md)\n- [Commits](https://github.com/clap-rs/clap/compare/clap_complete-v4.6.2...clap_complete-v4.6.4)\n\nUpdates `hyper` from 1.10.1 to 1.11.0\n- [Release notes](https://github.com/hyperium/hyper/releases)\n- [Changelog](https://github.com/hyperium/hyper/blob/master/CHANGELOG.md)\n- [Commits](https://github.com/hyperium/hyper/compare/v1.10.1...v1.11.0)\n\nUpdates `serde_json` from 1.0.150 to 1.0.151\n- [Release notes](https://github.com/serde-rs/json/releases)\n- [Commits](https://github.com/serde-rs/json/compare/v1.0.150...v1.0.151)\n\nUpdates `tokio` from 1.53.0 to 1.53.1\n- [Release notes](https://github.com/tokio-rs/tokio/releases)\n- [Commits](https://github.com/tokio-rs/tokio/compare/tokio-1.53.0...tokio-1.53.1)\n\n---\nupdated-dependencies:\n- dependency-name: base64\n  dependency-version: 0.23.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: cargo\n- dependency-name: clap\n  dependency-version: 4.6.4\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n- dependency-name: hyper\n  dependency-version: 1.11.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: cargo\n- dependency-name: serde_json\n  dependency-version: 1.0.151\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n- dependency-name: tokio\n  dependency-version: 1.53.1\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-08-02T03:55:57+08:00",
          "tree_id": "056c5b413549dc48c744483b663473c62ed2ed00",
          "url": "https://github.com/henry40408/lur/commit/14b65af011c8d5bd9718cac47390fbbaebd60df4"
        },
        "date": 1785614271165,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 304611,
            "range": "± 3905",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5560,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 207558,
            "range": "± 5842",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "02609efdc0f8efabae953a7cd4dd81f176a3e180",
          "message": "fix(db): retry busy errors when opening the SQLite pool (#86)\n\nopen_pool was the only write path in the SQLite backend not wrapped in\nretry_busy. Establishing the first connection can need an exclusive lock\n(the WAL-mode switch, and re-creating the -wal/-shm sidecars removed when\nthe previous last connection closed), and the lur_kv DDL needs the write\nlock whenever the table is genuinely absent.\n\nSince busy_timeout is deliberately low (200 ms) on the premise that\napp-level retry-with-jitter absorbs contention, leaving open unretried\nmade it the one place lock contention still surfaced as \"database is\nlocked\" — which is what intermittently failed the concurrent-writer\ntests in CI, and what a second process opening the same database under\nload would hit.\n\nWrap both the connect and the DDL in the existing retry_busy helper. The\nnew unit test holds the write lock for longer than a single busy_timeout\non a database whose lur_kv is still absent, so it fails deterministically\nwithout the fix (code 5, \"database is locked\") and passes with it.\n\nCo-authored-by: Claude Opus 5 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-08-02T04:32:34+08:00",
          "tree_id": "e640f49ca5eadcedd28f7dd479b2f9bb3daee54d",
          "url": "https://github.com/henry40408/lur/commit/02609efdc0f8efabae953a7cd4dd81f176a3e180"
        },
        "date": 1785616435442,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 275234,
            "range": "± 10265",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5375,
            "range": "± 204",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 210881,
            "range": "± 5637",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "cd064ed65b839866aa864032441433f28dbd9b93",
          "message": "chore(deps): bump the github-actions group across 1 directory with 2 updates (#84)\n\nBumps the github-actions group with 2 updates in the / directory: [taiki-e/install-action](https://github.com/taiki-e/install-action) and [docker/login-action](https://github.com/docker/login-action).\n\n\nUpdates `taiki-e/install-action` from 2.83.4 to 2.85.1\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/07b4745e0c39a41822af610387492e3e53aa222b...3d7d7cd5ac7f994c1892ae0c06165095b9139094)\n\nUpdates `docker/login-action` from 4.4.0 to 4.5.1\n- [Release notes](https://github.com/docker/login-action/releases)\n- [Commits](https://github.com/docker/login-action/compare/af1e73f918a031802d376d3c8bbc3fe56130a9b0...abd2ef45e78c5afb21d64d4ca52ee8550d9572c7)\n\n---\nupdated-dependencies:\n- dependency-name: docker/login-action\n  dependency-version: 4.5.1\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: github-actions\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.85.1\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: github-actions\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-08-02T04:39:19+08:00",
          "tree_id": "df60cebc7b4b441b1d7085f019510518fbfadedd",
          "url": "https://github.com/henry40408/lur/commit/cd064ed65b839866aa864032441433f28dbd9b93"
        },
        "date": 1785616835629,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 209627,
            "range": "± 3446",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4067,
            "range": "± 41",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 382820,
            "range": "± 2689",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "98ccaf2b40671f020c368087b5f443610d1c9191",
          "message": "chore(deps): bump the github-actions group with 2 updates (#88)\n\nBumps the github-actions group with 2 updates: [taiki-e/install-action](https://github.com/taiki-e/install-action) and [docker/login-action](https://github.com/docker/login-action).\n\n\nUpdates `taiki-e/install-action` from 2.85.1 to 2.85.6\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/3d7d7cd5ac7f994c1892ae0c06165095b9139094...1beb33eee6d086258184383af9a538940be190ed)\n\nUpdates `docker/login-action` from 4.5.1 to 4.6.0\n- [Release notes](https://github.com/docker/login-action/releases)\n- [Commits](https://github.com/docker/login-action/compare/abd2ef45e78c5afb21d64d4ca52ee8550d9572c7...dbcb813823bdd20940b903addbd779551569679f)\n\n---\nupdated-dependencies:\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.85.6\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: github-actions\n- dependency-name: docker/login-action\n  dependency-version: 4.6.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: github-actions\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-08-13T12:48:12+08:00",
          "tree_id": "f8fe4bda1a54c9eeefc16749b4fb7ee141ba9bab",
          "url": "https://github.com/henry40408/lur/commit/98ccaf2b40671f020c368087b5f443610d1c9191"
        },
        "date": 1786596659583,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 175326,
            "range": "± 14474",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3214,
            "range": "± 126",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 299927,
            "range": "± 6168",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a30859c8ef088cc1977eaa23257bb6527728b3a2",
          "message": "chore(deps): bump the github-actions group with 2 updates (#90)\n\nBumps the github-actions group with 2 updates: [Swatinem/rust-cache](https://github.com/swatinem/rust-cache) and [taiki-e/install-action](https://github.com/taiki-e/install-action).\n\n\nUpdates `Swatinem/rust-cache` from 2.9.1 to 2.9.2\n- [Release notes](https://github.com/swatinem/rust-cache/releases)\n- [Changelog](https://github.com/Swatinem/rust-cache/blob/master/CHANGELOG.md)\n- [Commits](https://github.com/swatinem/rust-cache/compare/c19371144df3bb44fab255c43d04cbc2ab54d1c4...6323deb102c322ba6fcbdcafc7e3dddab59af2b6)\n\nUpdates `taiki-e/install-action` from 2.85.6 to 2.85.10\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/1beb33eee6d086258184383af9a538940be190ed...6c6fd71fe4fb72c3697d269963d0e15df8adedad)\n\n---\nupdated-dependencies:\n- dependency-name: Swatinem/rust-cache\n  dependency-version: 2.9.2\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: github-actions\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.85.10\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: github-actions\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-08-16T20:47:39+08:00",
          "tree_id": "ba2183fad7fb17909bf0714a05601150e63281ef",
          "url": "https://github.com/henry40408/lur/commit/a30859c8ef088cc1977eaa23257bb6527728b3a2"
        },
        "date": 1786884649737,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 213137,
            "range": "± 2326",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4226,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 161410,
            "range": "± 2659",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0c365b735c9e9e933e6008d5bc3e363127c180e6",
          "message": "ci(perf): drop restored Criterion state before benching (#92)\n\nThe perf job fails on every run that gets a rust-cache hit. rust-cache\nprunes target/ but leaves target/criterion/<bench>/ standing without its\nbase/sample.json, so Criterion fails loading that baseline and splices\n\n  Criterion.rs ERROR: error: Failed to access file \".../base/sample.json\"\n\ninto the middle of the \"test <name> ... bench: <n> ns/iter\" line that\n--output-format bencher is supposed to emit. The tool:cargo parser then\nfinds nothing it recognises and github-action-benchmark fails the job with\n\"No benchmark result was found in output.txt\". It is a parse failure rather\nthan a regression alert, so fail-on-alert: false does not cover it, and the\nbenchmarks themselves ran fine.\n\nConfirmed by the cache state rather than inferred: main at a30859c logged\n\"No cache found.\" and passed; #91 and main at 98ddf1f both logged a full\ncache hit and failed identically. The first run to populate the\nv0-rust-perf-* key was main's 12:47 run today, which is why this surfaced\nnow and why it affects every PR and every main push from here on.\n\nRemoving the directory restores exactly the state of the run that passed.\nNothing is lost: the moving baseline this job reports against lives in\ngh-pages under dev/bench (data.js, entries[\"lur criterion\"]), never in\ntarget/criterion — Criterion's own baseline comparison is unused here,\nsince bencher output carries only the measurement.\n\nCo-authored-by: Claude Opus 5 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-08-16T22:03:38+08:00",
          "tree_id": "71e9484f48f4f4e8ebd6591210c17e58042cfc92",
          "url": "https://github.com/henry40408/lur/commit/0c365b735c9e9e933e6008d5bc3e363127c180e6"
        },
        "date": 1786889099987,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 303962,
            "range": "± 8168",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5742,
            "range": "± 109",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 208024,
            "range": "± 1436",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b2fb99373c8befb42f8292ada9166cd5a4c46920",
          "message": "chore(deps): bump the cargo group across 1 directory with 3 updates (#89)\n\nBumps the cargo group with 3 updates in the / directory: [base64](https://github.com/marshallpierce/rust-base64), [clap](https://github.com/clap-rs/clap) and [thiserror](https://github.com/dtolnay/thiserror).\n\n\nUpdates `base64` from 0.23.0 to 0.23.1\n- [Changelog](https://github.com/marshallpierce/rust-base64/blob/master/RELEASE-NOTES.md)\n- [Commits](https://github.com/marshallpierce/rust-base64/compare/v0.23.0...v0.23.1)\n\nUpdates `clap` from 4.6.5 to 4.6.6\n- [Release notes](https://github.com/clap-rs/clap/releases)\n- [Changelog](https://github.com/clap-rs/clap/blob/master/CHANGELOG.md)\n- [Commits](https://github.com/clap-rs/clap/compare/clap_complete-v4.6.5...clap_complete-v4.6.6)\n\nUpdates `thiserror` from 2.0.19 to 2.0.20\n- [Release notes](https://github.com/dtolnay/thiserror/releases)\n- [Commits](https://github.com/dtolnay/thiserror/compare/2.0.19...2.0.20)\n\n---\nupdated-dependencies:\n- dependency-name: base64\n  dependency-version: 0.23.1\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n- dependency-name: clap\n  dependency-version: 4.6.6\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n- dependency-name: thiserror\n  dependency-version: 2.0.20\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-08-16T22:11:08+08:00",
          "tree_id": "efd82ee4e543dfe353d556a7e1d3b7a4915703d0",
          "url": "https://github.com/henry40408/lur/commit/b2fb99373c8befb42f8292ada9166cd5a4c46920"
        },
        "date": 1786889561805,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 175130,
            "range": "± 10455",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3262,
            "range": "± 251",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 300267,
            "range": "± 15471",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9c29cfbeac2f149906a7447363e3c3f26713995c",
          "message": "refactor: filter logs with Targets instead of EnvFilter (#93)\n\n* refactor: filter logs with Targets instead of EnvFilter\n\n`env-filter` is the only thing in this tree that pulls in a regex engine —\nthe feature gates both `matchers` and `regex-automata`, and nothing else\nhere needs either. `Targets` reads the same `lur=debug` out of the same\n`RUST_LOG`; what it gives up is filtering on spans and fields, and nothing\nhere writes either.\n\nMeasured on this machine (default release profile — this crate sets no\n`[profile.release]`, so no LTO and no strip): 16,632,176 -> 15,943,200\nbytes, 688,976 saved (-4.1%); __TEXT 12,304,384 -> 11,796,480 (-4.1%).\n`regex-automata` is gone from the runtime dependency tree entirely, and\nCargo.lock loses `matchers` with no version drift elsewhere.\n\nTwo behaviours are corrected while the function was being rewritten:\n\n- `log_internal_errors(true)`. `fmt::layer()` defaults this off where the\n  `fmt()` builder defaults it on; without it a subscriber that fails to\n  write fails silently.\n- `NO_COLOR` now follows no-color.org, under which a set-but-empty value is\n  not a setting. The previous `var_os(..).is_none()` disabled colour on a\n  bare `NO_COLOR=`.\n\nOne limitation is worth recording, because it is easy to assume the\nfallback covers it: a mistyped *target* (`RUST_LOG=lru=debug`) parses\ncleanly into a filter that matches nothing, so the log goes silent rather\nthan falling back. That is not new — `EnvFilter` was measured on the same\ninputs and behaves identically, reading a bare word as a target at TRACE.\nThe fallback still catches a mistyped *level* (`lur=nonsense`), which is\nthe case that actually errors.\n\nCo-Authored-By: Claude Opus 5 (1M context) <noreply@anthropic.com>\n\n* chore(deps): ignore RUSTSEC-2026-0258 until h2 0.4.16 is eligible\n\nh2 accepts and queues empty DATA frames without limit, which can grow\nmemory unboundedly or panic if the length overflows. Low severity, and h2\nis not a direct dependency here — it arrives transitively through hyper.\n\nThe real fix is h2 0.4.16, but it was published 2026-08-17 and new releases\nare held for 7 days before being adopted, so it becomes eligible on\n2026-08-24. Ignoring the advisory until then keeps `cargo deny` meaningful\nabout everything else, rather than leaving one permanently red check that\ntrains everyone to skip past it.\n\nTracked in #94, which carries the steps to take the upgrade and delete\nthis entry.\n\nCo-Authored-By: Claude Opus 5 (1M context) <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 5 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-08-19T21:48:04+08:00",
          "tree_id": "2fd1546c2371c10af2f8871b4ec878c7768422e1",
          "url": "https://github.com/henry40408/lur/commit/9c29cfbeac2f149906a7447363e3c3f26713995c"
        },
        "date": 1787147378210,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 280208,
            "range": "± 5725",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5445,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 208634,
            "range": "± 4101",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9feb9d0c1f772fd68286b4e44450f37c391d52fa",
          "message": "chore(deps): bump taiki-e/install-action in the github-actions group (#97)\n\nBumps the github-actions group with 1 update: [taiki-e/install-action](https://github.com/taiki-e/install-action).\n\n\nUpdates `taiki-e/install-action` from 2.85.10 to 2.86.1\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/6c6fd71fe4fb72c3697d269963d0e15df8adedad...288e746965032cfcc232e09af2daf5f23c14d780)\n\n---\nupdated-dependencies:\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.86.1\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: github-actions\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-08-23T18:45:41+08:00",
          "tree_id": "2498ef5414671baa0f989837ae7dcd02e68e0a78",
          "url": "https://github.com/henry40408/lur/commit/9feb9d0c1f772fd68286b4e44450f37c391d52fa"
        },
        "date": 1787482070884,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 304729,
            "range": "± 2309",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5481,
            "range": "± 51",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 207771,
            "range": "± 10395",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f6849e6f312426033f5fbaf5f6f8250c6b20a43b",
          "message": "fix: update h2 to 0.4.16 (#98)",
          "timestamp": "2026-08-26T22:15:26+08:00",
          "tree_id": "6011a3b158c1b06c7c2aa442b7528acde6e92daa",
          "url": "https://github.com/henry40408/lur/commit/f6849e6f312426033f5fbaf5f6f8250c6b20a43b"
        },
        "date": 1787753929796,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 177043,
            "range": "± 6807",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3333,
            "range": "± 41",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 311830,
            "range": "± 5820",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8c2d77a74788b638d7a534f880ae57df56c0c622",
          "message": "refactor: trim comments that restate the code (#99)\n\nDelete comments whose adjacent code already says the same thing (match-arm\nlabels over `match (expected, new)`, tokenizer branch labels in docs.rs,\nassert restatements in tests, a decorative separator) and tighten the\nremaining ones to the part that is genuinely non-obvious.\n\nAlso drop narration that only made sense while the change was being made:\n\"before the Weak-ref fix\", \"matches pre-seam guard timing\", \"backlog item 0\",\n\"a later task reuses this helper\".\n\nComments only — the diff contains no code lines. `//` comment lines drop\nfrom 367 to 310 across src/ and tests/.\n\nCo-authored-by: Claude Opus 5 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-08-27T08:17:26+08:00",
          "tree_id": "3f32be62d0a7e1708b9ffd03d4799f3909e7d6ab",
          "url": "https://github.com/henry40408/lur/commit/8c2d77a74788b638d7a534f880ae57df56c0c622"
        },
        "date": 1787789974626,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 304974,
            "range": "± 6542",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5532,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 207375,
            "range": "± 1574",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "56750a34a7f6cb9542c66bcf2ec193d98a521032",
          "message": "chore(deps): bump rust-toolchain from 1.97.1 to 1.98.0 (#95)\n\nBumps [rust-toolchain](https://github.com/rust-lang/rust) from 1.97.1 to 1.98.0.\n- [Release notes](https://github.com/rust-lang/rust/releases)\n- [Changelog](https://github.com/rust-lang/rust/blob/main/RELEASES.md)\n- [Commits](https://github.com/rust-lang/rust/compare/1.97.1...1.98.0)\n\n---\nupdated-dependencies:\n- dependency-name: rust-toolchain\n  dependency-version: 1.98.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-08-28T23:50:03+08:00",
          "tree_id": "7ab55032ac07651630202539f7ce73e48f035c7c",
          "url": "https://github.com/henry40408/lur/commit/56750a34a7f6cb9542c66bcf2ec193d98a521032"
        },
        "date": 1787932441753,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 307711,
            "range": "± 2257",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5786,
            "range": "± 49",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 208059,
            "range": "± 2235",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "83f90ed097b72429fcdbcb647d723926ae35e544",
          "message": "fix: unbreak main CI after the rust 1.98 toolchain bump (#100)\n\n* fix(docker): bump cargo-zigbuild to 0.23.0 for the rustc 1.98 linker arg\n\nrustc 1.98 emits -Wl,--fix-cortex-a53-843419 for aarch64 targets\n(rust-lang/rust#155453). zig's linker rejects the flag, so every arm64\nimage build has failed since the toolchain bump in #95. cargo-zigbuild\n0.23.0 filters the argument out before invoking zig.\n\n0.23.0 keeps the version-branching support for zig 0.14, so ZIG_VERSION\nstays pinned where it is.\n\n* chore(deny): temporarily accept yanked chacha20 0.10.0\n\nchacha20 0.10.0 and 0.10.1 were yanked upstream after #95 was checked,\nturning the deny job red on main. The unyanked 0.10.2 was published\n2026-08-27 and is still inside the 7-day publish cooldown, so pull it in\nfrom 2026-09-03 and drop this exception then.",
          "timestamp": "2026-08-29T00:08:05+08:00",
          "tree_id": "a6b3306e1117b0be640409bcb13807d4428eaf03",
          "url": "https://github.com/henry40408/lur/commit/83f90ed097b72429fcdbcb647d723926ae35e544"
        },
        "date": 1787933361867,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 274375,
            "range": "± 5304",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5493,
            "range": "± 87",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 207948,
            "range": "± 2819",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "885954451be164a358719ca5ea843ddf072da265",
          "message": "chore(deps): bump the github-actions group with 2 updates (#102)\n\nBumps the github-actions group with 2 updates: [taiki-e/install-action](https://github.com/taiki-e/install-action) and [docker/setup-buildx-action](https://github.com/docker/setup-buildx-action).\n\n\nUpdates `taiki-e/install-action` from 2.86.1 to 2.86.5\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/288e746965032cfcc232e09af2daf5f23c14d780...ba47c86ac325773530516bb756137ac718732518)\n\nUpdates `docker/setup-buildx-action` from 4.2.0 to 4.3.0\n- [Release notes](https://github.com/docker/setup-buildx-action/releases)\n- [Commits](https://github.com/docker/setup-buildx-action/compare/bb05f3f5519dd87d3ba754cc423b652a5edd6d2c...37fe631027851001ddb9b187196cc803df7f5f0e)\n\n---\nupdated-dependencies:\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.86.5\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: github-actions\n- dependency-name: docker/setup-buildx-action\n  dependency-version: 4.3.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: github-actions\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-09-03T22:17:30+08:00",
          "tree_id": "7a7e19b4f87b092efc9101e08d83039e2ca4ae6e",
          "url": "https://github.com/henry40408/lur/commit/885954451be164a358719ca5ea843ddf072da265"
        },
        "date": 1788445132556,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 272391,
            "range": "± 6602",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5459,
            "range": "± 148",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 212684,
            "range": "± 3591",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b6f4a1e95ed4ed12fe759711b1a164877d09ac96",
          "message": "chore(deps): pull in chacha20 0.10.2 and unbreak the deny job (#103)\n\n* chore(deps): pull in chacha20 0.10.2 and drop the deny.toml exception\n\nchacha20 0.10.0 and 0.10.1 were yanked upstream; #100 parked a temporary\n`[advisories] ignore` entry because the unyanked 0.10.2 (published\n2026-08-27) was still inside the 7-day publish cooldown. That cooldown has\ncleared, so take the real fix and remove the exception.\n\n- `cargo update -p chacha20` (0.10.0 -> 0.10.2)\n- Drop the `chacha20@0.10.0` ignore entry and revert the `ignore` doc\n  comment now that the list is empty again\n\nCloses #101\n\nCo-Authored-By: Claude Opus 5 (1M context) <noreply@anthropic.com>\n\n* fix(deps): update event-listener to 5.4.2 for RUSTSEC-2026-0221\n\nRUSTSEC-2026-0221 landed after #101 was filed and turns the deny job red\nindependently of the chacha20 yank: event-listener <=5.4.1 unconditionally\nimplements `Send`/`Sync` for `StackSlot<'_, T>`, letting a `!Send` tag set\nvia `Event::with_tag` cross a thread boundary. We reach it only\ntransitively through sqlx-core and never call `Event::with_tag`, but the\nadvisory is a hard `cargo deny` failure either way.\n\n5.4.2 was published 2026-07-27, well clear of the 7-day cooldown. It also\ndrops the concurrent-queue dependency.\n\nCo-Authored-By: Claude Opus 5 (1M context) <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 5 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-09-04T00:32:14+08:00",
          "tree_id": "7599fe394739094c6d3d0e325e194b46c20a012a",
          "url": "https://github.com/henry40408/lur/commit/b6f4a1e95ed4ed12fe759711b1a164877d09ac96"
        },
        "date": 1788453236567,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 311780,
            "range": "± 3512",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5667,
            "range": "± 52",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 207026,
            "range": "± 4665",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8341f9a065a361eccdc362b0684c9cb50bfcf74e",
          "message": "chore(deps): bump taiki-e/install-action in the github-actions group (#106)\n\nBumps the github-actions group with 1 update: [taiki-e/install-action](https://github.com/taiki-e/install-action).\n\n\nUpdates `taiki-e/install-action` from 2.86.5 to 2.87.1\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/ba47c86ac325773530516bb756137ac718732518...742a3317eac7bd62f91cd888b4eead5e784ba833)\n\n---\nupdated-dependencies:\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.87.1\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: github-actions\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-09-06T11:29:27+08:00",
          "tree_id": "05b0ca5cb0b76318c61f78c3ce6d4f89215faedb",
          "url": "https://github.com/henry40408/lur/commit/8341f9a065a361eccdc362b0684c9cb50bfcf74e"
        },
        "date": 1788665769698,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 274121,
            "range": "± 5506",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5385,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 211914,
            "range": "± 5756",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "39c82bd6cf607bf4a87ef070a6909c283e168f91",
          "message": "chore(deps): bump taiki-e/install-action in the github-actions group (#108)\n\nBumps the github-actions group with 1 update: [taiki-e/install-action](https://github.com/taiki-e/install-action).\n\n\nUpdates `taiki-e/install-action` from 2.87.1 to 2.87.6\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/742a3317eac7bd62f91cd888b4eead5e784ba833...7b8d4719ee4aaa279bdf55df38dacb9ebfe12a6c)\n\n---\nupdated-dependencies:\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.87.6\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: github-actions\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-09-13T17:41:13+08:00",
          "tree_id": "de3710a99782f3ad6e66f1323d2568ee85fda888",
          "url": "https://github.com/henry40408/lur/commit/39c82bd6cf607bf4a87ef070a6909c283e168f91"
        },
        "date": 1789292746233,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 313160,
            "range": "± 2811",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5748,
            "range": "± 53",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 216319,
            "range": "± 6514",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8a120ea3d05bee105258d80e2d91fddf92101477",
          "message": "chore: temporarily ignore RUSTSEC-2026-0285 in cargo-deny (#112)\n\nrustls 0.23.41 is reachable transitively through hyper-rustls and\ntokio-rustls (reqwest, sqlx) and is affected by RUSTSEC-2026-0285, where\nTLS 1.3 handshake messages are accepted across encryption level\nboundaries. The fix landed in rustls 0.23.45, published 2026-09-14, which\nis still inside our 168-hour supply-chain cooldown until 2026-09-21.\n\nIgnore the advisory until then so CI is unblocked; the handshake\ntranscript remains authenticated, so the advisory does not allow a\nnetwork-position attacker to alter or complete a handshake.\n\nRemoval is tracked in #111.\n\nCo-authored-by: Claude Opus 5 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-09-20T17:14:33+08:00",
          "tree_id": "88c9af09229711ea0d98825e8921df2501591b87",
          "url": "https://github.com/henry40408/lur/commit/8a120ea3d05bee105258d80e2d91fddf92101477"
        },
        "date": 1789895744373,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 175450,
            "range": "± 8379",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3516,
            "range": "± 221",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 302893,
            "range": "± 18051",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f3c91071f5b943ea4f38239414c7e460ddaa7829",
          "message": "chore(deps): bump the cargo group across 1 directory with 2 updates (#110)\n\nBumps the cargo group with 2 updates in the / directory: [reqwest](https://github.com/seanmonstar/reqwest) and [toml](https://github.com/toml-rs/toml).\n\n\nUpdates `reqwest` from 0.13.4 to 0.13.5\n- [Release notes](https://github.com/seanmonstar/reqwest/releases)\n- [Changelog](https://github.com/seanmonstar/reqwest/blob/master/CHANGELOG.md)\n- [Commits](https://github.com/seanmonstar/reqwest/compare/v0.13.4...v0.13.5)\n\nUpdates `toml` from 1.1.5+spec-1.1.0 to 1.1.6+spec-1.1.0\n- [Commits](https://github.com/toml-rs/toml/compare/toml-v1.1.5...toml-v1.1.6)\n\n---\nupdated-dependencies:\n- dependency-name: reqwest\n  dependency-version: 0.13.5\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n- dependency-name: toml\n  dependency-version: 1.1.6+spec-1.1.0\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-09-20T17:28:05+08:00",
          "tree_id": "b5b1a91e9d4dabc087fb15bc325a40c4ed056a0a",
          "url": "https://github.com/henry40408/lur/commit/f3c91071f5b943ea4f38239414c7e460ddaa7829"
        },
        "date": 1789896579155,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 173748,
            "range": "± 5062",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3409,
            "range": "± 150",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 301722,
            "range": "± 11696",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d9f94c0bf67b149e4f16c120e0aa2266337fa081",
          "message": "fix(deps): upgrade rustls to 0.23.45 and drop RUSTSEC-2026-0285 ignore (#113)\n\nThe 168-hour cooldown on rustls 0.23.45 has cleared, so pick up the fix\nfor RUSTSEC-2026-0285 and empty the advisory ignore list in deny.toml.\n\nCloses #111\n\nCo-authored-by: Claude Opus 5 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-09-22T09:55:55+08:00",
          "tree_id": "3f47494ed664dcb79f2bb098c7e748520876b5f1",
          "url": "https://github.com/henry40408/lur/commit/d9f94c0bf67b149e4f16c120e0aa2266337fa081"
        },
        "date": 1790042348240,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 301632,
            "range": "± 5910",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5696,
            "range": "± 108",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 207674,
            "range": "± 4158",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d6c61cccdda5b69c200968dfb948e69d43c4f904",
          "message": "docs: trim verbose docs and comments, fix errors found along the way (#114)\n\nDocs (README, GUIDE, ARCHITECTURE, CLAUDE.md) and code comments are\ncondensed; stale or wrong statements corrected against the source.\n\nBug fixes:\n- policy: reject writes through a dangling symlink, which previously\n  passed the allowlist check and created the target outside the root\n- 2^63 boundary: `i64::MAX as f64` rounds up to 2^63, so integer_arg,\n  state incr, json and storage conversions silently saturated; now\n  rejected or kept as f64\n- kv.update: begin errors were prefixed `lur.db.tx`\n- serve: handler error message no longer mentions unsupported `headers`\n- cli: `--db` help mentions postgres URLs; `--allow-all` / `--no-config`\n  help described them wrongly\n\nCo-authored-by: Claude Opus 5.5 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-09-23T15:12:43+08:00",
          "tree_id": "5cfaf380c432b905eef370a63f8e8cec6664df5b",
          "url": "https://github.com/henry40408/lur/commit/d6c61cccdda5b69c200968dfb948e69d43c4f904"
        },
        "date": 1790147644846,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 312966,
            "range": "± 2562",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5803,
            "range": "± 25",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 211957,
            "range": "± 5419",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "20bd8242b7eae1302a724c72128d2953905d6d4f",
          "message": "fix(kv): scope the update re-entry flag to the VM, not the thread (#115)\n\nThe flag was a thread_local held across the transform's awaits. In\nserve mode VMs share multi-thread tokio workers, so while one request's\ntransform was parked, another VM's lur.kv calls on that worker were\nrejected as re-entry; and if the task resumed on another worker, the\nguard restored that worker's flag, leaving the original one stuck on\nand rejecting every later kv call there.\n\nCo-authored-by: Claude Opus 5.5 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-09-23T15:19:38+08:00",
          "tree_id": "c8abf9ee30ed5ffa6a25ece5d82f36239bdc97da",
          "url": "https://github.com/henry40408/lur/commit/20bd8242b7eae1302a724c72128d2953905d6d4f"
        },
        "date": 1790148057606,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 313528,
            "range": "± 8892",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5832,
            "range": "± 43",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 218567,
            "range": "± 5750",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "011465d0d33de49fc0e79e5b2957ba8bb5cda748",
          "message": "feat(serve): let handlers set response headers (#116)\n\nA handler may return `headers = { [name] = value | { value, ... } }`;\nan array emits the header once per value (e.g. several Set-Cookie).\nNames and values are validated in response_from, so CR/LF injection,\ninvalid names, non-string values, and handler-set Content-Length /\nTransfer-Encoding fail closed as a 500. No Content-Type is inferred.\n\nImplements docs/superpowers/specs/2026-06-28-serve-response-headers-design.md.\n\nCo-authored-by: Claude Opus 5.5 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-09-23T15:26:27+08:00",
          "tree_id": "d40ed5abae442a458a65a79ea12a56da98eb08df",
          "url": "https://github.com/henry40408/lur/commit/011465d0d33de49fc0e79e5b2957ba8bb5cda748"
        },
        "date": 1790148465527,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 241215,
            "range": "± 5859",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4628,
            "range": "± 147",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 421671,
            "range": "± 6410",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a38c32248b6ce288e9bc07474c56ecd1d6330c8c",
          "message": "fix(build): rerun version detection on commits, tags, and in worktrees (#117)\n\nbuild.rs only watched `.git/HEAD`, which holds a symbolic ref, so a new\ncommit on the same branch left `lur --version` stale; in a worktree\n`.git` is a file, so nothing was watched at all. Resolve HEAD, index,\nthe current branch ref, packed-refs and refs/tags via\n`git rev-parse --git-path`, and watch `src` so unstaged edits update\nthe `-dirty` suffix.\n\nCo-authored-by: Claude Opus 5.5 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-09-23T15:30:49+08:00",
          "tree_id": "f66664b61cb1e52b1f99e58e60a79d9f3146fb15",
          "url": "https://github.com/henry40408/lur/commit/a38c32248b6ce288e9bc07474c56ecd1d6330c8c"
        },
        "date": 1790148731028,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 311571,
            "range": "± 6488",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5987,
            "range": "± 567",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 208741,
            "range": "± 3467",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a359b92b285f528e11c7f0d394f6d327a5833389",
          "message": "fix(json): never encode a table with out-of-range keys as an array (#118)\n\ntable_to_json treated a table as an array when every key was numeric and\nthe key count equalled `#t`. A hole plus an out-of-range numeric key\n(0, negative, fractional, or past `#t`) satisfies that, so the extra key\nwas silently dropped: `{'a','b','c','d'}` with `[2]=nil, [-1]='m'`\nencoded as `[\"a\",null,\"c\",\"d\"]`. Require every key to be an integer in\n`1..=#t`; anything else takes the object path, which rejects non-string\nkeys with an error.\n\nCo-authored-by: Claude Opus 5.5 (1M context) <noreply@anthropic.com>",
          "timestamp": "2026-09-23T15:35:56+08:00",
          "tree_id": "1dbfddc52798d31833216c12f78814dc38f71f04",
          "url": "https://github.com/henry40408/lur/commit/a359b92b285f528e11c7f0d394f6d327a5833389"
        },
        "date": 1790149067570,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 313861,
            "range": "± 11012",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5879,
            "range": "± 63",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 208601,
            "range": "± 5671",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0941077fba1bcc1fac5ca27a18b070632e0c8cdf",
          "message": "chore(deps): bump the github-actions group with 5 updates (#120)\n\nBumps the github-actions group with 5 updates:\n\n| Package | From | To |\n| --- | --- | --- |\n| [taiki-e/install-action](https://github.com/taiki-e/install-action) | `2.87.12` | `2.87.16` |\n| [codecov/codecov-action](https://github.com/codecov/codecov-action) | `7.0.0` | `7.1.1` |\n| [benchmark-action/github-action-benchmark](https://github.com/benchmark-action/github-action-benchmark) | `1.22.1` | `1.22.2` |\n| [docker/setup-buildx-action](https://github.com/docker/setup-buildx-action) | `4.3.0` | `4.4.1` |\n| [docker/build-push-action](https://github.com/docker/build-push-action) | `7.3.0` | `7.4.0` |\n\n\nUpdates `taiki-e/install-action` from 2.87.12 to 2.87.16\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/3f74d7c16a4242f1c95561e98edc25d36adb4375...9114bf4d891761788c546334fd37538eae1bf8b3)\n\nUpdates `codecov/codecov-action` from 7.0.0 to 7.1.1\n- [Release notes](https://github.com/codecov/codecov-action/releases)\n- [Changelog](https://github.com/codecov/codecov-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/codecov/codecov-action/compare/fb8b3582c8e4def4969c97caa2f19720cb33a72f...303a32d7a59b442fa8d48b6a1cc6825c09c847a5)\n\nUpdates `benchmark-action/github-action-benchmark` from 1.22.1 to 1.22.2\n- [Release notes](https://github.com/benchmark-action/github-action-benchmark/releases)\n- [Changelog](https://github.com/benchmark-action/github-action-benchmark/blob/master/CHANGELOG.md)\n- [Commits](https://github.com/benchmark-action/github-action-benchmark/compare/52576c92bccf6ac60c8223ec7eb2565637cae9ba...4322e5726e6334590d251fc4f92bec0efafc45dc)\n\nUpdates `docker/setup-buildx-action` from 4.3.0 to 4.4.1\n- [Release notes](https://github.com/docker/setup-buildx-action/releases)\n- [Commits](https://github.com/docker/setup-buildx-action/compare/37fe631027851001ddb9b187196cc803df7f5f0e...f87e5991a6d7451dcb8d9637bfbc97413f497069)\n\nUpdates `docker/build-push-action` from 7.3.0 to 7.4.0\n- [Release notes](https://github.com/docker/build-push-action/releases)\n- [Commits](https://github.com/docker/build-push-action/compare/53b7df96c91f9c12dcc8a07bcb9ccacbed38856a...c3c9e263c25d99ce0380d002d59b67737d91b0dc)\n\n---\nupdated-dependencies:\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.87.16\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: github-actions\n- dependency-name: codecov/codecov-action\n  dependency-version: 7.1.1\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: github-actions\n- dependency-name: benchmark-action/github-action-benchmark\n  dependency-version: 1.22.2\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: github-actions\n- dependency-name: docker/setup-buildx-action\n  dependency-version: 4.4.1\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: github-actions\n- dependency-name: docker/build-push-action\n  dependency-version: 7.4.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: github-actions\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-09-27T11:26:39+08:00",
          "tree_id": "ea892f7852ae5635025c5c2d086faa89abf03a36",
          "url": "https://github.com/henry40408/lur/commit/0941077fba1bcc1fac5ca27a18b070632e0c8cdf"
        },
        "date": 1790479997185,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 318278,
            "range": "± 2575",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5801,
            "range": "± 56",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 208933,
            "range": "± 1223",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7acc24cc78cd8f9144745dec8267bdeffc81855f",
          "message": "fix(http): close SSRF bypasses via IPv6 literals and proxy env (#122)\n\nurl_allowed parsed Url::host_str, which keeps IPv6 brackets, so IPv6\nliterals ([::1], [::ffff:127.0.0.1], ...) skipped the private-IP check.\nIP literals never reach SsrfResolver, so this was a full bypass of\nthe SSRF guard, including on redirect hops.\n\n- Strip brackets before parsing the host as an IP.\n- Match IPv6 allowlist entries by address (they never matched before).\n- Judge IPv4-mapped/compatible, NAT64, and 6to4 IPv6 by the embedded\n  IPv4; add 0/8, 100.64/10, 192.0.0/24, 198.18/15, multicast, 240/4,\n  fec0::/10, 64:ff9b:1::/48 to the deny set.\n- Ignore HTTP_PROXY/HTTPS_PROXY/ALL_PROXY, which bypassed the resolver.\n\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-03T22:15:08+08:00",
          "tree_id": "fdb4c066ebf4ce2dfdfba2396c627d59c987ee38",
          "url": "https://github.com/henry40408/lur/commit/7acc24cc78cd8f9144745dec8267bdeffc81855f"
        },
        "date": 1791036989090,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 313143,
            "range": "± 4353",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5813,
            "range": "± 46",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 208473,
            "range": "± 956",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5b3dbc9fc2251c60e8d4f7211a994b188c169917",
          "message": "docs: remove superpowers plans/specs, keep rationale in docs/decisions.md (#121)\n\nDelete docs/superpowers (plans and specs). Design rationale, rejected\nalternatives, and known limitations that existed only there move to a new\nconcise docs/decisions.md. Drop \"(spec §N)\" references from code comments,\nARCHITECTURE.md, and CLAUDE.md.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-03T22:22:15+08:00",
          "tree_id": "fdba7a881daf69e228835b5124ed170f807f7188",
          "url": "https://github.com/henry40408/lur/commit/5b3dbc9fc2251c60e8d4f7211a994b188c169917"
        },
        "date": 1791037418006,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 286025,
            "range": "± 4569",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5412,
            "range": "± 55",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 209449,
            "range": "± 4324",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f01d6415dc20da6aa68a0573cfc763de3054bdf7",
          "message": "docs: record lur.http SSRF guard design decisions (#123)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-03T22:26:23+08:00",
          "tree_id": "f8420f9ff7c449565d790a6980d9c503210383dd",
          "url": "https://github.com/henry40408/lur/commit/f01d6415dc20da6aa68a0573cfc763de3054bdf7"
        },
        "date": 1791037649965,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 148063,
            "range": "± 6027",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3230,
            "range": "± 66",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 280480,
            "range": "± 17506",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bfa9823fb324e8279baf7d360dd42a6f1ddc0bed",
          "message": "chore(deps): bump taiki-e/install-action (#126)\n\nBumps the github-actions group with 1 update: [taiki-e/install-action](https://github.com/taiki-e/install-action).\n\n\nUpdates `taiki-e/install-action` from 2.87.16 to 2.87.21\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/9114bf4d891761788c546334fd37538eae1bf8b3...4cef1412cce204788f482e778a0b9187f9626a29)\n\n---\nupdated-dependencies:\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.87.21\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: github-actions\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-10-04T23:58:18+08:00",
          "tree_id": "972caacd13734397ac868675326b78374ceb9872",
          "url": "https://github.com/henry40408/lur/commit/bfa9823fb324e8279baf7d360dd42a6f1ddc0bed"
        },
        "date": 1791129610741,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 224351,
            "range": "± 1524",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4263,
            "range": "± 84",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 163025,
            "range": "± 4339",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bb98882369d4e3860546be0c9bd14ba456eec7b0",
          "message": "feat: add lur.html and lur.feed (#127)\n\n* feat: add lur.html and lur.feed for RSSHub-style scripts\n\nlur.html parses HTML and queries it with CSS selectors; lur.feed\nserializes RSS 2.0, Atom 1.0 and JSON Feed 1.1.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* chore(deny): allow MPL-2.0 for scraper's selectors/cssparser\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* refactor(feed): write RSS/Atom with quick-xml instead of string building\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-05T08:50:36+08:00",
          "tree_id": "8edc5123cd291cd86cf6ebd5f1298c2dcd5f6638",
          "url": "https://github.com/henry40408/lur/commit/bb98882369d4e3860546be0c9bd14ba456eec7b0"
        },
        "date": 1791161548781,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 324310,
            "range": "± 3044",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5902,
            "range": "± 124",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 208954,
            "range": "± 2075",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "968db22dff7333f82b181b893f7e0db3b44dfcdf",
          "message": "feat: add lur.url and timezone-aware lur.time (#128)\n\nlur.url parses, joins and builds URLs and query strings. lur.time gains\nformat_rfc3339/format_rfc2822/format, parse_rfc2822 and a lenient parse,\nall with optional IANA or fixed-offset timezones.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-05T09:13:50+08:00",
          "tree_id": "489074da9f0bb96fa6142303eb8ca99910a8450e",
          "url": "https://github.com/henry40408/lur/commit/968db22dff7333f82b181b893f7e0db3b44dfcdf"
        },
        "date": 1791162903145,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 185727,
            "range": "± 15339",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3395,
            "range": "± 186",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 301734,
            "range": "± 15540",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ac9834a1c69615e3926a522c109b7629375a3e61",
          "message": "feat: add kv TTL and lur.http cache (#129)\n\n* feat: add kv TTL and lur.http cache\n\nPer-key expires_at for lur.kv (set/add/incr/decr/cas/update opts, expire, ttl) and a db-backed cache option for lur.http.get/GET requests.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* refactor: keep the lur.http cache in memory instead of lur.kv\n\nThe cache no longer needs --db. It is a process-wide HttpCache held in RuntimeConfig and shared by the pool, with lur.http.cache_clear() to flush it. Total size is left to the script (ttl_ms, --max-http-body per entry, opt-in per call); expired entries are freed on lookup and swept once a minute.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-05T10:41:27+08:00",
          "tree_id": "6147b530f652c0ddecdb46fe142b2fddf552491c",
          "url": "https://github.com/henry40408/lur/commit/ac9834a1c69615e3926a522c109b7629375a3e61"
        },
        "date": 1791168157552,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 152607,
            "range": "± 8186",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3152,
            "range": "± 69",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 272429,
            "range": "± 5635",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d054b0d7f53e8c7998b73d57085a549991e1516d",
          "message": "chore: shrink the release binary with strip, fat LTO and one codegen unit (#131)\n\n19.0 MB -> 13.2 MB on macOS arm64 with no benchmark regression and identical error output. panic = abort is deliberately not set: mlua unwinds Lua errors through Rust callbacks, so it turns every error into a crash.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-05T11:10:17+08:00",
          "tree_id": "7acb541386bc3bdcfee4d47040337734dc3cead2",
          "url": "https://github.com/henry40408/lur/commit/d054b0d7f53e8c7998b73d57085a549991e1516d"
        },
        "date": 1791170031485,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 156851,
            "range": "± 7477",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 2921,
            "range": "± 213",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 272892,
            "range": "± 12368",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3c65d02f5d44fc37d38b20325a643cac92123688",
          "message": "feat: add lur.xml for parsing RSS, Atom and other XML (#132)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-05T11:30:14+08:00",
          "tree_id": "8c616abe0f82a200d78c26a3eba081839c950c99",
          "url": "https://github.com/henry40408/lur/commit/3c65d02f5d44fc37d38b20325a643cac92123688"
        },
        "date": 1791171135609,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 157334,
            "range": "± 8619",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 2979,
            "range": "± 221",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 281713,
            "range": "± 8303",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6bfb1ed216e5173a642dde289043ac93ab4bd3dd",
          "message": "feat: add lur.html.sanitize backed by ammonia (#133)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-05T11:41:46+08:00",
          "tree_id": "d232b5565445b900a782ea1b1daf09c8d6ddfa36",
          "url": "https://github.com/henry40408/lur/commit/6bfb1ed216e5173a642dde289043ac93ab4bd3dd"
        },
        "date": 1791171837724,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 223374,
            "range": "± 3758",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3904,
            "range": "± 66",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 160394,
            "range": "± 569",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "65fa5c4973e2cf55bdbe4e2ba6f1349d4c6473b5",
          "message": "fix: close idle keep-alive on shutdown and cap request bodies while reading (#134)\n\nUse hyper-util GracefulShutdown and tokio-util TaskTracker for draining,\nhttp_body_util::Limited for --max-body, and percent-encoding for decoding.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-05T12:27:19+08:00",
          "tree_id": "934d9374379a1ad84d2e300969714b71f601a159",
          "url": "https://github.com/henry40408/lur/commit/65fa5c4973e2cf55bdbe4e2ba6f1349d4c6473b5"
        },
        "date": 1791174605039,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 324405,
            "range": "± 9082",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5472,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 206291,
            "range": "± 11290",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e4f3709e21bb7e030454fffd2dd1243750d00d29",
          "message": "fix: stop lur.state from keeping a tombstone for every deleted key (#135)\n\n* fix: stop lur.state from keeping a tombstone for every deleted key\n\nVersions now come from one store-wide counter, so deleted keys can be\nremoved and a recreated key still never reuses a version a reader holds.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* refactor: rename the state version counter from clock to last_version\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-05T13:46:20+08:00",
          "tree_id": "4d7a59a4301b95f59ef5f2055f8ff902ebf52c3d",
          "url": "https://github.com/henry40408/lur/commit/e4f3709e21bb7e030454fffd2dd1243750d00d29"
        },
        "date": 1791179358923,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 324982,
            "range": "± 7801",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5301,
            "range": "± 44",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 212188,
            "range": "± 5259",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "81a33d799ad17e32fbbb68cf958040dfbe4118b7",
          "message": "refactor: use sqlx begin_with transactions instead of a hand-rolled rollback guard (#136)\n\nPool::begin_with keeps our BEGIN IMMEDIATE / SERIALIZABLE statements, and dropping a sqlx Transaction already rolls back before the connection is reused. Removes PinnedTx and spawn_rollback.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-05T15:25:18+08:00",
          "tree_id": "a56302197bb18a260f4bfb13fb0823204d2ed959",
          "url": "https://github.com/henry40408/lur/commit/81a33d799ad17e32fbbb68cf958040dfbe4118b7"
        },
        "date": 1791185265485,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 321890,
            "range": "± 14162",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5507,
            "range": "± 33",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 232913,
            "range": "± 2953",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9d7ed0270d8d018b3043a9cbd8d565c487e9b698",
          "message": "refactor: share one whole-float to i64 check across argcheck, kv and cookie (#137)\n\n* refactor: share one whole-float to i64 check across argcheck, kv and cookie\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* test: import whole_f64_to_i64 in argcheck tests\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-05T15:33:02+08:00",
          "tree_id": "969fb160c3d6935376fb6761c1838c9df7cedb11",
          "url": "https://github.com/henry40408/lur/commit/9d7ed0270d8d018b3043a9cbd8d565c487e9b698"
        },
        "date": 1791185713697,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 225654,
            "range": "± 4768",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3931,
            "range": "± 127",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 161233,
            "range": "± 704",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4b2b9a6c07da3864b6106ac0c7e5f5bc28ac26b6",
          "message": "feat: open lur.fs files beneath a cap-std root handle to close the TOCTOU window (#138)\n\nPolicy roots now hold a directory handle; canonicalizing only picks the granting root, and the open is confined to it by the OS. Binary +17 KB.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-05T15:57:40+08:00",
          "tree_id": "17d2363ea32c620e6fc8d62a74db1d94254a9829",
          "url": "https://github.com/henry40408/lur/commit/4b2b9a6c07da3864b6106ac0c7e5f5bc28ac26b6"
        },
        "date": 1791187214425,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 327107,
            "range": "± 5538",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5378,
            "range": "± 37",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 207248,
            "range": "± 4987",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "191103483fb5c6cde1653860d20ece0ba21d34e0",
          "message": "test: replace hand-rolled TCP test servers with wiremock (#139)\n\nA shared tests/common helper runs wiremock on its own runtime so the http and http_cache tests stay synchronous. The proxy test keeps its raw listener, since it only records connections.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-05T16:09:01+08:00",
          "tree_id": "b7b23ad057273a9e6a2ee4a43d103722511e8b95",
          "url": "https://github.com/henry40408/lur/commit/191103483fb5c6cde1653860d20ece0ba21d34e0"
        },
        "date": 1791187904765,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 326131,
            "range": "± 8765",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5455,
            "range": "± 25",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 232166,
            "range": "± 8893",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "587aaac4a282dc468e19b5740e529bad51b1fc84",
          "message": "test: widen the timing margins of the kv incr TTL window tests (#140)\n\nA 250 ms sleep inside a 400 ms TTL (and 300 ms inside 600 ms) flaked on a slow coverage runner. Scale the windows so a sleep can overshoot by 500 ms or more without changing the outcome; sleeps never undershoot, so the expiry assertions are unaffected.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-05T16:24:53+08:00",
          "tree_id": "5af3bc21c768608f7b105d98cc205900b97b1a17",
          "url": "https://github.com/henry40408/lur/commit/587aaac4a282dc468e19b5740e529bad51b1fc84"
        },
        "date": 1791188839591,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 292668,
            "range": "± 2701",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5022,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 208177,
            "range": "± 1041",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "97d6ba8f165b5e1377952d32991071a423bd55ac",
          "message": "chore(deps): bump rust-toolchain from 1.98.1 to 1.99.0 (#124)\n\n* chore(deps): bump rust-toolchain from 1.98.1 to 1.99.0\n\nBumps [rust-toolchain](https://github.com/rust-lang/rust) from 1.98.1 to 1.99.0.\n- [Release notes](https://github.com/rust-lang/rust/releases)\n- [Changelog](https://github.com/rust-lang/rust/blob/main/RELEASES.md)\n- [Commits](https://github.com/rust-lang/rust/compare/1.98.1...1.99.0)\n\n---\nupdated-dependencies:\n- dependency-name: rust-toolchain\n  dependency-version: 1.99.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\n\n* fix: satisfy clippy assert_is_empty on Rust 1.99\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* test: widen the TTL window in the pg kv set/add/ttl test\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>\nCo-authored-by: Heng-Yi Wu <2316687+henry40408@users.noreply.github.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-09T10:36:30+08:00",
          "tree_id": "57eac38ce5acfe8f4a857aeae10d1719a22f35da",
          "url": "https://github.com/henry40408/lur/commit/97d6ba8f165b5e1377952d32991071a423bd55ac"
        },
        "date": 1791513677511,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 320186,
            "range": "± 7065",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5431,
            "range": "± 69",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 205140,
            "range": "± 4663",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "897aad269812351cf54d0d3902b631d0c812602e",
          "message": "chore(deps): bump taiki-e/install-action (#141)\n\nBumps the github-actions group with 1 update: [taiki-e/install-action](https://github.com/taiki-e/install-action).\n\n\nUpdates `taiki-e/install-action` from 2.87.21 to 2.87.23\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/4cef1412cce204788f482e778a0b9187f9626a29...861a07ce7084f55488e375df125cdc99bba60eb7)\n\n---\nupdated-dependencies:\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.87.23\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: github-actions\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-10-11T20:00:39+08:00",
          "tree_id": "d99e11c615347f751f4ddedd5203742b0efc0ccd",
          "url": "https://github.com/henry40408/lur/commit/897aad269812351cf54d0d3902b631d0c812602e"
        },
        "date": 1791720230919,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 259363,
            "range": "± 18148",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4238,
            "range": "± 112",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 145559,
            "range": "± 972",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "aa834dc5895d3bce550407c07ea705c85667e37b",
          "message": "feat: add optional route params, req.origin/url and lur.time.try_parse (#143)\n\n* feat: add optional route params, req.origin/url and lur.time.try_parse\n\n- serve: trailing :name? route params; overlapping routes fail at load\n- serve: req.origin / req.url from Host and X-Forwarded-Proto\n- time: try_parse returns nil for unparseable text\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* refactor: validate the Host header with http::uri::Authority\n\nReplaces the hand-written authority check. http is already in the tree via\nhyper; it tolerates userinfo and non-numeric ports, so the parsed host and\nport must still account for the whole string.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* Revert \"refactor: validate the Host header with http::uri::Authority\"\n\nThis reverts commit 8f7cf4855aa95131f1247380207e712bd1d5e168.\n\n* test: cover malformed Host values in req.origin validation\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-11T23:22:35+08:00",
          "tree_id": "2c6c293d61080cee87d8c4d4561e4e844cd664e8",
          "url": "https://github.com/henry40408/lur/commit/aa834dc5895d3bce550407c07ea705c85667e37b"
        },
        "date": 1791732298601,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 294426,
            "range": "± 5368",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4957,
            "range": "± 50",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 444362,
            "range": "± 2156",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "92e8193f486652eb7c863ba6917b1cda53b7e209",
          "message": "feat(http): add res.text() and res.html() to lur.http responses (#145)\n\n* feat(http): add res.text() and res.html() response helpers\n\nDecode the body with the Content-Type charset via the lur.charset rules.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* docs(http): fix res.text() precedence wording and add BOM test\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-11T23:47:33+08:00",
          "tree_id": "56229a709ae0bceae619ac3971dc96928f363f78",
          "url": "https://github.com/henry40408/lur/commit/92e8193f486652eb7c863ba6917b1cda53b7e209"
        },
        "date": 1791733807619,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 349524,
            "range": "± 13141",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5926,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 181980,
            "range": "± 1105",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "92d1ec5b8564390b86576c23054055bec9881a87",
          "message": "feat(async): add lur.async.map with limit and drop_errors (#146)\n\n* feat: add lur.async.map with limit and drop_errors\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* fix: make lur.async.map fail fast past 30 items and clamp huge limits\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-11T23:52:11+08:00",
          "tree_id": "847e5be7e7cf3c9d7169ad182e6a53759db74746",
          "url": "https://github.com/henry40408/lur/commit/92d1ec5b8564390b86576c23054055bec9881a87"
        },
        "date": 1791734058234,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 247435,
            "range": "± 2121",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4242,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 143823,
            "range": "± 1485",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f0f6c4b71ecf94ca023ce85b4622ebda45a6907e",
          "message": "fix(async): bound combinators with a sliding window and fail fast beyond 30 tasks (#147)\n\nAll lur.async combinators now run through one drive helper that keeps at\nmost a window of futures alive (--max-concurrency, plus map's limit),\ninstead of creating every future up front. Long lists no longer park\nthousands of futures on the semaphore (20k items, limit=64: 44ms -> 9.5ms),\nand all() returns the first error immediately instead of falling back to\nFuturesOrdered above 30 tasks.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-12T00:07:46+08:00",
          "tree_id": "597b6fd511250131106fa2b05f9a2b5ad90c677b",
          "url": "https://github.com/henry40408/lur/commit/f0f6c4b71ecf94ca023ce85b4622ebda45a6907e"
        },
        "date": 1791735015633,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 363221,
            "range": "± 27788",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5983,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 183117,
            "range": "± 1879",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 20297296,
            "range": "± 434136",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e387552199ba585275097c5de8873fddecbd1489",
          "message": "feat: add json null drop, http form bodies, html text trim and feed skip_invalid (#148)\n\n- lur.json.decode / res.json accept {null = \"drop\"}: null keys are omitted\n  and null array elements removed (arrays compact).\n- lur.http.* accept form = {...}, encoded as x-www-form-urlencoded with\n  sorted keys; mutually exclusive with body/json.\n- node:text({trim = true}) trims Unicode whitespace on lur.html nodes.\n- lur.feed.{rss,atom,json} accept {skip_invalid = true} to skip items with\n  a missing or blank title.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-12T00:20:26+08:00",
          "tree_id": "1a0b6cf646cdad9a1a68080dd4a5fa801ea696db",
          "url": "https://github.com/henry40408/lur/commit/e387552199ba585275097c5de8873fddecbd1489"
        },
        "date": 1791735761199,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 263309,
            "range": "± 3225",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4199,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 144550,
            "range": "± 3099",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 15502896,
            "range": "± 108709",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d5336b446399d5f46fe0ae51f3612f969600a15a",
          "message": "feat(state): add ttl_ms, evictable caps, state.ttl and state.fetch (#149)\n\n* feat(state): add ttl_ms, evictable caps, state.ttl and state.fetch\n\nlur.state writes take { ttl_ms, evictable } with lur.kv's expiry rules.\n--state-max-entries/--state-max-bytes drop only evictable entries\n(expired first, then LRU); a write that cannot fit raises and changes\nnothing. fetch(key, {ttl_ms, stale_ms?}, fn) loads on miss and falls back\nto a stale value when the loader raises.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* fix(state): review fixes for ttl/evictable/fetch\n\n- skip the full-map scan on writes at the cap unless something can have expired\n- evict expired (stale) entries before live ones, as documented\n- keep the stale window across cas/update/incr\n- fetch stores with a version-0 compare-and-set so it cannot overwrite a write\n  made while the loader ran\n- widen timing margins in tests\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-12T10:01:19+08:00",
          "tree_id": "d72e2f3bd681094cc7eae5cae29628d9d8fd7f45",
          "url": "https://github.com/henry40408/lur/commit/d5336b446399d5f46fe0ae51f3612f969600a15a"
        },
        "date": 1791770625492,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 356972,
            "range": "± 10190",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5865,
            "range": "± 42",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 180972,
            "range": "± 1001",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 19801021,
            "range": "± 170481",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6caf26d8c9c73c6e7eeb898fc9b9ef322ef3c6c3",
          "message": "feat(html,xml): add node:text(css) shorthand (#152)\n\n* feat(html): add node:text(css) shorthand returning nil when nothing matches\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* feat(xml): add node:text(path) and reject extra text() arguments\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-12T11:21:20+08:00",
          "tree_id": "0a4de4945dac2d94c28e40e4624c65ff1d79370d",
          "url": "https://github.com/henry40408/lur/commit/6caf26d8c9c73c6e7eeb898fc9b9ef322ef3c6c3"
        },
        "date": 1791775430973,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 369810,
            "range": "± 2907",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5737,
            "range": "± 124",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 184131,
            "range": "± 1128",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 21779391,
            "range": "± 368292",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b02041e231a115fd3446b90ddfa321ff8a1623db",
          "message": "feat(validate): add lur.validate schema toolkit with structured errors (#154)\n\n* feat(validate): add lur.validate schema toolkit with structured errors\n\nComposable str/int/number/bool/one_of/list/object/optional schemas, plain\nfunction validators, parse/try entry points and a {kind, message, issues}\nerror table. Table errors are raised through one Lua wrapper (capabilities/\nraise.rs) and survive pcall and lur.async combinators.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* fix(validate): drop async rescue trampoline, lock error metatable, honour optional defaults\n\n- Revert lur.async/runtime changes (xpcall trampoline cost +24-49% on\n  vm_cold_start/async_map/async.all); a table error raised inside an async\n  task now arrives as its message string (documented).\n- Compile the raise wrapper factory to bytecode once per process.\n- Error metatable is read-only with __metatable = false.\n- optional(x{default}) still fills the default.\n- Function validators raising a table without __tostring get a fixed message.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-12T11:25:58+08:00",
          "tree_id": "51b5b951df743811b8dbbefef228e312f63eb002",
          "url": "https://github.com/henry40408/lur/commit/b02041e231a115fd3446b90ddfa321ff8a1623db"
        },
        "date": 1791775711284,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 376358,
            "range": "± 3554",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5912,
            "range": "± 137",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 194320,
            "range": "± 6824",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 21565915,
            "range": "± 127663",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "19bc7baed5432520820498c73deed9e4edd59e71",
          "message": "feat(serve): add lur.serve.abort and req.valid_query / req.valid_params (#155)\n\n* feat(serve): add lur.serve.abort and req.valid_query/valid_params\n\nabort ends a handler with a JSON error response; the server recognises an\nuncaught abort through a per-VM slot cleared before every run. req.valid_*\nvalidate query/params with lur.validate and abort with fail_status.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* fix(serve): bound JSON encode depth, pin validate.try, tidy abort follow-ups\n\n- lua_to_json caps nesting at 128 levels so cyclic/deep tables raise an\n  ordinary error instead of overflowing the native stack\n- abort encodes data before re-taking the slot lock\n- req.valid_* use the lur.validate.try captured at install time\n- truncate the logged abort message to 200 chars\n- fix README valid_query example, document message-match caveat\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-12T12:13:33+08:00",
          "tree_id": "513e97ec45f98202efd1ad728fd4727ebb6060c2",
          "url": "https://github.com/henry40408/lur/commit/19bc7baed5432520820498c73deed9e4edd59e71"
        },
        "date": 1791778531905,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 161399,
            "range": "± 8545",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3095,
            "range": "± 113",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 256919,
            "range": "± 8260",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 13328922,
            "range": "± 854650",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "34d8f4c43ade8c3d6bd7cfd658443110f89133eb",
          "message": "feat(serve): add req.form / req.form_all and req.valid_body (#156)\n\n* feat(serve): add req.form / req.form_all and req.valid_body\n\nreq.form() / req.form_all() parse urlencoded bodies with the existing\nquery decoder; req.valid_body dispatches on Content-Type (JSON, urlencoded,\nelse 415) and aborts like req.valid_query.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* fix(validate): treat lur.null as absent for optional/default; tighten valid_body docs\n\nJSON null for an object field or the root now counts as absent, so\noptional/default apply and required fields report \"is required\".\nList items are not normalized. 415 omits data when Content-Type is\nmissing.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-12T12:42:51+08:00",
          "tree_id": "cb71a6c1a534c3ddf7d07f7bf766e342c9590861",
          "url": "https://github.com/henry40408/lur/commit/34d8f4c43ade8c3d6bd7cfd658443110f89133eb"
        },
        "date": 1791780321122,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 393351,
            "range": "± 3929",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 6041,
            "range": "± 341",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 181840,
            "range": "± 2975",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 21593061,
            "range": "± 162149",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "241c45d98534a9cfb8373df056cb98d35aed91a6",
          "message": "fix(sandbox): freeze every lur.* sub-table (#157)\n\n* fix(sandbox): freeze nested lur.* tables so pooled VMs cannot be tampered\n\nluaL_sandbox only freezes one level; lur.json.encode = f succeeded and\npersisted across requests on a pooled VM. Freeze every capability table\n(and the nested lur.crypto.hex / lur.args.*) at install time.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* docs: tighten lur.* freeze notes and assert poison test\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-12T13:40:01+08:00",
          "tree_id": "3d3508e6d735e4ca1aca9425dcc809569e2a18cf",
          "url": "https://github.com/henry40408/lur/commit/241c45d98534a9cfb8373df056cb98d35aed91a6"
        },
        "date": 1791783751357,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 377062,
            "range": "± 31704",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5448,
            "range": "± 46",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 187625,
            "range": "± 777",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 19892873,
            "range": "± 133577",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f027808f2396e6e1de70bdf7580e99bca9859588",
          "message": "test(serve): walk the lur tree for writable tables in serve mode (#158)\n\n* test(serve): walk the lur tree for writable tables in serve mode\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* test(serve): reword frozen-tree guard comments\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-12T13:54:50+08:00",
          "tree_id": "21abdb32dd15d5e82c869dcf7965a409fb9b9bb9",
          "url": "https://github.com/henry40408/lur/commit/f027808f2396e6e1de70bdf7580e99bca9859588"
        },
        "date": 1791784634324,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 288931,
            "range": "± 2668",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4207,
            "range": "± 72",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 144893,
            "range": "± 5889",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 15853039,
            "range": "± 331399",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0d85e7c21c12ee222d37b9d5efabcbae6354eed3",
          "message": "docs(readme): restructure the Lua API reference (#159)\n\n* docs(readme): restructure the Lua API reference\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* docs(readme): apply review fixes to the Lua API reference\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* docs(readme): place Validation after Data & I/O\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-12T13:58:47+08:00",
          "tree_id": "f97e37cfe4482ae8a016f63edf833069aedafee2",
          "url": "https://github.com/henry40408/lur/commit/0d85e7c21c12ee222d37b9d5efabcbae6354eed3"
        },
        "date": 1791784877890,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 404539,
            "range": "± 10360",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5868,
            "range": "± 43",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 181470,
            "range": "± 1005",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 21295806,
            "range": "± 266807",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "cf6183318196618e1f2938ab69acf329a9b85381",
          "message": "docs(claude): require docs to ship with behaviour changes (#160)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-12T14:04:46+08:00",
          "tree_id": "8d1c9463ab744c006db031ec516ad60397e1b14a",
          "url": "https://github.com/henry40408/lur/commit/cf6183318196618e1f2938ab69acf329a9b85381"
        },
        "date": 1791785238127,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 390633,
            "range": "± 2592",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5843,
            "range": "± 55",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 185855,
            "range": "± 2314",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 20746910,
            "range": "± 212846",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f9693c99697c8ce57df1f708fae676793a15a719",
          "message": "docs(guide): restructure the guide, render tables in lur docs (#161)\n\n* docs(guide): restructure the guide and fill gaps\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* fix(docs): render tables and loose lists in lur docs\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* docs(guide): apply review fixes and test serve examples\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* test(docs): cover table and list rendering in lur docs\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-12T15:36:08+08:00",
          "tree_id": "aedc827fd2865f112cb37c0b41faf5d4645e473f",
          "url": "https://github.com/henry40408/lur/commit/f9693c99697c8ce57df1f708fae676793a15a719"
        },
        "date": 1791790717876,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 397537,
            "range": "± 13900",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5847,
            "range": "± 64",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 183307,
            "range": "± 776",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 21191251,
            "range": "± 198920",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b89c59b61f5c7d2be72af0cbbbb0b7f4352637fe",
          "message": "feat(async): preserve validation and abort error tables across lur.async tasks (#162)\n\n* feat(async): preserve error tables across lur.async task boundaries\n\nA table error (lur.validate, lur.serve.abort) raised inside a lur.async\ntask used to reach the combinator's caller as a string: mlua renders a\nfailed thread's error value with luaL_tolstring and keeps only the text.\nThat rendering calls the table's __tostring, which is error_meta's Rust\nfunction, so it now records the table in a per-VM slot. Right after a\ntask fails, the combinator takes it back (matched by message) and\nall/race/map re-raise it through a raising wrapper; settled returns it\nin `err`. Nothing extra runs per task on success; the slot is reset per\nrun (Runtime::guarded, call_handler) for pool isolation.\n\nOne raise factory is now loaded per VM and shared by validate, serve and\nasync. Adds an async_all_small_x1000 bench for per-call overhead.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* test(async): pin per-run reset and newline match boundary\n\nReset the recovered-error slot at the end of every run too, so a\nrendered error table does not stay alive on an idle pooled VM.\n\nAdd pool-isolation tests (one-shot Runtime and a pool-size-1 server)\nthat fail if the reset is removed, and a test that an uncaught \"xy\"\nis not mistaken for a caught abort \"x\". Document that the match is the\nmessage alone or followed by a newline. Add async_race_small_x1000.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* perf(async): return one value from wrapped combinators\n\nall/race/map's inner functions returned (true, value) for the raising\nwrapper; that second return value cost ~700 instructions per call.\nThey now return the value alone and signal failure by returning a\nprivate per-VM sentinel table carrying the error table, which the\nwrapper empties and raises (raise::raising_hot + raise::Sentinel).\n\n100k lur.async.all / race calls vs main (instructions, cycles):\nall  +3.8% / +3.0% -> +2.6% / +1.6%\nrace +4.9% / +4.2% -> +3.9% / +2.2%\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* docs: error tables survive lur.async tasks\n\nREADME.md and docs/GUIDE.md said a validation or abort error raised in a\nlur.async task reached the combinator's caller as a string. pcall around\nall/race/map now gets the original table and settled's err holds it;\nany still joins failures as text, and a script's own error({...}) table\nand plain errors are unchanged. GUIDE gains a runnable example.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* docs(decisions): record the race wrapper overhead\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-12T16:20:55+08:00",
          "tree_id": "3a860f4b5589e994ecabc3a1acfda70c99dfdcb1",
          "url": "https://github.com/henry40408/lur/commit/b89c59b61f5c7d2be72af0cbbbb0b7f4352637fe"
        },
        "date": 1791793443679,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 348995,
            "range": "± 4111",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5649,
            "range": "± 38",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 392486,
            "range": "± 2498",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 21843789,
            "range": "± 398382",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3469451,
            "range": "± 14416",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1959269,
            "range": "± 14173",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "cb40092732fc42dc3c3b35dd0b15368b32f05046",
          "message": "feat(state): single-flight lur.state.fetch and release timed-out host futures (#163)\n\n* feat(state): single-flight lur.state.fetch across the VM pool\n\nConcurrent misses on one key now run the loader once; the other callers\nwait (each under its own timeout) and share the outcome:\n\n- value (incl. nil and uncacheable values) -> \"hit\"; nil stays uncached\n- loader error -> stale fallback, else the same error; not retried or\n  remembered\n- leader timed out or cancelled -> exactly one waiter takes over\n\nA LeadGuard removes the flight on every exit (finish publishes first;\nan unfinished drop closes the watch channel = handoff). A fetch inside a\nloader that would wait on itself (same key or a cycle of keys, also\nacross VMs) runs inline as before. Flights record their VM and are\nremoved when that VM's run ends, so a leader parked in a suspended,\nreachable coroutine cannot block the key. The hit path is unchanged.\n\nAlso fix timed-out runs orphaning pending host futures until a GC: the\ndeadline interrupt no longer raises inside mlua's async poll loop,\nwith_timeout clears the deadline before dropping the call, and timed-out\nor OOM runs end with a GC backstop.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* fix(state): don't wait on a fetch leader the run parked itself\n\nA run that parked a lur.state.fetch leader in a suspended coroutine and\nthen fetched the same key waited on itself: forever without a timeout,\nand in serve it blocked every later caller of the key.\n\nEvery lur.async task now gets per-VM numbers for itself and its\ncombinator call, pushed on a thread-local stack around each poll; polls\nnest, so the stack is the running task plus the tasks it runs under. A\nflight records the stack its leader started under. A caller on the same\nVM finds the leader's innermost task on its own stack and runs the\nloader inline unless, just below it, the leader runs under a sibling\ntask of the caller's own combinator call (the only case that waits; this\nalso covers a coroutine parking a whole combinator, and a coroutine\nresumed from another task). When a task ends, flights led under it are\nremoved, handing off to waiters; a per-task count keeps that off the\nstore lock. The rule errs only towards a duplicate load. A leader parked\nin a still-running sibling task stays a documented limitation (the\nsibling waits for that task or its timeout).\n\nThe interrupt's past-deadline path moves out of line (#[cold]), which\ntakes the hook's per-interrupt cost back to main's (+2.15% -> +0.36%\ninstructions on a pure compute loop).\n\nTests pin what the review found unpinned: the poll-frame interrupt skip\n(a timed-out handler's nested db.tx must release the write lock), a\ndropped leader handing off while its run carries on, and a leader's OOM\nreaching waiters as a script error. Docs note that the first loader to\nfinish stores (so the leader's ttl_ms/stale_ms win over its waiters')\nand that ClearDeadline and the reclaim GC are belt-and-braces.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* docs(state): state the single-flight self-wait exception and measured cost\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-12T21:04:06+08:00",
          "tree_id": "48b7af42ff0393ae02676d0c3d564dfd0dc047d7",
          "url": "https://github.com/henry40408/lur/commit/cb40092732fc42dc3c3b35dd0b15368b32f05046"
        },
        "date": 1791810452302,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 352903,
            "range": "± 6944",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5821,
            "range": "± 62",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 395330,
            "range": "± 4181",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 22344151,
            "range": "± 331329",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3580822,
            "range": "± 44444",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 2025186,
            "range": "± 14567",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2161454,
            "range": "± 11395",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2165610,
            "range": "± 40915",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5d4f0732dfef4bcf6ac3cbc2a935fbab322913fa",
          "message": "refactor(state): track single-flight leaders with a resume depth instead of per-task ids (#164)\n\n* refactor(state): track parked fetch leaders by coroutine resume depth\n\nReplace the per-task POLLING/TaskGroup tracking from #163 with\ncoroutine.resume/wrap replacements that count Lua-level resume depth per\nVM. A flight records the depth it started at; when the resume at depth d\nreturns, for any reason, the VM's flights at depth >= d hand off. This\nalso fixes the cases #163 left waiting: a leader parked inside a\nstill-running sibling task, and one whose coroutine moved between\nsibling tasks.\n\nThe replacements are Luau's lcorolib functions redone over the C API\n(state/resume.rs, the crate's only unsafe), so errors, luaL_where\nprefixes, tracebacks and debug.info match the builtins; tests/coroutine.rs\ncompares both. A caller waiting on a leader of its own VM collects\ngarbage once a second, so a leader killed by a memory error in mlua's\npoll loop hands off. async_ops.rs returns to its pre-#163 state.\n\nBenchmarks (6 interleaved rounds vs main): coroutine_resume_10k +1.5%,\ncoroutine_wrap_generator_10k +4.4%, vm_cold_start -0.6%, async_* -2%\nto -3%, state_fetch_* within noise.\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n\n* docs(state): record both benchmark runs and the dead-leader cases\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* test(state): pin the Luau and mlua-sys versions resume.rs was checked against\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Opus 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-12T22:16:01+08:00",
          "tree_id": "2cb39f34c02013823128468645a0a2b9a5b4b187",
          "url": "https://github.com/henry40408/lur/commit/5d4f0732dfef4bcf6ac3cbc2a935fbab322913fa"
        },
        "date": 1791814792232,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 396884,
            "range": "± 9693",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 6053,
            "range": "± 44",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 186518,
            "range": "± 751",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 19519328,
            "range": "± 171112",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3451899,
            "range": "± 20828",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1850962,
            "range": "± 34740",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1942302,
            "range": "± 20598",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2203803,
            "range": "± 56738",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1227825,
            "range": "± 21720",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1375376,
            "range": "± 18928",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a425eec3c7d072d5670f4fea0ade51a183329e06",
          "message": "docs: fill kv incr/decr Returns and clarify task error-table wording (#165)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-12T22:23:35+08:00",
          "tree_id": "2c740d64c52141b04ec37faeb587f9d32200a988",
          "url": "https://github.com/henry40408/lur/commit/a425eec3c7d072d5670f4fea0ade51a183329e06"
        },
        "date": 1791815240576,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 397609,
            "range": "± 19308",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 6019,
            "range": "± 135",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 192943,
            "range": "± 5361",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 20247432,
            "range": "± 231249",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3916508,
            "range": "± 29399",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 2130528,
            "range": "± 22727",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2046944,
            "range": "± 46574",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2208865,
            "range": "± 47669",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1286615,
            "range": "± 13842",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1394564,
            "range": "± 30122",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "26d7aec3de64f4b24def4b18a48aef8e1511abfa",
          "message": "fix(docs): wrap wide tables, use display width, keep bars in quoted tables (#166)\n\n* fix(docs): wrap wide tables, use display width for CJK, keep blockquote bar on tables\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* fix(docs): read terminal width via TIOCGWINSZ and measure cells with unicode-width\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-12T22:32:09+08:00",
          "tree_id": "5e2a01a7fd3ad1de0cd492a82bb4ede026dbb2c4",
          "url": "https://github.com/henry40408/lur/commit/26d7aec3de64f4b24def4b18a48aef8e1511abfa"
        },
        "date": 1791815781739,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 359993,
            "range": "± 5226",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5540,
            "range": "± 29",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 188016,
            "range": "± 1043",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 19610272,
            "range": "± 124364",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3313331,
            "range": "± 35670",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1884746,
            "range": "± 27416",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2047001,
            "range": "± 13256",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2184607,
            "range": "± 56906",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1450107,
            "range": "± 50218",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1531945,
            "range": "± 54964",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d7816cf7ef2d401d6e5b2f1518d607211aa646fa",
          "message": "fix(docs): track blockquote and list nesting when rendering lur docs (#167)\n\n* fix(docs): track blockquote nesting with a container stack\n\nReplace the in_blockquote bool with a stack of open quotes and lists so every\nblock inside a quote carries one bar per level composed with list indents:\nnested quote tables, lists in quotes, paragraphs/code after tables and\ncontinuation lines keep their bars.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* fix(docs): tidy quoted tables on list markers, nested quote separators, heading margin\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* fix(docs): satisfy clippy nonminimal_bool in nested quote separator\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-12T22:57:38+08:00",
          "tree_id": "f21e2979eac519d10e4ec08f6036a0719334a91c",
          "url": "https://github.com/henry40408/lur/commit/d7816cf7ef2d401d6e5b2f1518d607211aa646fa"
        },
        "date": 1791817290313,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 387832,
            "range": "± 2104",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5935,
            "range": "± 86",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 212895,
            "range": "± 12481",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 20323466,
            "range": "± 584653",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3641713,
            "range": "± 18564",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1929860,
            "range": "± 135399",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1973793,
            "range": "± 13315",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2242435,
            "range": "± 48425",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1246892,
            "range": "± 15124",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1393101,
            "range": "± 18174",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6d803b32946413da8af2d19dbb409a6d3f95516e",
          "message": "fix(docs): re-open bold/emphasis after the quote prefix on continuation lines (#168)\n\nThe prefix's RESET cancelled an inline style open across a soft or hard\nbreak inside a blockquote, so the continued text lost its style.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-12T23:05:49+08:00",
          "tree_id": "9575f615f2f4980e32ee6ce5b064cff336ee2873",
          "url": "https://github.com/henry40408/lur/commit/6d803b32946413da8af2d19dbb409a6d3f95516e"
        },
        "date": 1791817782871,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 398351,
            "range": "± 2462",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 6116,
            "range": "± 26",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 183979,
            "range": "± 1576",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 21360855,
            "range": "± 379936",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3650836,
            "range": "± 27756",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1932841,
            "range": "± 13993",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1986723,
            "range": "± 25161",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2223719,
            "range": "± 44708",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1280874,
            "range": "± 22379",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1372144,
            "range": "± 19995",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5492a4efb807989eeeec51d9baa4367c2c2bed22",
          "message": "test(serve): assert the timed-out tx releases its lock, not that writes are fast (#170)\n\na_timed_out_handler_releases_what_its_nested_tasks_hold flaked on CI: a\n/write took 281 ms (bound 250 ms), and under llvm-cov it hit the 300 ms\nper-event timeout (503). Each autocommit write fsyncs the WAL and its\ndirectory; injecting 140 ms per fsync reproduces both failures on Linux,\nand so does a control with no transaction or timeout at all. The lock is\nreleased promptly; the write is just slow on a loaded disk.\n\nWrite through a second server on the same file with a 5 s timeout, so the\ntest checks that the lock is released and the row rolled back. Disabling\nthe poll-loop skip still fails it (503).\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-12T23:35:36+08:00",
          "tree_id": "cea0c26be5d01468dc328acc2a1ebb6501b3a345",
          "url": "https://github.com/henry40408/lur/commit/5492a4efb807989eeeec51d9baa4367c2c2bed22"
        },
        "date": 1791819558180,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 387106,
            "range": "± 6015",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5808,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 183938,
            "range": "± 1904",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 21434974,
            "range": "± 155499",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3469270,
            "range": "± 18455",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1891155,
            "range": "± 15664",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1988067,
            "range": "± 8457",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2245711,
            "range": "± 34802",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1305749,
            "range": "± 33050",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1389504,
            "range": "± 11386",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c9e2cb18776f486ad9c33579d41f71b4b21b032a",
          "message": "chore(deny): temporarily ignore RUSTSEC-2021-0157 (#172)\n\nammonia 4.2.1 is not exposed (no style attr / filter_style_properties).\nFix 4.2.3 is inside the 168h cooldown until 2026-10-18 06:27 UTC.\nTracked in #171.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-13T10:27:30+08:00",
          "tree_id": "a070516b91c17176da5495390d5c8f7213daef3e",
          "url": "https://github.com/henry40408/lur/commit/c9e2cb18776f486ad9c33579d41f71b4b21b032a"
        },
        "date": 1791858674207,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 392950,
            "range": "± 7617",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 6068,
            "range": "± 37",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 184177,
            "range": "± 1311",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 19521335,
            "range": "± 211806",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3434324,
            "range": "± 207574",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1869518,
            "range": "± 22030",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2015087,
            "range": "± 6949",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2205606,
            "range": "± 69761",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1299356,
            "range": "± 8883",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1379474,
            "range": "± 16310",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "84eeca68fcfb45a82db2f5bd74450ccc566996bf",
          "message": "chore(deny): temporarily ignore RUSTSEC-2021-0158 (#175)\n\nammonia 4.2.1 is only exposed when SVG animateMotion, animateTransform or\nanimateColor are allowed; sanitize.rs uses the default Builder, which\nallows none of them. The fix (4.2.3) is inside the 168h cooldown until\n2026-10-18 06:27 UTC. Tracked in #174.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-14T02:08:19+08:00",
          "tree_id": "da3101017445c1b929a7b97438800bd47f5da7e8",
          "url": "https://github.com/henry40408/lur/commit/84eeca68fcfb45a82db2f5bd74450ccc566996bf"
        },
        "date": 1791915124078,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 391655,
            "range": "± 15950",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5959,
            "range": "± 31",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 185492,
            "range": "± 2161",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 19116863,
            "range": "± 285776",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3493953,
            "range": "± 12299",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1833004,
            "range": "± 27914",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1932309,
            "range": "± 22784",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2124551,
            "range": "± 64218",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1262240,
            "range": "± 11754",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1383673,
            "range": "± 37809",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "eaa0432c01bdb9d95eff4c91c6779042f9afc73b",
          "message": "fix(io): bound lur.stdin.read(n) allocation to data actually read (#173)\n\n* fix(io): bound stdin.read(n) allocation to data actually read\n\nread_up_to pre-allocated n bytes via buf.resize(n, 0), so a large n\nsuch as lur.stdin.read(1e15) could abort the process with OOM. Read\nthrough Read::take(n).read_to_end instead, which grows incrementally\nand retries on Interrupted. Semantics are unchanged.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* test(io): drop 1<<40 assertion that thrashes memory on regression\n\nThe usize::MAX case already fails fast with a capacity overflow if\nread_up_to ever pre-allocates again. The 1 << 40 case instead exhausts\nmemory for about a minute before being killed, which can take down a CI\nrunner. Also note that read data lives outside the Lua memory limit.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-14T10:46:02+08:00",
          "tree_id": "a3b3b3df0a5ec6c1fd7e3939392baf51d40fc299",
          "url": "https://github.com/henry40408/lur/commit/eaa0432c01bdb9d95eff4c91c6779042f9afc73b"
        },
        "date": 1791946187337,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 290985,
            "range": "± 4202",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4311,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 371994,
            "range": "± 1246",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 18956975,
            "range": "± 186154",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2857762,
            "range": "± 50410",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1682853,
            "range": "± 7080",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1685192,
            "range": "± 112785",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2112753,
            "range": "± 26661",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1455145,
            "range": "± 10325",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1845842,
            "range": "± 14153",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "94d89d19b59683a3f220d853903603e161eba472",
          "message": "chore(deny): temporarily ignore RUSTSEC-2026-0346 to 0349 (rustls) (#178)\n\n* chore(deny): temporarily ignore RUSTSEC-2026-0346\n\nrustls 0.23.46 is inside the 168h cooldown until 2026-10-21 09:54 UTC.\nTracked in #177.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* chore(deny): also ignore RUSTSEC-2026-0347 to 0349\n\nAll fixed by rustls 0.23.46, same cooldown as -0346 (#177).\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-14T23:10:50+08:00",
          "tree_id": "beea26b79628a126d5b82caa6108c1f4f9bd30c2",
          "url": "https://github.com/henry40408/lur/commit/94d89d19b59683a3f220d853903603e161eba472"
        },
        "date": 1791990855069,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 183205,
            "range": "± 4805",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3406,
            "range": "± 42",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 273108,
            "range": "± 6488",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 14216201,
            "range": "± 126631",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2157171,
            "range": "± 33070",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1247571,
            "range": "± 42043",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1236887,
            "range": "± 57684",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2124099,
            "range": "± 36617",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1052215,
            "range": "± 50691",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1392862,
            "range": "± 26100",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a9d42eb6a2f85e6823b5231628fd0e66fc751894",
          "message": "docs: align CLAUDE.md with repo and shared conventions (#176)\n\n- Use a test filter that matches real tests (test(route)).\n- Clarify that only the Codecov upload and benchmark alerts are informational.\n- Note that GitHub Actions are pinned by commit SHA.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-14T23:15:17+08:00",
          "tree_id": "d10f3817019350f17ba14db54915873276c58187",
          "url": "https://github.com/henry40408/lur/commit/a9d42eb6a2f85e6823b5231628fd0e66fc751894"
        },
        "date": 1791991147555,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 407652,
            "range": "± 15584",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 6008,
            "range": "± 218",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 185303,
            "range": "± 10457",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 21226915,
            "range": "± 296427",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3501752,
            "range": "± 101531",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1895891,
            "range": "± 20913",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2032117,
            "range": "± 31710",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2246753,
            "range": "± 48308",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1434282,
            "range": "± 25812",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1518128,
            "range": "± 22349",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a65bbd5c3092c1a0115cc916ae340b869716fb50",
          "message": "docs: unify shared CLAUDE.md wording (#179)\n\n* docs: align CLAUDE.md test selection, version and release notes\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* docs: tighten CLAUDE.md wording after review\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-14T23:32:39+08:00",
          "tree_id": "0121a9d463c02833545d0a15e635c7ad35cfcfc6",
          "url": "https://github.com/henry40408/lur/commit/a65bbd5c3092c1a0115cc916ae340b869716fb50"
        },
        "date": 1791992343603,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 397406,
            "range": "± 6374",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 6000,
            "range": "± 43",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 183981,
            "range": "± 2381",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 21153348,
            "range": "± 110949",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3501617,
            "range": "± 93918",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1899441,
            "range": "± 24585",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2019786,
            "range": "± 15735",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2163012,
            "range": "± 61620",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1371661,
            "range": "± 24755",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1381151,
            "range": "± 12246",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "050d75a81c1e4428e4d7730a9a5144cf91692d58",
          "message": "feat(text): add lur.text.replacer with first/longest matching (#180)\n\nMany-to-many literal replacement over a byte trie (Go strings.NewReplacer\nsemantics; opts.match = \"longest\" for longest-first). opts.key shares one\nmatcher across the pool via Weak refs; --replacer-max-bytes caps live size\n(per VM unkeyed, per process keyed). replace caps output at the VM memory\nlimit and polls the deadline.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-15T01:49:14+08:00",
          "tree_id": "a784ee788f594d4fea32c03e95f4d19e84a179b9",
          "url": "https://github.com/henry40408/lur/commit/050d75a81c1e4428e4d7730a9a5144cf91692d58"
        },
        "date": 1792000356099,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 184315,
            "range": "± 6465",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3328,
            "range": "± 72",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 270062,
            "range": "± 7270",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 14257615,
            "range": "± 187831",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2235100,
            "range": "± 77765",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1296262,
            "range": "± 36598",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1303381,
            "range": "± 34261",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2139050,
            "range": "± 32871",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1108765,
            "range": "± 16911",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1407050,
            "range": "± 80774",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3e8e326a246f20cde84b31453ee42d3f3a529860",
          "message": "docs: dissolve decisions.md into module docs and ARCHITECTURE (#181)",
          "timestamp": "2026-10-15T09:50:52+08:00",
          "tree_id": "477544e305b62b88a8ac01aee1730e6deb920616",
          "url": "https://github.com/henry40408/lur/commit/3e8e326a246f20cde84b31453ee42d3f3a529860"
        },
        "date": 1792029257489,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 299394,
            "range": "± 3013",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4295,
            "range": "± 150",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 417512,
            "range": "± 52691",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 16080276,
            "range": "± 291678",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2573996,
            "range": "± 12926",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1502992,
            "range": "± 18372",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1645423,
            "range": "± 39681",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2183361,
            "range": "± 32459",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1096048,
            "range": "± 8960",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1185977,
            "range": "± 38991",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7254c0dd6d154a9de4513355ff517f3de5f3e413",
          "message": "chore(deny): temporarily ignore RUSTSEC-2026-0373 (ammonia) (#186)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-18T13:24:44+08:00",
          "tree_id": "a3a848c153edd344d2402a8c93d3f5da98039b69",
          "url": "https://github.com/henry40408/lur/commit/7254c0dd6d154a9de4513355ff517f3de5f3e413"
        },
        "date": 1792301309642,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 411336,
            "range": "± 3859",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 6088,
            "range": "± 29",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 185928,
            "range": "± 3136",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 20483570,
            "range": "± 183608",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3566989,
            "range": "± 16715",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1901243,
            "range": "± 25700",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1965986,
            "range": "± 15141",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2231977,
            "range": "± 45277",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1322788,
            "range": "± 23810",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1429133,
            "range": "± 21288",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8bd883edaf953ede8e9c5a0314ba7bfa2f17319e",
          "message": "chore(deps): bump the cargo group across 1 directory with 5 updates (#187)\n\nBumps the cargo group with 5 updates in the / directory:\n\n| Package | From | To |\n| --- | --- | --- |\n| [hyper](https://github.com/hyperium/hyper) | `1.11.1` | `1.12.0` |\n| [serde_json](https://github.com/serde-rs/json) | `1.0.151` | `1.0.152` |\n| [tokio-util](https://github.com/tokio-rs/tokio) | `0.7.19` | `0.7.20` |\n| [toml](https://github.com/toml-rs/toml) | `1.1.6+spec-1.1.0` | `1.1.8+spec-1.1.0` |\n| [rustix](https://github.com/bytecodealliance/rustix) | `1.1.4` | `1.1.5` |\n\n\n\nUpdates `hyper` from 1.11.1 to 1.12.0\n- [Release notes](https://github.com/hyperium/hyper/releases)\n- [Changelog](https://github.com/hyperium/hyper/blob/master/CHANGELOG.md)\n- [Commits](https://github.com/hyperium/hyper/compare/v1.11.1...v1.12.0)\n\nUpdates `serde_json` from 1.0.151 to 1.0.152\n- [Release notes](https://github.com/serde-rs/json/releases)\n- [Commits](https://github.com/serde-rs/json/compare/v1.0.151...v1.0.152)\n\nUpdates `tokio-util` from 0.7.19 to 0.7.20\n- [Release notes](https://github.com/tokio-rs/tokio/releases)\n- [Commits](https://github.com/tokio-rs/tokio/compare/tokio-util-0.7.19...tokio-util-0.7.20)\n\nUpdates `toml` from 1.1.6+spec-1.1.0 to 1.1.8+spec-1.1.0\n- [Commits](https://github.com/toml-rs/toml/compare/toml-v1.1.6...toml-v1.1.8)\n\nUpdates `rustix` from 1.1.4 to 1.1.5\n- [Release notes](https://github.com/bytecodealliance/rustix/releases)\n- [Changelog](https://github.com/bytecodealliance/rustix/blob/main/CHANGES.md)\n- [Commits](https://github.com/bytecodealliance/rustix/compare/v1.1.4...v1.1.5)\n\n---\nupdated-dependencies:\n- dependency-name: hyper\n  dependency-version: 1.12.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: cargo\n- dependency-name: serde_json\n  dependency-version: 1.0.152\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n- dependency-name: tokio-util\n  dependency-version: 0.7.20\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n- dependency-name: toml\n  dependency-version: 1.1.8+spec-1.1.0\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n- dependency-name: rustix\n  dependency-version: 1.1.5\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-10-18T13:38:14+08:00",
          "tree_id": "d5f6b5ada2daf7cfa68fda6b0c50b54c20a41389",
          "url": "https://github.com/henry40408/lur/commit/8bd883edaf953ede8e9c5a0314ba7bfa2f17319e"
        },
        "date": 1792302123439,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 182723,
            "range": "± 6490",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3249,
            "range": "± 51",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 262787,
            "range": "± 12361",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 13883009,
            "range": "± 240427",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2128738,
            "range": "± 145204",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1274111,
            "range": "± 29742",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1344224,
            "range": "± 54416",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2137299,
            "range": "± 32636",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1080470,
            "range": "± 41961",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1380464,
            "range": "± 76678",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d0c1caf1bd0bda31cd1e56ed4f736ed587dfb12e",
          "message": "chore(deps): upgrade ammonia to 4.2.3 and drop RUSTSEC-2021-0157/0158 ignores (#188)\n\nCloses #171, closes #174.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-19T15:16:48+08:00",
          "tree_id": "8d2d8c3d7b91cc50dae9b7157e208a509a9399d3",
          "url": "https://github.com/henry40408/lur/commit/d0c1caf1bd0bda31cd1e56ed4f736ed587dfb12e"
        },
        "date": 1792394417699,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 192142,
            "range": "± 5499",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3436,
            "range": "± 43",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 280531,
            "range": "± 10226",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 14957501,
            "range": "± 843657",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2272497,
            "range": "± 151238",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1360710,
            "range": "± 19365",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1385086,
            "range": "± 47400",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2139156,
            "range": "± 35662",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1136983,
            "range": "± 43340",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1445933,
            "range": "± 13910",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6a7edf97646e0c13394ee25d6a475032361b686c",
          "message": "fix: bump rustls-webpki, webpki-roots and webpki-root-certs for emSign distrust (#189)\n\nrustls-webpki 0.103.16 rejects chains through the compromised eMudhra\nintermediates (RUSTSEC-2026-0382); webpki-roots and webpki-root-certs\n1.0.10 drop the emSign ECC Root CA - G3 anchor (RUSTSEC-2026-0381/0383).\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-21T09:45:09+08:00",
          "tree_id": "a98c25f600c08cd5c9518315b241d823b6eac284",
          "url": "https://github.com/henry40408/lur/commit/6a7edf97646e0c13394ee25d6a475032361b686c"
        },
        "date": 1792547345222,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 398182,
            "range": "± 12964",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 6054,
            "range": "± 42",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 184487,
            "range": "± 967",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 20231275,
            "range": "± 227125",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3525169,
            "range": "± 39527",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1848697,
            "range": "± 41358",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1986342,
            "range": "± 33168",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2210223,
            "range": "± 43027",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1252689,
            "range": "± 14298",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1374371,
            "range": "± 16827",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "919a8e4eb97220731e41e4ae10153c2d9c75bd1f",
          "message": "chore(deps): upgrade rustls to 0.23.46 and drop RUSTSEC-2026-0346..0349 ignores (#190)\n\nCloses #177\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-22T01:11:21+08:00",
          "tree_id": "60711e54e2c90f69371c7e7cb1f106b90b9c51d1",
          "url": "https://github.com/henry40408/lur/commit/919a8e4eb97220731e41e4ae10153c2d9c75bd1f"
        },
        "date": 1792602915270,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 408972,
            "range": "± 4424",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 6046,
            "range": "± 42",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 184233,
            "range": "± 747",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 19801726,
            "range": "± 478180",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3513350,
            "range": "± 15025",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1872525,
            "range": "± 15716",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1981387,
            "range": "± 10980",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2193077,
            "range": "± 51276",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1318953,
            "range": "± 25203",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1408812,
            "range": "± 26890",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d8fdbd05001d1b6b9304e24f5cfab73fea8a43af",
          "message": "refactor(docs): pass compose_prefix inputs as a PrefixSpec struct (#191)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T09:29:24+08:00",
          "tree_id": "616e6e3595ef8ae349fce30e9175e546698c123c",
          "url": "https://github.com/henry40408/lur/commit/d8fdbd05001d1b6b9304e24f5cfab73fea8a43af"
        },
        "date": 1792719188487,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 409456,
            "range": "± 9330",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5951,
            "range": "± 33",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 189176,
            "range": "± 1041",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 20912326,
            "range": "± 374451",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3483038,
            "range": "± 28898",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1905195,
            "range": "± 21216",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1983061,
            "range": "± 13366",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2160161,
            "range": "± 67124",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1319785,
            "range": "± 19980",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1411676,
            "range": "± 17896",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f6f898bb97fccc46819061985a8c6002b3bd5d9e",
          "message": "refactor(serve): split build_req into per-field helpers (#192)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T09:40:39+08:00",
          "tree_id": "050a1f48bec916d65d96b1b44f56cd8b182df226",
          "url": "https://github.com/henry40408/lur/commit/f6f898bb97fccc46819061985a8c6002b3bd5d9e"
        },
        "date": 1792719872682,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 394544,
            "range": "± 2229",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 6071,
            "range": "± 79",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 185735,
            "range": "± 941",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 19752322,
            "range": "± 161129",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3604953,
            "range": "± 29113",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1875459,
            "range": "± 39773",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1982297,
            "range": "± 25255",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2248087,
            "range": "± 43770",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1382939,
            "range": "± 18204",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1413924,
            "range": "± 38515",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "25e347c6dcd647181e9d2e6395c4a61b01aac8df",
          "message": "refactor(docs): move markdown renderer state into a Renderer struct (#193)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T09:53:40+08:00",
          "tree_id": "9161c2e8e5725fdd27771ca080e7a47a76fdcdb9",
          "url": "https://github.com/henry40408/lur/commit/25e347c6dcd647181e9d2e6395c4a61b01aac8df"
        },
        "date": 1792720650084,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 395012,
            "range": "± 8481",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 6007,
            "range": "± 37",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 185364,
            "range": "± 1059",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 21083705,
            "range": "± 334368",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3522032,
            "range": "± 18536",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1903224,
            "range": "± 50393",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1981125,
            "range": "± 34419",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2201152,
            "range": "± 47488",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1312841,
            "range": "± 19057",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1427506,
            "range": "± 47203",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c2ac1c772807e43f71237400022f5f2127d12f16",
          "message": "refactor(serve): split capabilities::serve::install into per-function builders (#199)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T11:02:33+08:00",
          "tree_id": "450ea1a0417d074c2871b67ed021225ae73c5d1c",
          "url": "https://github.com/henry40408/lur/commit/c2ac1c772807e43f71237400022f5f2127d12f16"
        },
        "date": 1792724864566,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 398404,
            "range": "± 4374",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5989,
            "range": "± 41",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 188457,
            "range": "± 3537",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 20089741,
            "range": "± 304542",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3541895,
            "range": "± 17652",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1880367,
            "range": "± 21029",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2005436,
            "range": "± 12072",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2222983,
            "range": "± 42700",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1392985,
            "range": "± 39017",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1410840,
            "range": "± 37642",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "32ce11ab94fd453b02ebb708315061c2312fcef1",
          "message": "refactor(validate): pass check inputs as parameter objects (#201)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T11:16:59+08:00",
          "tree_id": "2e37216a74c952c251a9aabc802772cdff924a6c",
          "url": "https://github.com/henry40408/lur/commit/32ce11ab94fd453b02ebb708315061c2312fcef1"
        },
        "date": 1792725742170,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 394936,
            "range": "± 17969",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 6015,
            "range": "± 36",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 191128,
            "range": "± 679",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 20139598,
            "range": "± 306549",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3549227,
            "range": "± 21829",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1878489,
            "range": "± 14922",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2007997,
            "range": "± 16147",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2247119,
            "range": "± 51058",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1395872,
            "range": "± 19824",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1373800,
            "range": "± 9188",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9773a6d0aabca859a47fadbd4cba81aece5f7df8",
          "message": "refactor(state): pass put and load inputs as parameter objects (#202)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T11:23:36+08:00",
          "tree_id": "e9394e741d6526538d49e363b356aa4b15c7a7af",
          "url": "https://github.com/henry40408/lur/commit/9773a6d0aabca859a47fadbd4cba81aece5f7df8"
        },
        "date": 1792726003932,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 175210,
            "range": "± 1178",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3164,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 256097,
            "range": "± 5093",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 13310619,
            "range": "± 119399",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2034110,
            "range": "± 22879",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1205018,
            "range": "± 10179",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1240329,
            "range": "± 13367",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2112979,
            "range": "± 32225",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1039086,
            "range": "± 17246",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1329366,
            "range": "± 9450",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "724b19f364bd81454fe303805e4a99ad86becf26",
          "message": "refactor(http): pass install and do_request inputs as parameter objects (#203)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T11:30:48+08:00",
          "tree_id": "1cb80bb3f7cf50f7ae718bd4a12af349caa8f3c8",
          "url": "https://github.com/henry40408/lur/commit/724b19f364bd81454fe303805e4a99ad86becf26"
        },
        "date": 1792726465633,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 211683,
            "range": "± 2327",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3697,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 301827,
            "range": "± 7283",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 15523039,
            "range": "± 117310",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2421436,
            "range": "± 17144",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1422371,
            "range": "± 16208",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1454719,
            "range": "± 13970",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2169073,
            "range": "± 30648",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1227330,
            "range": "± 13710",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1560376,
            "range": "± 65189",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7244a5ee1bbbe80b3cf599a1db5a6afc7a9d4c2f",
          "message": "refactor(serve): pass abort_table and call_handler inputs as parameter objects (#204)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T11:37:07+08:00",
          "tree_id": "dc6e26ab2653a53bd9fe5793dd37840212c0f9e1",
          "url": "https://github.com/henry40408/lur/commit/7244a5ee1bbbe80b3cf599a1db5a6afc7a9d4c2f"
        },
        "date": 1792726856723,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 412873,
            "range": "± 7082",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5958,
            "range": "± 57",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 183843,
            "range": "± 2645",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 20534562,
            "range": "± 255118",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3579969,
            "range": "± 40135",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1908266,
            "range": "± 18686",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2113644,
            "range": "± 65513",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2242590,
            "range": "± 50188",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1288923,
            "range": "± 38510",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1370444,
            "range": "± 27333",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4d3ea63a9443cd3385c04a8a62aafc076df492af",
          "message": "refactor(docs): pass render_table layout as a TableLayout struct (#205)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T11:42:30+08:00",
          "tree_id": "27aa4d5af618208efc5ec17b4dae64ca1ebc202a",
          "url": "https://github.com/henry40408/lur/commit/4d3ea63a9443cd3385c04a8a62aafc076df492af"
        },
        "date": 1792727182076,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 398786,
            "range": "± 4425",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 6099,
            "range": "± 159",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 183351,
            "range": "± 6118",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 20483670,
            "range": "± 298131",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3574770,
            "range": "± 36080",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1856095,
            "range": "± 20259",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1984746,
            "range": "± 75806",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2203486,
            "range": "± 37402",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1350372,
            "range": "± 9264",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1418192,
            "range": "± 14638",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3747064524ffa1d806c91e174c7138382f88cfea",
          "message": "refactor(argcheck): pass argument identity to arg as an ArgSpec (#206)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T12:02:41+08:00",
          "tree_id": "66667970dc05a942ea450b71ecee21f6b50bdf1d",
          "url": "https://github.com/henry40408/lur/commit/3747064524ffa1d806c91e174c7138382f88cfea"
        },
        "date": 1792728403040,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 395740,
            "range": "± 12690",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 6162,
            "range": "± 42",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 187490,
            "range": "± 1697",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 19974984,
            "range": "± 390387",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3490595,
            "range": "± 43543",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1910621,
            "range": "± 44409",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1997526,
            "range": "± 56435",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2212870,
            "range": "± 47279",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1277579,
            "range": "± 13141",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1367890,
            "range": "± 20633",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "502563d288bdf1843d90e8d1aada6e8bc0ec431d",
          "message": "refactor(serve): split valid_body_fn and valid_fn into helpers (#207)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T12:45:18+08:00",
          "tree_id": "5424b8426796318d81d4f33986e454b936ee24df",
          "url": "https://github.com/henry40408/lur/commit/502563d288bdf1843d90e8d1aada6e8bc0ec431d"
        },
        "date": 1792730909384,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 176430,
            "range": "± 10790",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3156,
            "range": "± 42",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 255584,
            "range": "± 5329",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 13222876,
            "range": "± 103650",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2080920,
            "range": "± 75713",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1204098,
            "range": "± 14828",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1250100,
            "range": "± 23641",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2118278,
            "range": "± 28182",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1035571,
            "range": "± 8891",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1325127,
            "range": "± 14948",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9b2600fe3423d81c2b7b981bf3e5db3ff92979d4",
          "message": "refactor(validate): split check into per-node helpers (#208)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T12:51:48+08:00",
          "tree_id": "db10f1c642ac45e1da83aea732be1da8f79045b6",
          "url": "https://github.com/henry40408/lur/commit/9b2600fe3423d81c2b7b981bf3e5db3ff92979d4"
        },
        "date": 1792731337618,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 397507,
            "range": "± 4415",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 6204,
            "range": "± 210",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 187187,
            "range": "± 15215",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 20150057,
            "range": "± 157803",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3467765,
            "range": "± 109196",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1903220,
            "range": "± 169082",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1999919,
            "range": "± 9165",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2167761,
            "range": "± 73330",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1297683,
            "range": "± 61930",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1425168,
            "range": "± 35570",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9c0727d21ecd0486c82511a041a98804052582b0",
          "message": "refactor(state): split Inner::put into helpers (#209)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T12:58:30+08:00",
          "tree_id": "8c478afa6715fa20afbe0e51e5e57edc8404953c",
          "url": "https://github.com/henry40408/lur/commit/9c0727d21ecd0486c82511a041a98804052582b0"
        },
        "date": 1792731729165,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 290068,
            "range": "± 8519",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4282,
            "range": "± 142",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 373458,
            "range": "± 13468",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 18249009,
            "range": "± 282193",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2815929,
            "range": "± 44879",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1669598,
            "range": "± 24170",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1693735,
            "range": "± 31749",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2107781,
            "range": "± 32813",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1469287,
            "range": "± 17953",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1854162,
            "range": "± 17357",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "75b7fb33c292c586ecd24e2840ae8f842f01963d",
          "message": "refactor(serve): split run_with_shutdown into helpers (#210)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T13:04:32+08:00",
          "tree_id": "9aa7c376a0a12e95cd833e400619a4202585434e",
          "url": "https://github.com/henry40408/lur/commit/75b7fb33c292c586ecd24e2840ae8f842f01963d"
        },
        "date": 1792732111871,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 353205,
            "range": "± 4322",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5592,
            "range": "± 45",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 391477,
            "range": "± 2316",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 21825917,
            "range": "± 368867",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3384180,
            "range": "± 11701",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1931873,
            "range": "± 30945",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2158496,
            "range": "± 27120",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2166439,
            "range": "± 34859",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1686472,
            "range": "± 29721",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1962658,
            "range": "± 21036",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "69f630495402b63fc48f48dadbc7f6f055eae5da",
          "message": "refactor(cookie): split install_serialize into helpers (#211)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T13:26:26+08:00",
          "tree_id": "2a62ee8e12a4f9880f51c0458c69457605bc1ced",
          "url": "https://github.com/henry40408/lur/commit/69f630495402b63fc48f48dadbc7f6f055eae5da"
        },
        "date": 1792733424286,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 408480,
            "range": "± 3764",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5921,
            "range": "± 36",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 183399,
            "range": "± 867",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 20350876,
            "range": "± 125463",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3657806,
            "range": "± 15429",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1899613,
            "range": "± 43147",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2020967,
            "range": "± 10974",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2244800,
            "range": "± 36499",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1309716,
            "range": "± 24194",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1411984,
            "range": "± 16989",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f5d30da3f00d838852e4bc752b6245f57a446e9f",
          "message": "refactor(crypto): replace three hmac closures with a generic hmac_fn (#212)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T13:32:33+08:00",
          "tree_id": "c83a5e874ba5221de09914af68409a0451753442",
          "url": "https://github.com/henry40408/lur/commit/f5d30da3f00d838852e4bc752b6245f57a446e9f"
        },
        "date": 1792733778033,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 279844,
            "range": "± 2975",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4342,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 146596,
            "range": "± 519",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 15590787,
            "range": "± 80362",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2622185,
            "range": "± 41827",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1429724,
            "range": "± 67860",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1564754,
            "range": "± 18654",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2185721,
            "range": "± 35336",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1075883,
            "range": "± 12937",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1202539,
            "range": "± 13087",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c7542e8581abe29daf720af58f16aebe76f0df59",
          "message": "refactor(http): split install into Shared and per-function builders (#213)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T13:38:36+08:00",
          "tree_id": "634ada0c241c8149e4e28413dc235bf29f03096f",
          "url": "https://github.com/henry40408/lur/commit/c7542e8581abe29daf720af58f16aebe76f0df59"
        },
        "date": 1792734161448,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 366734,
            "range": "± 3011",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5584,
            "range": "± 25",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 189113,
            "range": "± 5359",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 19347160,
            "range": "± 157561",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3300922,
            "range": "± 17402",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1889490,
            "range": "± 15373",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2026993,
            "range": "± 9285",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2218411,
            "range": "± 40394",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1387145,
            "range": "± 9474",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1533788,
            "range": "± 23215",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "29690add4b5937fd343c974ec321f2856cd308af",
          "message": "refactor(html): move text, attr and attrs out of add_methods (#214)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T13:44:50+08:00",
          "tree_id": "31222cb8a098dbf2fa2886a07a582eeb7739a617",
          "url": "https://github.com/henry40408/lur/commit/29690add4b5937fd343c974ec321f2856cd308af"
        },
        "date": 1792734527357,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 308268,
            "range": "± 8216",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4590,
            "range": "± 101",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 390564,
            "range": "± 8134",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 19232154,
            "range": "± 546849",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3052089,
            "range": "± 73391",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1799863,
            "range": "± 50683",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1809558,
            "range": "± 50938",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2118723,
            "range": "± 29556",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1521440,
            "range": "± 22535",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1932334,
            "range": "± 33654",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ac0c71e63863c14c209e055bc8055bc169846b9d",
          "message": "refactor(validate): shorten check and check_object with helpers (#215)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T14:08:09+08:00",
          "tree_id": "39b47a27cbe9a60bb6a9c27bd04a403c0e3b7087",
          "url": "https://github.com/henry40408/lur/commit/ac0c71e63863c14c209e055bc8055bc169846b9d"
        },
        "date": 1792735911833,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 281953,
            "range": "± 3845",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4354,
            "range": "± 202",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 145660,
            "range": "± 320",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 16170592,
            "range": "± 292052",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2788666,
            "range": "± 29799",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1542874,
            "range": "± 18211",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1684561,
            "range": "± 16001",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2188397,
            "range": "± 38114",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1056346,
            "range": "± 16505",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1210306,
            "range": "± 12329",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "edfe169dbfc92c960f3bc5242a7fa4c9e3197aa4",
          "message": "refactor(docs): split highlight_lua and render_table into helpers (#216)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T14:16:35+08:00",
          "tree_id": "91720e12e7558bf88f8522fa22ca1a240eef4a25",
          "url": "https://github.com/henry40408/lur/commit/edfe169dbfc92c960f3bc5242a7fa4c9e3197aa4"
        },
        "date": 1792736404925,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 183973,
            "range": "± 14046",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3308,
            "range": "± 58",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 265053,
            "range": "± 14085",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 13997896,
            "range": "± 1391157",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2089889,
            "range": "± 119889",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1253067,
            "range": "± 59134",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1269683,
            "range": "± 130539",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2157163,
            "range": "± 33650",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1086008,
            "range": "± 49803",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1340105,
            "range": "± 62459",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d90db7b7cd67bccb508ad2de1f1b5fc502ec4fb1",
          "message": "refactor(serve): split load and call_handler into helpers (#217)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T14:22:38+08:00",
          "tree_id": "510fd3ebc9ee7bd4f905e04d3eec1510fea0928e",
          "url": "https://github.com/henry40408/lur/commit/d90db7b7cd67bccb508ad2de1f1b5fc502ec4fb1"
        },
        "date": 1792736791253,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 399650,
            "range": "± 2513",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 6259,
            "range": "± 103",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 182731,
            "range": "± 3258",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 19748110,
            "range": "± 205561",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3552074,
            "range": "± 23030",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1904438,
            "range": "± 20216",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2016888,
            "range": "± 11465",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2211475,
            "range": "± 63634",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1327010,
            "range": "± 9122",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1425361,
            "range": "± 16623",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2844dec4cf1eb65aa892cf4ff9541467620a81ec",
          "message": "refactor(sqlite): split kv_cas and kv_update into helpers (#218)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T14:48:26+08:00",
          "tree_id": "d42f9fe8cf6fadd1bde98b293efc24da9fd9aff7",
          "url": "https://github.com/henry40408/lur/commit/2844dec4cf1eb65aa892cf4ff9541467620a81ec"
        },
        "date": 1792738339125,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 282489,
            "range": "± 16040",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4378,
            "range": "± 151",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 147534,
            "range": "± 1877",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 15597257,
            "range": "± 84212",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2555181,
            "range": "± 45849",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1419080,
            "range": "± 20672",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1598377,
            "range": "± 9000",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2186530,
            "range": "± 33875",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1128471,
            "range": "± 30929",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1258861,
            "range": "± 34227",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "64720c7fee48c720f4453742085a97785f72c8a3",
          "message": "refactor(postgres): split kv_update into helpers (#219)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T15:06:02+08:00",
          "tree_id": "61b99273d175824b77a477ae8b03c4c00970d0d7",
          "url": "https://github.com/henry40408/lur/commit/64720c7fee48c720f4453742085a97785f72c8a3"
        },
        "date": 1792739557490,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 414809,
            "range": "± 3027",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 6004,
            "range": "± 58",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 184095,
            "range": "± 1553",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 21656525,
            "range": "± 270428",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3504087,
            "range": "± 40955",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1918344,
            "range": "± 48322",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2015332,
            "range": "± 47396",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2182646,
            "range": "± 48428",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1283462,
            "range": "± 29810",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1370119,
            "range": "± 47153",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a1a44c077e59784dd74762352397a947c2409c9d",
          "message": "refactor(diagnostics): split caret padding and traceback out of render (#220)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T15:17:57+08:00",
          "tree_id": "9ea06c8e598edee72afff372a21f8c87d204c30a",
          "url": "https://github.com/henry40408/lur/commit/a1a44c077e59784dd74762352397a947c2409c9d"
        },
        "date": 1792740251741,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 389628,
            "range": "± 7584",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5943,
            "range": "± 39",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 185929,
            "range": "± 717",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 20609073,
            "range": "± 274711",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3313893,
            "range": "± 24848",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1837296,
            "range": "± 20535",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2042281,
            "range": "± 20290",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2188642,
            "range": "± 39009",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1301576,
            "range": "± 11493",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1434573,
            "range": "± 17050",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "fb8ad8ffe0d1ef65f1629501c77e3f6401357b5c",
          "message": "refactor(state): split load into loader call, publish and failure helpers (#221)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T15:29:00+08:00",
          "tree_id": "9de8cd77af25cae5beb1434c1fbc458829bec7f9",
          "url": "https://github.com/henry40408/lur/commit/fb8ad8ffe0d1ef65f1629501c77e3f6401357b5c"
        },
        "date": 1792740747339,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 179876,
            "range": "± 14542",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3199,
            "range": "± 89",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 258370,
            "range": "± 9699",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 14027349,
            "range": "± 430811",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2119998,
            "range": "± 103214",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1296784,
            "range": "± 193318",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1320755,
            "range": "± 44717",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2138205,
            "range": "± 37135",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1091631,
            "range": "± 48134",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1350349,
            "range": "± 104126",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bc583225a1ba326ea53cca8f0a902e200ffffd46",
          "message": "refactor(io): split install_stdin into read and lines builders (#222)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T15:42:25+08:00",
          "tree_id": "ac99882d9b2c105142beac5d9951346d0beb412e",
          "url": "https://github.com/henry40408/lur/commit/bc583225a1ba326ea53cca8f0a902e200ffffd46"
        },
        "date": 1792741584478,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 352994,
            "range": "± 2204",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5672,
            "range": "± 97",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 392420,
            "range": "± 21167",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 21748913,
            "range": "± 107892",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3387931,
            "range": "± 60647",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1935396,
            "range": "± 33254",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2122737,
            "range": "± 24321",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2192669,
            "range": "± 47675",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1658952,
            "range": "± 39126",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1967289,
            "range": "± 9533",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0dcb8f4d9135c063a112110d7662532e5a360b3b",
          "message": "refactor(feed): split read_item into category and enclosure readers (#223)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T15:50:22+08:00",
          "tree_id": "e6650c4bdf27e5391edf68617e2c3b7e2ce37477",
          "url": "https://github.com/henry40408/lur/commit/0dcb8f4d9135c063a112110d7662532e5a360b3b"
        },
        "date": 1792742058336,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 361685,
            "range": "± 12880",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5485,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 189802,
            "range": "± 2748",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 19954382,
            "range": "± 155357",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3283895,
            "range": "± 35362",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1885479,
            "range": "± 21526",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2117186,
            "range": "± 19046",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2216114,
            "range": "± 41991",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1490681,
            "range": "± 18174",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1605535,
            "range": "± 21498",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6aeeae26eb0ecf9a45a1fe29922fb9be96cb9386",
          "message": "refactor(async): split map_fn into argument check and run helpers (#224)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T15:58:03+08:00",
          "tree_id": "22b464b6d1ee7f74280c6243eab2c7a4b59dc0d1",
          "url": "https://github.com/henry40408/lur/commit/6aeeae26eb0ecf9a45a1fe29922fb9be96cb9386"
        },
        "date": 1792742505609,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 235004,
            "range": "± 8762",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3687,
            "range": "± 57",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 304865,
            "range": "± 7312",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 15523600,
            "range": "± 486422",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2358971,
            "range": "± 98976",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1350330,
            "range": "± 43120",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1393794,
            "range": "± 28714",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2109573,
            "range": "± 38708",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1238233,
            "range": "± 61444",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1544549,
            "range": "± 64836",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "137a7ac306ade0a3b55a4ada4b67c20bfc9f6a8b",
          "message": "chore(deps): ignore RUSTSEC-2026-0385 until ctutils cooldown ends (#232)\n\nTracked in #231.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T19:58:36+08:00",
          "tree_id": "2295ac34f9231806be227e652126d341246f2dce",
          "url": "https://github.com/henry40408/lur/commit/137a7ac306ade0a3b55a4ada4b67c20bfc9f6a8b"
        },
        "date": 1792756933493,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 285837,
            "range": "± 3230",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4267,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 146553,
            "range": "± 1771",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 15594272,
            "range": "± 120188",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2617116,
            "range": "± 20883",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1453519,
            "range": "± 30334",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1556349,
            "range": "± 18264",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2182060,
            "range": "± 41172",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1150932,
            "range": "± 26406",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1188238,
            "range": "± 17532",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "771fe7aa1074c34d18a8d55f5e956474e9872ec8",
          "message": "refactor(state): split resume into helpers (#230)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T20:07:18+08:00",
          "tree_id": "33874bdc40b7905655a7991bcb77a3c1f83abea4",
          "url": "https://github.com/henry40408/lur/commit/771fe7aa1074c34d18a8d55f5e956474e9872ec8"
        },
        "date": 1792757534839,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 359348,
            "range": "± 21340",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5731,
            "range": "± 40",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 390895,
            "range": "± 1074",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 22023610,
            "range": "± 190563",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3460487,
            "range": "± 38338",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1962749,
            "range": "± 132045",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2224676,
            "range": "± 7501",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2174722,
            "range": "± 57040",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1657467,
            "range": "± 30259",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1981848,
            "range": "± 27868",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2e69a0f49ab7d8b115328b9ab6e703f20fc1a07a",
          "message": "refactor(validate): split check_int into parse and bounds helpers (#237)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T20:45:17+08:00",
          "tree_id": "b3bcd09bf2dea79f4095559a7f940a0d4a01953a",
          "url": "https://github.com/henry40408/lur/commit/2e69a0f49ab7d8b115328b9ab6e703f20fc1a07a"
        },
        "date": 1792759843251,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 408850,
            "range": "± 2579",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5948,
            "range": "± 63",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 185833,
            "range": "± 3421",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 20989522,
            "range": "± 130408",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3368559,
            "range": "± 20920",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1872693,
            "range": "± 68235",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2037493,
            "range": "± 92558",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2205817,
            "range": "± 53407",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1352859,
            "range": "± 15178",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1462100,
            "range": "± 29057",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d2f6a2f5329554c3bae093778abd31150637c96e",
          "message": "refactor(storage): share the kv_incr result mapping between backends (#242)\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-23T21:10:29+08:00",
          "tree_id": "a31b1b76db6c3199cd4f6f75a751a4513f22333b",
          "url": "https://github.com/henry40408/lur/commit/d2f6a2f5329554c3bae093778abd31150637c96e"
        },
        "date": 1792761303125,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 178669,
            "range": "± 10657",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3351,
            "range": "± 91",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 265837,
            "range": "± 22014",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 13989722,
            "range": "± 479276",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2075157,
            "range": "± 37927",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1255650,
            "range": "± 62216",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1303899,
            "range": "± 28827",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2157405,
            "range": "± 41777",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1105258,
            "range": "± 74707",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1422790,
            "range": "± 16953",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5df4dc6fc2c455693a09520a14cd4108c05264b9",
          "message": "chore(deps): bump rust-toolchain from 1.99.0 to 1.99.1 (#182)\n\nBumps [rust-toolchain](https://github.com/rust-lang/rust) from 1.99.0 to 1.99.1.\n- [Release notes](https://github.com/rust-lang/rust/releases)\n- [Changelog](https://github.com/rust-lang/rust/blob/main/RELEASES.md)\n- [Commits](https://github.com/rust-lang/rust/compare/1.99.0...1.99.1)\n\n---\nupdated-dependencies:\n- dependency-name: rust-toolchain\n  dependency-version: 1.99.1\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>\nCo-authored-by: Heng-Yi Wu <2316687+henry40408@users.noreply.github.com>",
          "timestamp": "2026-10-23T21:36:29+08:00",
          "tree_id": "27f511ed517dadeb58fdd393f9c21ef77a806127",
          "url": "https://github.com/henry40408/lur/commit/5df4dc6fc2c455693a09520a14cd4108c05264b9"
        },
        "date": 1792762921705,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 286552,
            "range": "± 11388",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4305,
            "range": "± 145",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 146306,
            "range": "± 1083",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 15795676,
            "range": "± 503006",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2626120,
            "range": "± 8983",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1442179,
            "range": "± 18366",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1563837,
            "range": "± 16893",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2194525,
            "range": "± 43029",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1089518,
            "range": "± 21197",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1174826,
            "range": "± 23824",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a00f2079a87d8a9ab3f0ef96bf11390992486377",
          "message": "chore(deps): bump the cargo group with 4 updates (#244)\n\nBumps the cargo group with 4 updates: [ammonia](https://github.com/rust-ammonia/ammonia), [serde_json](https://github.com/serde-rs/json), [sha2](https://github.com/RustCrypto/hashes) and [tokio](https://github.com/tokio-rs/tokio).\n\n\nUpdates `ammonia` from 4.2.3 to 4.2.4\n- [Release notes](https://github.com/rust-ammonia/ammonia/releases)\n- [Changelog](https://github.com/rust-ammonia/ammonia/blob/master/CHANGELOG.md)\n- [Commits](https://github.com/rust-ammonia/ammonia/compare/v4.2.3...v4.2.4)\n\nUpdates `serde_json` from 1.0.152 to 1.0.154\n- [Release notes](https://github.com/serde-rs/json/releases)\n- [Commits](https://github.com/serde-rs/json/compare/v1.0.152...v1.0.154)\n\nUpdates `sha2` from 0.11.0 to 0.11.1\n- [Commits](https://github.com/RustCrypto/hashes/compare/sha2-v0.11.0...sha2-v0.11.1)\n\nUpdates `tokio` from 1.53.2 to 1.53.3\n- [Release notes](https://github.com/tokio-rs/tokio/releases)\n- [Commits](https://github.com/tokio-rs/tokio/compare/tokio-1.53.2...tokio-1.53.3)\n\n---\nupdated-dependencies:\n- dependency-name: ammonia\n  dependency-version: 4.2.4\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n- dependency-name: serde_json\n  dependency-version: 1.0.154\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n- dependency-name: sha2\n  dependency-version: 0.11.1\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n- dependency-name: tokio\n  dependency-version: 1.53.3\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-10-26T16:09:17+08:00",
          "tree_id": "7e88c9ba3f37f63740b744f5fb70edeed6ade6bc",
          "url": "https://github.com/henry40408/lur/commit/a00f2079a87d8a9ab3f0ef96bf11390992486377"
        },
        "date": 1793002399491,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 395926,
            "range": "± 4733",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5973,
            "range": "± 46",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 183691,
            "range": "± 952",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 19852659,
            "range": "± 261941",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3605386,
            "range": "± 28093",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1914847,
            "range": "± 49612",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2049031,
            "range": "± 22833",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2202223,
            "range": "± 56572",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1346593,
            "range": "± 20913",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1381321,
            "range": "± 24535",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "513f4c4ed7117fb10ee0b9ae7996495fbe293489",
          "message": "chore(deps): upgrade ammonia to 4.2.4 and drop RUSTSEC-2026-0373 ignore (#245)\n\nCloses #185\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-26T16:18:50+08:00",
          "tree_id": "a05970dc0dcac5bddf5dad9a29adbb4a33f90e40",
          "url": "https://github.com/henry40408/lur/commit/513f4c4ed7117fb10ee0b9ae7996495fbe293489"
        },
        "date": 1793002964775,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 409251,
            "range": "± 6889",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5983,
            "range": "± 39",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 183378,
            "range": "± 1756",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 19825640,
            "range": "± 188170",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3406251,
            "range": "± 44872",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1856676,
            "range": "± 18866",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1984987,
            "range": "± 145231",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2205402,
            "range": "± 69390",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1311525,
            "range": "± 21654",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1442178,
            "range": "± 25024",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "0e9ae414ab4d7f60d196493989ce4d87ed27932b",
          "message": "chore(deps): bump taiki-e/install-action (#243)\n\nBumps the github-actions group with 1 update in the / directory: [taiki-e/install-action](https://github.com/taiki-e/install-action).\n\n\nUpdates `taiki-e/install-action` from 2.87.27 to 2.87.29\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/ab6895351a88b908e96a4697860d4ffea5e57dbe...8cca0918f8471c33515202b73f56ab27f2bed283)\n\n---\nupdated-dependencies:\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.87.29\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: github-actions\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-10-26T16:41:58+08:00",
          "tree_id": "86b55be1b9fe8d8a9f4fa15293d5af72022563b0",
          "url": "https://github.com/henry40408/lur/commit/0e9ae414ab4d7f60d196493989ce4d87ed27932b"
        },
        "date": 1793004343406,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 412793,
            "range": "± 7678",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5974,
            "range": "± 103",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 184524,
            "range": "± 1655",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 19551618,
            "range": "± 318562",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3556763,
            "range": "± 49891",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1938372,
            "range": "± 13225",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1993161,
            "range": "± 27623",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2205322,
            "range": "± 53431",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1295295,
            "range": "± 20085",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1472707,
            "range": "± 15648",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2fc736cf34056d82d70600a7fff24ac20bc113b5",
          "message": "chore(ci): align job names with shared naming convention (#246)\n\n* chore(ci): align job names with shared naming convention\n\nGive every job an explicit name, rename perf to bench and the docker\nimage job to build.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* chore(ci): trigger docker build on v* tags instead of releases\n\nReplace the release: published trigger with a push of v* tags, and\ndetect tag builds via github.ref so image tags and the version stamp\nstay the same.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* ci: add lint-workflow job\n\nRun actionlint on the workflows. Fix the shellcheck findings it reported\nin existing scripts (quote $GITHUB_OUTPUT and URLs, unused loop variable).\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-26T22:22:52+08:00",
          "tree_id": "8a23bc642bbdfdab6a60ff77198694511f312d59",
          "url": "https://github.com/henry40408/lur/commit/2fc736cf34056d82d70600a7fff24ac20bc113b5"
        },
        "date": 1793024942044,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 367524,
            "range": "± 7093",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5491,
            "range": "± 216",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 188143,
            "range": "± 741",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 19445216,
            "range": "± 136582",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3332118,
            "range": "± 39722",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1847150,
            "range": "± 55772",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1998815,
            "range": "± 8636",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2229443,
            "range": "± 36967",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1395924,
            "range": "± 12841",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1555932,
            "range": "± 12798",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9f04209297c9bf2b0ead28b01354a8dca6eb7652",
          "message": "refactor: cut capability boilerplate (#247)\n\n* refactor: cut capability boilerplate\n\nConvert mlua::Error into RunError::Init via From instead of ~130\nmap_err calls, share the lur.kv function scaffold in kv_fn, share the\nlur.state key argument check, and generate the Backend/Transaction\nforwarding methods with a macro.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n* chore(deps): upgrade pulldown-cmark to 0.13.5\n\nFixes RUSTSEC-2026-0414 (exponential event growth with ENABLE_WIKILINKS).\n0.13.5 was released 2026-10-21 19:45 UTC, past the 168h cooldown.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-29T16:38:31+08:00",
          "tree_id": "fa139e0005f9239bd718b7dc2aa1cab0d95bf198",
          "url": "https://github.com/henry40408/lur/commit/9f04209297c9bf2b0ead28b01354a8dca6eb7652"
        },
        "date": 1793263502283,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 396508,
            "range": "± 19889",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5967,
            "range": "± 69",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 184832,
            "range": "± 1580",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 21096565,
            "range": "± 726042",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3610819,
            "range": "± 48841",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1905548,
            "range": "± 34178",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2047159,
            "range": "± 23654",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2189771,
            "range": "± 36490",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1291651,
            "range": "± 18131",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1392328,
            "range": "± 22830",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bf0846eed4707f6f1b26a1e58aad3a0c46affbf7",
          "message": "chore(deps): upgrade ctutils to 0.4.7 and drop RUSTSEC-2026-0385 ignore (#248)\n\nCloses #231\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-10-31T10:39:35+08:00",
          "tree_id": "45c752d4bfa78519dfc5c9d740d743e05b0bcbae",
          "url": "https://github.com/henry40408/lur/commit/bf0846eed4707f6f1b26a1e58aad3a0c46affbf7"
        },
        "date": 1793414585318,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 186878,
            "range": "± 4385",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3237,
            "range": "± 329",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 271263,
            "range": "± 12332",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 14094590,
            "range": "± 849893",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2169186,
            "range": "± 37051",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1281490,
            "range": "± 26193",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1325283,
            "range": "± 53733",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2101030,
            "range": "± 32383",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1100400,
            "range": "± 67026",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1442594,
            "range": "± 52215",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "720d1dbe4c7cbbc4206abf991f2324f4b6fcd957",
          "message": "chore(deps): bump the github-actions group with 3 updates (#249)\n\nBumps the github-actions group with 3 updates: [Swatinem/rust-cache](https://github.com/swatinem/rust-cache), [taiki-e/install-action](https://github.com/taiki-e/install-action) and [docker/login-action](https://github.com/docker/login-action).\n\n\nUpdates `Swatinem/rust-cache` from 2.9.2 to 2.9.3\n- [Release notes](https://github.com/swatinem/rust-cache/releases)\n- [Changelog](https://github.com/Swatinem/rust-cache/blob/master/CHANGELOG.md)\n- [Commits](https://github.com/swatinem/rust-cache/compare/6323deb102c322ba6fcbdcafc7e3dddab59af2b6...d1527c8f67ef9af357290475d4af4b0fab8f12e0)\n\nUpdates `taiki-e/install-action` from 2.87.29 to 2.87.31\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/8cca0918f8471c33515202b73f56ab27f2bed283...1e29709c0ec63babbe8f266397a465f29a825f91)\n\nUpdates `docker/login-action` from 4.6.0 to 4.7.0\n- [Release notes](https://github.com/docker/login-action/releases)\n- [Commits](https://github.com/docker/login-action/compare/dbcb813823bdd20940b903addbd779551569679f...81c6f93d4bc991e510b342a00b419b3bb4efc5c6)\n\n---\nupdated-dependencies:\n- dependency-name: Swatinem/rust-cache\n  dependency-version: 2.9.3\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: github-actions\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.87.31\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: github-actions\n- dependency-name: docker/login-action\n  dependency-version: 4.7.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: github-actions\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-01T16:14:33+08:00",
          "tree_id": "61b3194de742508e1bedcb6633cb99272053f014",
          "url": "https://github.com/henry40408/lur/commit/720d1dbe4c7cbbc4206abf991f2324f4b6fcd957"
        },
        "date": 1793521137906,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 323467,
            "range": "± 6610",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4465,
            "range": "± 71",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 413564,
            "range": "± 20914",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 20474485,
            "range": "± 337002",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3145518,
            "range": "± 38805",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1880187,
            "range": "± 50122",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1893721,
            "range": "± 45126",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2118064,
            "range": "± 30614",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1608726,
            "range": "± 30275",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 2007130,
            "range": "± 49663",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "71506231320b7338b2ae436d39b71c743563e2c1",
          "message": "chore(deps): bump the cargo group with 4 updates (#252)\n\nBumps the cargo group with 4 updates: [encoding_rs](https://github.com/hsivonen/encoding_rs), [pulldown-cmark](https://github.com/raphlinus/pulldown-cmark), [unicode-width](https://github.com/unicode-rs/unicode-width) and [rustix](https://github.com/bytecodealliance/rustix).\n\n\nUpdates `encoding_rs` from 0.8.42 to 0.8.44\n- [Commits](https://github.com/hsivonen/encoding_rs/compare/v0.8.42...v0.8.44)\n\nUpdates `pulldown-cmark` from 0.13.5 to 0.13.6\n- [Release notes](https://github.com/raphlinus/pulldown-cmark/releases)\n- [Commits](https://github.com/raphlinus/pulldown-cmark/compare/v0.13.5...v0.13.6)\n\nUpdates `unicode-width` from 0.2.2 to 0.2.3\n- [Commits](https://github.com/unicode-rs/unicode-width/compare/v0.2.2...v0.2.3)\n\nUpdates `rustix` from 1.1.5 to 1.1.6\n- [Release notes](https://github.com/bytecodealliance/rustix/releases)\n- [Changelog](https://github.com/bytecodealliance/rustix/blob/main/CHANGES.md)\n- [Commits](https://github.com/bytecodealliance/rustix/compare/v1.1.5...v1.1.6)\n\n---\nupdated-dependencies:\n- dependency-name: encoding_rs\n  dependency-version: 0.8.44\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n- dependency-name: pulldown-cmark\n  dependency-version: 0.13.6\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n- dependency-name: unicode-width\n  dependency-version: 0.2.3\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n- dependency-name: rustix\n  dependency-version: 1.1.6\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-08T01:44:56+08:00",
          "tree_id": "bf218ffe77c575425ab65d9870634ab4f1a3e063",
          "url": "https://github.com/henry40408/lur/commit/71506231320b7338b2ae436d39b71c743563e2c1"
        },
        "date": 1794073802260,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 175640,
            "range": "± 3501",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3095,
            "range": "± 82",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 256129,
            "range": "± 9925",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 14145897,
            "range": "± 126631",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2129624,
            "range": "± 97310",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1284499,
            "range": "± 17223",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1318420,
            "range": "± 36329",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2091185,
            "range": "± 31454",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1080889,
            "range": "± 8245",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1403075,
            "range": "± 34125",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "58898b823b955c557c56aea61757080d3b33755e",
          "message": "chore(deps): bump taiki-e/install-action (#251)\n\nBumps the github-actions group with 1 update: [taiki-e/install-action](https://github.com/taiki-e/install-action).\n\n\nUpdates `taiki-e/install-action` from 2.87.31 to 2.88.1\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/1e29709c0ec63babbe8f266397a465f29a825f91...68a389c788b2cd04016ce8c80ee23b80d2ab3d68)\n\n---\nupdated-dependencies:\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.88.1\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: github-actions\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-08T02:05:55+08:00",
          "tree_id": "281557a8ce95939c843e7d510577d298ddc9a35a",
          "url": "https://github.com/henry40408/lur/commit/58898b823b955c557c56aea61757080d3b33755e"
        },
        "date": 1794074996537,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 362509,
            "range": "± 6955",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5364,
            "range": "± 95",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 190529,
            "range": "± 606",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 20136601,
            "range": "± 278427",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3255570,
            "range": "± 53689",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1814277,
            "range": "± 46691",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2027857,
            "range": "± 17009",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2161634,
            "range": "± 48818",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1468004,
            "range": "± 12442",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1594151,
            "range": "± 22652",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7a896659ad738fa4b8e70c4e71049d21cb8f555c",
          "message": "chore(deps): ignore RUSTSEC-2026-0533 and RUSTSEC-2026-0459 (#257)\n\nNeither is reachable in lur, and neither can be fixed by an upgrade yet.\nTracked in #256.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-15T19:11:03+08:00",
          "tree_id": "4eb3e8b67deeaaa6370dab4dcc65c4b3ff8ff44e",
          "url": "https://github.com/henry40408/lur/commit/7a896659ad738fa4b8e70c4e71049d21cb8f555c"
        },
        "date": 1794741291722,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 348221,
            "range": "± 14246",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5376,
            "range": "± 26",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 392044,
            "range": "± 1923",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 21782652,
            "range": "± 303224",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3353671,
            "range": "± 17133",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1901002,
            "range": "± 33025",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2151639,
            "range": "± 17725",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2169211,
            "range": "± 26989",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1659587,
            "range": "± 11842",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 2027103,
            "range": "± 32282",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ba0adab5313734812eae5cdf22148155d59df116",
          "message": "chore(deps): bump toml (#255)\n\nBumps the cargo group with 1 update: [toml](https://github.com/toml-rs/toml).\n\n\nUpdates `toml` from 1.1.8+spec-1.1.0 to 1.2.1+spec-1.1.0\n- [Commits](https://github.com/toml-rs/toml/compare/toml-v1.1.8...toml-v1.2.1)\n\n---\nupdated-dependencies:\n- dependency-name: toml\n  dependency-version: 1.2.1+spec-1.1.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: cargo\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>\nCo-authored-by: Heng-Yi Wu <2316687+henry40408@users.noreply.github.com>",
          "timestamp": "2026-11-15T19:45:17+08:00",
          "tree_id": "844ba6aa99642c072f269168228ef79a66719159",
          "url": "https://github.com/henry40408/lur/commit/ba0adab5313734812eae5cdf22148155d59df116"
        },
        "date": 1794743432700,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 180536,
            "range": "± 5667",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3088,
            "range": "± 181",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 260104,
            "range": "± 18830",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 13695740,
            "range": "± 882597",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2113938,
            "range": "± 109595",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1257827,
            "range": "± 53090",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1344810,
            "range": "± 20304",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2124629,
            "range": "± 29266",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1096292,
            "range": "± 28017",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1416868,
            "range": "± 91400",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "55f39c600df9158f93fdcbfa2e19a70593d1af34",
          "message": "chore(deps): bump rust-toolchain from 1.99.1 to 1.100.0 (#253)\n\n* chore(deps): bump rust-toolchain from 1.99.1 to 1.100.0\n\nBumps [rust-toolchain](https://github.com/rust-lang/rust) from 1.99.1 to 1.100.0.\n- [Release notes](https://github.com/rust-lang/rust/releases)\n- [Changelog](https://github.com/rust-lang/rust/blob/main/RELEASES.md)\n- [Commits](https://github.com/rust-lang/rust/compare/1.99.1...1.100.0)\n\n---\nupdated-dependencies:\n- dependency-name: rust-toolchain\n  dependency-version: 1.100.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\n\n* fix: satisfy clippy map_unwrap_or_default on Rust 1.100\n\nRewrite .map(f).unwrap_or_default() as .map_or_default(f). Behavior is unchanged.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\n\n---------\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>\nCo-authored-by: Heng-Yi Wu <2316687+henry40408@users.noreply.github.com>\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-29T17:48:09+08:00",
          "tree_id": "dd2245c1fc2bf1fb3bef8c7b5d4ef83dbee31cab",
          "url": "https://github.com/henry40408/lur/commit/55f39c600df9158f93fdcbfa2e19a70593d1af34"
        },
        "date": 1795946067886,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 380708,
            "range": "± 4852",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5757,
            "range": "± 40",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 184333,
            "range": "± 1215",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 20107337,
            "range": "± 197936",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3462893,
            "range": "± 26627",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1945451,
            "range": "± 11175",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2011360,
            "range": "± 21051",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2164762,
            "range": "± 45406",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1274272,
            "range": "± 23612",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1409900,
            "range": "± 29880",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b0fa4160d5248385b5f6176c13bc0df5f1dc8c58",
          "message": "chore(deps): upgrade cargo dependencies and ignore chrono advisories (#262)\n\nUpgrade ammonia, clap, sqlx, toml and url, and move libsqlite3-sys to\n0.40.0. This fixes RUSTSEC-2026-0592, -0533 and -0459, so the last two\ntemporary ignores are removed.\n\nIgnore RUSTSEC-2026-0543 and -0555: chrono and chrono-tz are\nunmaintained and have no patched release. Tracked in #261.\n\ntoml_parser stays at 1.1.6 because 1.1.7 is younger than the 7-day\ncooldown.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-29T19:02:42+08:00",
          "tree_id": "d5c5f163107833a5cd9061ab9afcd9c87057f0e7",
          "url": "https://github.com/henry40408/lur/commit/b0fa4160d5248385b5f6176c13bc0df5f1dc8c58"
        },
        "date": 1795950464399,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 387266,
            "range": "± 10105",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5669,
            "range": "± 419",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 187548,
            "range": "± 2553",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 19225207,
            "range": "± 283117",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3529549,
            "range": "± 16959",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1889223,
            "range": "± 15300",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2035574,
            "range": "± 11805",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2170938,
            "range": "± 41800",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1281296,
            "range": "± 28221",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1458863,
            "range": "± 24523",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4f75a97218c6da93450ddc48edf02745b3f3cb99",
          "message": "chore(deps): bump taiki-e/install-action (#258)\n\nBumps the github-actions group with 1 update in the / directory: [taiki-e/install-action](https://github.com/taiki-e/install-action).\n\n\nUpdates `taiki-e/install-action` from 2.90.2 to 2.90.8\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/3a3daafd3b7f23b8f65d9f5ba2db203fb59b79e2...fe3acb53a98b62c772db35de75ce0e4595e7ca8c)\n\n---\nupdated-dependencies:\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.90.4\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: github-actions\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-11-29T19:17:04+08:00",
          "tree_id": "e6e497c8db501f43a73f15c354887699cc371491",
          "url": "https://github.com/henry40408/lur/commit/4f75a97218c6da93450ddc48edf02745b3f3cb99"
        },
        "date": 1795951250578,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 384238,
            "range": "± 18153",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5579,
            "range": "± 61",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 186455,
            "range": "± 3109",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 21249887,
            "range": "± 305327",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3424834,
            "range": "± 24418",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1904592,
            "range": "± 43457",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2018194,
            "range": "± 47440",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2166389,
            "range": "± 44727",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1243253,
            "range": "± 18887",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1489499,
            "range": "± 20952",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "443ff7b996049d91fdab7039441e058e907ad265",
          "message": "chore(deps): check unmaintained advisories across the whole graph (#263)\n\ncargo-deny 0.22.0, installed by CI since #258, changed the default of\nadvisories.unmaintained from \"all\" to \"workspace\", so unmaintained\ntransitive dependencies no longer fail the check. Set \"all\" to keep the\nprevious scope.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-29T19:26:13+08:00",
          "tree_id": "55acac7a80ce3adb9c0e170e1e6c926c4b2956e6",
          "url": "https://github.com/henry40408/lur/commit/443ff7b996049d91fdab7039441e058e907ad265"
        },
        "date": 1795951798554,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 382265,
            "range": "± 5689",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5598,
            "range": "± 46",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 184874,
            "range": "± 2769",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 20099776,
            "range": "± 198096",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3511851,
            "range": "± 25140",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1838671,
            "range": "± 26651",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1982218,
            "range": "± 44756",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2164213,
            "range": "± 48538",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1242800,
            "range": "± 17824",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1567392,
            "range": "± 30387",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ef921c629acb162135dbd13daa9b718189f1c6b8",
          "message": "fix(storage): restrict script SQL on SQLite connections (#264)\n\nEvery connection in the pool now runs in defensive mode with an authorizer,\nso that script SQL stays within the --db database.\n\n- Refuse ATTACH, DETACH, VACUUM INTO a file and the pragmas with a\n  process-wide or filesystem effect.\n- Remove the fts3_tokenizer SQL function.\n- Do not use a connection that cannot be restricted.\n\nBREAKING CHANGE: the statements above now raise an error.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-29T19:43:37+08:00",
          "tree_id": "e44ada5cbf04a89ac91a3090a312cb4d7d53755f",
          "url": "https://github.com/henry40408/lur/commit/ef921c629acb162135dbd13daa9b718189f1c6b8"
        },
        "date": 1795952818309,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 176602,
            "range": "± 3350",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3161,
            "range": "± 326",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 251763,
            "range": "± 12712",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 13439268,
            "range": "± 197177",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2010125,
            "range": "± 81335",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1227841,
            "range": "± 101574",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1244722,
            "range": "± 104195",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2090878,
            "range": "± 36896",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1101163,
            "range": "± 31140",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1418383,
            "range": "± 35130",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f5c6f8ebe71675dfc43d406c18254f10b7eb8187",
          "message": "fix: tighten script loading, redirects and address checks (#265)\n\n- Load user scripts as source text only; precompiled bytecode is refused.\n- Require an http or https URL as the `lur.html.sanitize` base.\n- Follow `lur.http` redirects in lur, so that credential headers and `Host`\n  stay with the origin the script addressed.\n- Treat 168.63.129.16 and SIIT-embedded private IPv4 addresses as private.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-29T20:37:02+08:00",
          "tree_id": "38c2e18380a59a2b85ddfb997b768422abab69e2",
          "url": "https://github.com/henry40408/lur/commit/f5c6f8ebe71675dfc43d406c18254f10b7eb8187"
        },
        "date": 1795956045556,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 238800,
            "range": "± 2038",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3568,
            "range": "± 43",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 320546,
            "range": "± 903",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 16105697,
            "range": "± 99226",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2438627,
            "range": "± 11884",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1439665,
            "range": "± 12328",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1485993,
            "range": "± 27610",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2202911,
            "range": "± 40572",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1277947,
            "range": "± 10070",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1624173,
            "range": "± 9700",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3992e59456e2d74f2fa3abd7ded479588424a92b",
          "message": "chore(deps): replace chrono and cron with jiff and croner (#266)\n\nchrono and chrono-tz are unmaintained (RUSTSEC-2026-0543, RUSTSEC-2026-0555),\nso move date handling to jiff and cron scheduling to croner, and drop both\ncargo-deny ignores.\n\ncroner is configured to keep lur's cron dialect, and specs it would read\ndifferently fail at load. croner's `std` feature stays off because it keeps\nchrono in Cargo.lock.\n\nCloses #261\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-29T20:51:35+08:00",
          "tree_id": "491da2519ed1c5a25453ee1169930934a819278c",
          "url": "https://github.com/henry40408/lur/commit/3992e59456e2d74f2fa3abd7ded479588424a92b"
        },
        "date": 1795956921792,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 286661,
            "range": "± 9610",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4103,
            "range": "± 157",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 375682,
            "range": "± 3353",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 18417464,
            "range": "± 216116",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2812766,
            "range": "± 46827",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1693467,
            "range": "± 15795",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1682363,
            "range": "± 26948",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2109797,
            "range": "± 28276",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1460122,
            "range": "± 11472",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1856708,
            "range": "± 64979",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "574dedb99384061699b26095891c2a0c01eb43e9",
          "message": "fix(storage): bind Postgres parameters by type and check commits (#267)\n\nCache prepared statements per SQL text and parameter types, so that each\ncall sends its values under their own types.\n\n`lur.db.tx` now raises, instead of returning, when a failed statement left\nthe transaction aborted or the callback ended it afterwards.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-29T21:18:02+08:00",
          "tree_id": "ba4abbb6bc2d396ad1b1748b5d053acd37b1e83b",
          "url": "https://github.com/henry40408/lur/commit/574dedb99384061699b26095891c2a0c01eb43e9"
        },
        "date": 1795958497916,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 282925,
            "range": "± 6645",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4093,
            "range": "± 30",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 147757,
            "range": "± 817",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 15692111,
            "range": "± 413068",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2549229,
            "range": "± 39803",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1403498,
            "range": "± 31644",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1596958,
            "range": "± 10384",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2125321,
            "range": "± 52357",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1103164,
            "range": "± 16897",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1206632,
            "range": "± 21523",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2ba9d710381b72313fdfc09175bb9189f9c7011f",
          "message": "fix(serve): start every run from the load-time globals (#268)\n\nEach request and cron run now starts from the globals app.lua left at\nload. The pool records them after warm-up and restores them at checkout,\nreplacing the per-call environment set on the handler, so every script\nfunction sees the same globals within a run and none of its writes to\nglobals reach the next one.\n\nRestoring and building req retry once after a full GC when they run out\nof memory, so a VM stays usable after a run that left the memory cap full\nof garbage.\n\nlur.validate.str and req.valid_body take string.find and\nlur.json.decode at install instead of reading them from the globals.\n\nBREAKING CHANGE: a global written during a run, including by a function\ndefined at load, no longer persists to later runs on the same VM. Use\nlur.state or lur.kv to share data between runs.\n\n\nClaude-Session: https://claude.ai/code/session_01DLpzDER6spgK4GV4hqtJDY\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-29T22:42:40+08:00",
          "tree_id": "0e8c5d6b3ac51be2b0ddbd93e1a84bc24f7d1ccd",
          "url": "https://github.com/henry40408/lur/commit/2ba9d710381b72313fdfc09175bb9189f9c7011f"
        },
        "date": 1795963627523,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 386326,
            "range": "± 15402",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5723,
            "range": "± 219",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 186362,
            "range": "± 1141",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 21309344,
            "range": "± 537013",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3654509,
            "range": "± 30002",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1882666,
            "range": "± 18359",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1990023,
            "range": "± 34861",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2169504,
            "range": "± 40268",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1231860,
            "range": "± 14958",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1497387,
            "range": "± 23033",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 11742,
            "range": "± 208",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 12430,
            "range": "± 123",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 16893,
            "range": "± 623",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 298981,
            "range": "± 2819",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "dadd3b492293551e3efbb898f50c0d416fe54241",
          "message": "fix(storage): reserve transaction control for lur.db.tx (#269)\n\nScripts can no longer run transaction statements: the SQLite authorizer\nrefuses them, and on Postgres lur checks the first words of the SQL.\n\nA db.tx whose transaction SQLite rolled back by itself now fails and\nruns nothing further, instead of letting later statements commit one by\none.\n\nA SQLite connection that is mid-transaction, or on which script SQL\nchanged a connection setting or created a temporary object, is closed\ninstead of reused.\n\nErrors raised in an aborted Postgres transaction now carry the message of\nthe statement that aborted it.\n\nBREAKING CHANGE: BEGIN, COMMIT, END and ROLLBACK are refused, as are\nSTART TRANSACTION, ABORT, PREPARE TRANSACTION and COMMIT/ROLLBACK\nPREPARED on Postgres; use lur.db.tx. On SQLite, SAVEPOINT, RELEASE and\nROLLBACK TO work inside db.tx only, temporary objects and\nconnection-level PRAGMA settings last for one call or one db.tx, and\nrebuilding a table that foreign keys reference can no longer be done\natomically.\n\n\nClaude-Session: https://claude.ai/code/session_01DLpzDER6spgK4GV4hqtJDY\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-30T00:14:22+08:00",
          "tree_id": "bf383ed63268162aba0f8b6e9a6e3187ccb293ed",
          "url": "https://github.com/henry40408/lur/commit/dadd3b492293551e3efbb898f50c0d416fe54241"
        },
        "date": 1795969116723,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 284797,
            "range": "± 3387",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4189,
            "range": "± 53",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 145692,
            "range": "± 2605",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 16272046,
            "range": "± 234065",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2611140,
            "range": "± 16098",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1468620,
            "range": "± 35802",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1575805,
            "range": "± 12590",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2088272,
            "range": "± 53341",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1071818,
            "range": "± 16226",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1225793,
            "range": "± 15008",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 9026,
            "range": "± 129",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 9456,
            "range": "± 169",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 12705,
            "range": "± 81",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 240647,
            "range": "± 790",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9a8fd92c7ce44cd91b4e4ff7a9f8b06a385083dc",
          "message": "feat(db): add a foreign_keys option to db.tx (#270)\n\ndb.tx(fn, { foreign_keys = false }) turns foreign key checks and actions\noff for one SQLite transaction, so a referenced table can be rebuilt\natomically. PRAGMA foreign_key_check runs before the commit, any\nviolation rolls the transaction back, and the connection is closed\nafterwards. Postgres raises when the option is given.\n\nBREAKING CHANGE: setting PRAGMA foreign_keys inside db.tx is refused\ninstead of being ignored, and db.tx reads its second argument, raising on\na non-table or an unknown key.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\nClaude-Session: https://claude.ai/code/session_01DLpzDER6spgK4GV4hqtJDY",
          "timestamp": "2026-11-30T01:08:08+08:00",
          "tree_id": "20dadfc4c21b7088f91ca8bed62e1ff2556e0803",
          "url": "https://github.com/henry40408/lur/commit/9a8fd92c7ce44cd91b4e4ff7a9f8b06a385083dc"
        },
        "date": 1795972341359,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 275907,
            "range": "± 11940",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4096,
            "range": "± 33",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 146596,
            "range": "± 4187",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 15476417,
            "range": "± 238455",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2626528,
            "range": "± 19013",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1504064,
            "range": "± 16298",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1583911,
            "range": "± 32337",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2131214,
            "range": "± 37377",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1052655,
            "range": "± 27185",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1277131,
            "range": "± 23442",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 8891,
            "range": "± 214",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 9334,
            "range": "± 180",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 12454,
            "range": "± 187",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 246005,
            "range": "± 4247",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "455d969f1c138b202476153077d65d6b0ebaf38e",
          "message": "fix(storage): stop SQLite statements when their call is cancelled (#271)\n\nA call dropped by lur.async.race or by a time limit left its statement\nrunning on the connection's worker thread, which could still commit it\nand kept the connection and any lock busy.\n\nMark the connection of a dropped statement: a progress handler interrupts\nthe statement and a commit hook refuses to commit. The pool takes the\nmark back once the worker is idle and reuses the connection.\n\nA db.tx in which a statement was cancelled is now rolled back as a whole,\nsince whether that statement took effect depends on timing.\n\n\nClaude-Session: https://claude.ai/code/session_01DLpzDER6spgK4GV4hqtJDY\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-30T02:29:38+08:00",
          "tree_id": "f4774c3307568c5d50481febd966e34d580b834f",
          "url": "https://github.com/henry40408/lur/commit/455d969f1c138b202476153077d65d6b0ebaf38e"
        },
        "date": 1795977239356,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 242364,
            "range": "± 8473",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3551,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 318281,
            "range": "± 1630",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 16019160,
            "range": "± 50915",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2446173,
            "range": "± 14958",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1456012,
            "range": "± 10461",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1503489,
            "range": "± 21583",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2186915,
            "range": "± 41235",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1282831,
            "range": "± 9535",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1618757,
            "range": "± 7628",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 8682,
            "range": "± 40",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 9318,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 13495,
            "range": "± 56",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 382889,
            "range": "± 1122",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f573e65aed60fb477d0335e7621ccc2553cab5f8",
          "message": "fix(storage): reset the Postgres session between calls and keep db.tx serializable (#272)\n\nA pooled connection kept the settings, role, temporary objects, advisory\nlocks, LISTEN channels, cursors and prepared statements of earlier calls.\nThe pool now resets every connection it gets back, and closes one the reset\ncannot make clean. Only a connection idle for over a second is pinged\nbefore use.\n\ndb.tx opens with a SELECT, so that Postgres refuses to change the\nisolation level afterwards.\n\n\nClaude-Session: https://claude.ai/code/session_01DLpzDER6spgK4GV4hqtJDY\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-30T20:46:30+08:00",
          "tree_id": "3f2574161a80c3dacc3e087293b4629d4215fe9c",
          "url": "https://github.com/henry40408/lur/commit/f573e65aed60fb477d0335e7621ccc2553cab5f8"
        },
        "date": 1796043067193,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 392060,
            "range": "± 6557",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5686,
            "range": "± 78",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 183233,
            "range": "± 1110",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 21428625,
            "range": "± 356465",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3417431,
            "range": "± 22894",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1894893,
            "range": "± 29010",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1988508,
            "range": "± 20529",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2173413,
            "range": "± 37419",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1320039,
            "range": "± 24574",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1581402,
            "range": "± 34067",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 11620,
            "range": "± 131",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 12233,
            "range": "± 87",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 16622,
            "range": "± 197",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 292710,
            "range": "± 7191",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d4e14f29d5e34619a86f01ae74b1d4be14e487f4",
          "message": "fix(storage): stop Postgres statements when their call is cancelled (#273)\n\nA cancelled call, one that lost a lur.async.race or ran out of time, left\nits statement running on a pooled connection. The connection stayed in use\nuntil the statement ended, so enough of them left none free, and the\nstatement could commit long after the call had gone.\n\n- A release that takes longer than a second closes the connection.\n- Every connection sets client_connection_check_interval to 100 ms, so the\n  server stops the statement of a closed connection. Where the server\n  refuses the setting, the release waits as before.\n- Cancelling a statement inside db.tx rolls the whole transaction back, as\n  on SQLite.\n\nAn autocommit statement that ends within about a second of being cancelled\nstill commits. A statement that turns the check off, or waits where the\nserver does not look, runs on outside the pool's limit.\n\n\nClaude-Session: https://claude.ai/code/session_01DLpzDER6spgK4GV4hqtJDY\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-11-30T22:12:14+08:00",
          "tree_id": "763c390826fc94a6eb0884a3b775ca2f3b8787d8",
          "url": "https://github.com/henry40408/lur/commit/d4e14f29d5e34619a86f01ae74b1d4be14e487f4"
        },
        "date": 1796048347924,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 279392,
            "range": "± 2484",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4039,
            "range": "± 37",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 147379,
            "range": "± 879",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 16098096,
            "range": "± 164621",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2551105,
            "range": "± 12484",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1416884,
            "range": "± 11662",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1643586,
            "range": "± 81621",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2151664,
            "range": "± 30665",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1086010,
            "range": "± 34795",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1272455,
            "range": "± 21133",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 9134,
            "range": "± 60",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 9619,
            "range": "± 85",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 12775,
            "range": "± 293",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 242484,
            "range": "± 3850",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5e66a28c72d16c67b7d74d827b6ceb664e27bba1",
          "message": "fix(config): tighten config discovery, ~ expansion and net rules (#274)\n\n- HOME and XDG_CONFIG_HOME are used only when they hold an absolute path,\n  so neither can select a config in the working directory. A config path\n  with ~ fails startup when HOME holds no such path.\n- A leading ~ followed by repeated slashes stays under HOME.\n- A net rule that cannot mean what it says (a bad port, a URL or path, a\n  partial wildcard, a host that no request URL would report) fails startup.\n  A bad port no longer turns a bracketed rule into \"any port\".\n- lur.env returns nil for a name containing \"=\", where macOS getenv stops.\n\n\nClaude-Session: https://claude.ai/code/session_01DLpzDER6spgK4GV4hqtJDY\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-02T00:27:15+08:00",
          "tree_id": "214254d3373957b917477e7418bdc37153913520",
          "url": "https://github.com/henry40408/lur/commit/5e66a28c72d16c67b7d74d827b6ceb664e27bba1"
        },
        "date": 1796142706329,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 240452,
            "range": "± 5055",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3609,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 321451,
            "range": "± 1773",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 15928202,
            "range": "± 56250",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2445882,
            "range": "± 24981",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1443713,
            "range": "± 4865",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1503009,
            "range": "± 8567",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2199301,
            "range": "± 37960",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1289253,
            "range": "± 10745",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1629044,
            "range": "± 11968",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 8777,
            "range": "± 142",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 9364,
            "range": "± 151",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 13547,
            "range": "± 88",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 386246,
            "range": "± 2466",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ca285000637b380a1039b8265d64c06e3b14a7d7",
          "message": "fix(fs): follow no symlink when opening a single-file grant (#275)\n\nA grant that names a file is held as a handle on its parent directory,\nwhich also holds files outside the grant. Opening such a root now follows\nno symlink, so the grant stays on the granted name. Directory grants\nbehave as before.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\nClaude-Session: https://claude.ai/code/session_01DLpzDER6spgK4GV4hqtJDY",
          "timestamp": "2026-12-02T00:32:46+08:00",
          "tree_id": "efe967760888826e5f4a144902c6133207380920",
          "url": "https://github.com/henry40408/lur/commit/ca285000637b380a1039b8265d64c06e3b14a7d7"
        },
        "date": 1796143023484,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 275605,
            "range": "± 2492",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4130,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 146897,
            "range": "± 1291",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 15128509,
            "range": "± 50492",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2584969,
            "range": "± 14868",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1410154,
            "range": "± 18129",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1553575,
            "range": "± 9853",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2165764,
            "range": "± 42132",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1096252,
            "range": "± 125021",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1240844,
            "range": "± 12190",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 8881,
            "range": "± 464",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 9258,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 12563,
            "range": "± 237",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 242496,
            "range": "± 2006",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "951d44755f43db46fe95b0bea92f61b135c17770",
          "message": "fix(config)!: refuse config values that would be dropped or depend on cwd (#276)\n\nA wrong type under [allow] was dropped without a word, a relative fs path\ngranted a different place in each working directory, and an env name\ncontaining `=` granted nothing. All three now stop startup.\n\n- fs_read and fs_write in the config take absolute paths, `~` or `~/...`.\n  Flag paths still resolve against the working directory.\n- A relative path or wrong type is refused under any profile; an env name\n  containing `=` is refused when the allowlists are used.\n- Document that lur.fs does not detect hard links.\n\nBREAKING CHANGE: a config with a relative fs path or a wrong value type,\nand an env allowlist name containing `=`, no longer start.\n\n\nClaude-Session: https://claude.ai/code/session_01DLpzDER6spgK4GV4hqtJDY\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-02T01:05:59+08:00",
          "tree_id": "e83e1ce70229de5e2e23bf596f255173feac65d5",
          "url": "https://github.com/henry40408/lur/commit/951d44755f43db46fe95b0bea92f61b135c17770"
        },
        "date": 1796145034012,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 241257,
            "range": "± 5305",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3528,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 320185,
            "range": "± 1779",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 16447515,
            "range": "± 67282",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2471333,
            "range": "± 6088",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1459002,
            "range": "± 8137",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1504371,
            "range": "± 7144",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2173295,
            "range": "± 36801",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1290942,
            "range": "± 7893",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1626631,
            "range": "± 9675",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 8728,
            "range": "± 47",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 9198,
            "range": "± 35",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 13408,
            "range": "± 81",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 388979,
            "range": "± 1945",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "cd84204ce4141bf5e55bae9843cdc1b64d630ece",
          "message": "chore(deps): ignore the pin-project-lite 0.2.17 yank during cooldown (#282)\n\npin-project-lite 0.2.7 through 0.2.18 were yanked, which fails the\ncargo-deny gate. The only newer release, 0.2.19, is younger than the\nseven-day dependency cooldown, so the yank is ignored until it has\ncleared. Tracked in #281.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\nClaude-Session: https://claude.ai/code/session_01DLpzDER6spgK4GV4hqtJDY",
          "timestamp": "2026-12-04T19:13:37+08:00",
          "tree_id": "025f1e2d42aa4838bab3e0a7cf824899a848dc21",
          "url": "https://github.com/henry40408/lur/commit/cd84204ce4141bf5e55bae9843cdc1b64d630ece"
        },
        "date": 1796383183583,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 177581,
            "range": "± 12848",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3138,
            "range": "± 133",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 258683,
            "range": "± 13318",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 14144472,
            "range": "± 751363",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2168713,
            "range": "± 25052",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1269511,
            "range": "± 110520",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1328624,
            "range": "± 49880",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2100423,
            "range": "± 29386",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1091574,
            "range": "± 19054",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1366375,
            "range": "± 52926",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 7700,
            "range": "± 107",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 8170,
            "range": "± 398",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 11518,
            "range": "± 135",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 327168,
            "range": "± 6362",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "8e877d6deff12d687c53cd668ef305f77bd4238f",
          "message": "fix(fs)!: refuse special files and oversized reads in lur.fs (#279)\n\nlur.fs.read and lur.fs.write block in a syscall, which neither the deadline\ninterrupt nor the async timeout can interrupt. Opening a FIFO waited for its\nother end, reading a device such as /dev/zero never ended, and a huge file was\nread into memory however large it was.\n\nFiles are now opened without waiting and checked on the open handle: read takes\na regular file of at most --memory bytes, write a regular file or a character\ndevice.\n\nBREAKING CHANGE: lur.fs no longer reads or writes a FIFO or other pipe,\nincluding a piped /dev/stdout on macOS, and no longer reads a device.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\nClaude-Session: https://claude.ai/code/session_01DLpzDER6spgK4GV4hqtJDY",
          "timestamp": "2026-12-04T19:21:53+08:00",
          "tree_id": "c4f93602cc030689471ac1878e85368fbdc9bf64",
          "url": "https://github.com/henry40408/lur/commit/8e877d6deff12d687c53cd668ef305f77bd4238f"
        },
        "date": 1796383601186,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 386437,
            "range": "± 17623",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5597,
            "range": "± 40",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 184416,
            "range": "± 3310",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 20091747,
            "range": "± 343707",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3509487,
            "range": "± 46022",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1867755,
            "range": "± 24543",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2007046,
            "range": "± 19219",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2175446,
            "range": "± 31671",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1298179,
            "range": "± 38131",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1536304,
            "range": "± 27609",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 11903,
            "range": "± 118",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 12525,
            "range": "± 86",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 16880,
            "range": "± 152",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 298813,
            "range": "± 5582",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f09e140190fd15dbb065c57838696d0be1a7cc73",
          "message": "fix: end a run past --timeout when a standard stream is stuck (#280)\n\nA read of stdin, or a write to a stdout or stderr that nothing reads,\nwaits in a syscall that neither timeout layer can interrupt, so such a\nrun never ended.\n\nReads of stdin now wait with poll until the run's deadline. For\neverything else, a thread watches a script run and ends the process one\nsecond past --timeout, after trying to write out what is buffered.\nPolling before each write was measured first and made print and large\nwrites to a pipe about seven times slower.\n\nA script run also no longer waits for Tokio's blocking pool when it\nends. A name lookup still running there held a finished run for seconds,\nwhich the new time limit on the process would have reported as 124.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\nClaude-Session: https://claude.ai/code/session_01DLpzDER6spgK4GV4hqtJDY",
          "timestamp": "2026-12-04T19:28:44+08:00",
          "tree_id": "bbd300b71500fc17e7f2a9c6748f6a1495b18717",
          "url": "https://github.com/henry40408/lur/commit/f09e140190fd15dbb065c57838696d0be1a7cc73"
        },
        "date": 1796384005965,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 287328,
            "range": "± 3175",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4025,
            "range": "± 306",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 147695,
            "range": "± 5331",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 15100214,
            "range": "± 346767",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2591676,
            "range": "± 19809",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1436074,
            "range": "± 15464",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1595116,
            "range": "± 24689",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2166009,
            "range": "± 45607",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1098234,
            "range": "± 7204",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1235001,
            "range": "± 28134",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 9038,
            "range": "± 93",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 9501,
            "range": "± 192",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 12746,
            "range": "± 88",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 241150,
            "range": "± 2063",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7c19654a6808b2d3170b817c9a35015f5e8db984",
          "message": "fix(html)!: refuse :has on documents nested too deeply to match (#285)\n\nMatching `:has` recurses once per level of the tree, so deeply nested\nmarkup overflowed the thread's stack and aborted the whole process.\n\nBREAKING CHANGE: a selector using `:has` now raises on a document whose\nelements nest more than 1024 deep.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\nClaude-Session: https://claude.ai/code/session_01DLpzDER6spgK4GV4hqtJDY",
          "timestamp": "2026-12-04T19:36:09+08:00",
          "tree_id": "9b0e86960f647c6453a3f06779a62563bf5f90ce",
          "url": "https://github.com/henry40408/lur/commit/7c19654a6808b2d3170b817c9a35015f5e8db984"
        },
        "date": 1796384461441,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 280683,
            "range": "± 4054",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4034,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 149634,
            "range": "± 1509",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 15616848,
            "range": "± 282419",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2543974,
            "range": "± 16875",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1446019,
            "range": "± 38834",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1611117,
            "range": "± 48669",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2166225,
            "range": "± 38374",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1155922,
            "range": "± 17057",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1246990,
            "range": "± 12024",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 8895,
            "range": "± 94",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 9352,
            "range": "± 38",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 12571,
            "range": "± 100",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 245025,
            "range": "± 1531",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d724a27c5a4255ff91dfa0377b14c6911dfe45e3",
          "message": "fix(html)!: count the tree lur.html.sanitize builds against --memory (#287)\n\nammonia builds a tree of its own that nothing watched, and HTML can make\nthat tree far larger than the page: formatting elements left open are\nopened again in each block that follows.\n\nParse the page once beforehand through the counting sink, set up and read\nas ammonia's parser is, add what cleaning copies, and hold that charge\nwhile ammonia works. The sink now also looks at the budget as parse\nerrors pile up, which happens without any node being made.\n\nBREAKING CHANGE: a call whose estimated tree does not fit the memory\nlimit now fails with a memory error. A call takes about 70% longer.\n\n\nClaude-Session: https://claude.ai/code/session_01DLpzDER6spgK4GV4hqtJDY\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-04T21:43:51+08:00",
          "tree_id": "f0a50b7892d5936827c66f0850bb7669698bd0a3",
          "url": "https://github.com/henry40408/lur/commit/d724a27c5a4255ff91dfa0377b14c6911dfe45e3"
        },
        "date": 1796392137042,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 241233,
            "range": "± 6986",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3506,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 363812,
            "range": "± 26125",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 16210530,
            "range": "± 72690",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2434645,
            "range": "± 21974",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1444546,
            "range": "± 10888",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1481955,
            "range": "± 18540",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2177314,
            "range": "± 34865",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1287577,
            "range": "± 9256",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1632519,
            "range": "± 14127",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 8681,
            "range": "± 43",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 9211,
            "range": "± 43",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 13375,
            "range": "± 154",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 385227,
            "range": "± 6574",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_article",
            "value": 839293,
            "range": "± 5666",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_large_page",
            "value": 77145808,
            "range": "± 1030733",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ea3aaed3b7fb61bc52679c0cca7dc1faf20920cc",
          "message": "chore(deps): bump rust-toolchain from 1.100.0 to 1.100.1 (#289)\n\nBumps [rust-toolchain](https://github.com/rust-lang/rust) from 1.100.0 to 1.100.1.\n- [Release notes](https://github.com/rust-lang/rust/releases)\n- [Changelog](https://github.com/rust-lang/rust/blob/main/RELEASES.md)\n- [Commits](https://github.com/rust-lang/rust/compare/1.100.0...1.100.1)\n\n---\nupdated-dependencies:\n- dependency-name: rust-toolchain\n  dependency-version: 1.100.1\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-09T20:05:44+08:00",
          "tree_id": "3f61c3e4fe89460551336c3b3f9dc55646a24af9",
          "url": "https://github.com/henry40408/lur/commit/ea3aaed3b7fb61bc52679c0cca7dc1faf20920cc"
        },
        "date": 1796818426090,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 287358,
            "range": "± 2652",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 4165,
            "range": "± 118",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 146668,
            "range": "± 1454",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 16748070,
            "range": "± 428494",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2624373,
            "range": "± 18906",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1494658,
            "range": "± 31891",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1604471,
            "range": "± 31859",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2137481,
            "range": "± 31397",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1080436,
            "range": "± 25634",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1255276,
            "range": "± 23292",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 9169,
            "range": "± 63",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 9571,
            "range": "± 187",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 12720,
            "range": "± 111",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 241818,
            "range": "± 2091",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_article",
            "value": 968883,
            "range": "± 8284",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_large_page",
            "value": 80806190,
            "range": "± 1570199",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d24a1f84c83d18f1d7516ad8faf5c44ba501a63c",
          "message": "chore(deps): bump mlua to 0.12.3 (Luau 740 -> 748) (#293)\n\nmlua 0.12.3 pulls mlua-sys 0.14.0 and luau0-src 0.24.1+luau748 (plus the\nnew maybe-dangling 0.1.2).\n\nThe version guard in resume.rs asked for a manual check of everything\nthat copies or relies on Luau internals. Done against the 740 and 748\nsources:\n\n- lcorolib.cpp: the flag-off paths (auxresume, coresumey, auxwrapy,\n  cowrap, coclose) are identical. The only change is the flag rename\n  DebugLuauCoroutineFinally -> LuauCoroutineFinally; it is still off by\n  default and the new finalizer code sits behind it.\n- LUAI_MAXCSTACK: mlua-sys 0.14.0 still sets 1000000, matching\n  MAX_CSTACK.\n- MAX_STACK_SIZE, resume_error, lua_resetthread and the debug.info stack\n  check are unchanged, so coroutine_cap's assumptions hold.\n- Flags that were off in 740 and are always on in 748 (fast pcall, ...)\n  do not touch the resume/wrap paths.\n\nUpdate the guard test to the new versions and the header comment to the\nnew flag name.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-09T21:27:13+08:00",
          "tree_id": "f93dc3bf16593c685aed636e0d691c3703d1e7d1",
          "url": "https://github.com/henry40408/lur/commit/d24a1f84c83d18f1d7516ad8faf5c44ba501a63c"
        },
        "date": 1796823277880,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 352243,
            "range": "± 7664",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5101,
            "range": "± 37",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 440488,
            "range": "± 3239",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 21741274,
            "range": "± 159174",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3331010,
            "range": "± 28714",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 2010023,
            "range": "± 27731",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1969729,
            "range": "± 54370",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2133572,
            "range": "± 37429",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1750997,
            "range": "± 17296",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 2212741,
            "range": "± 15812",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 11475,
            "range": "± 288",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 12170,
            "range": "± 963",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 17536,
            "range": "± 146",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 526047,
            "range": "± 3902",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_article",
            "value": 1132417,
            "range": "± 13494",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_large_page",
            "value": 101924901,
            "range": "± 1706625",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "80657c4f28d8cee1e7c78c52f094701fbf2bb59f",
          "message": "chore(deps): ignore serde_json advisories until the fix clears cooldown (#295)\n\nserde_json 1.0.154 is affected by RUSTSEC-2026-0649, 0650 and 0659. The\nfix, 1.0.157, was published 2026-12-07 03:08 UTC and is still inside the\n168-hour dependency cooldown, so it is not adopted yet.\n\nOnly RUSTSEC-2026-0650 is reachable (lur.json.decode and res.json()\nparse untrusted text into Value). The ignore silences the check only;\nthe exposure stays until serde_json is upgraded. Tracked in #294.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-09T21:39:37+08:00",
          "tree_id": "10832b2ca881ef034ecf659481b37f7f1b4da2de",
          "url": "https://github.com/henry40408/lur/commit/80657c4f28d8cee1e7c78c52f094701fbf2bb59f"
        },
        "date": 1796823880855,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 398324,
            "range": "± 7105",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5989,
            "range": "± 61",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 192800,
            "range": "± 3876",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 20823446,
            "range": "± 149624",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3514886,
            "range": "± 12408",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1977528,
            "range": "± 8430",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2023170,
            "range": "± 11712",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2174007,
            "range": "± 30099",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1280032,
            "range": "± 23944",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1462280,
            "range": "± 18269",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 11516,
            "range": "± 69",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 12062,
            "range": "± 121",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 16170,
            "range": "± 291",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 304378,
            "range": "± 11687",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_article",
            "value": 1296256,
            "range": "± 36040",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_large_page",
            "value": 102161869,
            "range": "± 1461843",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9a72e6a6b2b5937cc05ff058742f9bec51e66ffc",
          "message": "fix(coroutine)!: refuse a lur call that waits inside a coroutine, and a task's thread (#297)\n\n* fix(coroutine)!: refuse a lur call that waits inside a coroutine, and a task's thread\n\nInside a coroutine made by `coroutine.create` or `coroutine.wrap`, a lur call\nthat has to wait (a sleep, I/O, a combinator, `lur.db.tx`, a `fetch` that\nwaits) got mlua's pending marker back as its result and the rest of the call\nnever ran: `lur.db.tx` did not run its body, and `lur.state.fetch` with a\nloader that waits returned a light userdata and left its key parked.\n\nThe replaced `coroutine.resume`/`wrap` now see that marker right after the\nresume, cancel the call (reset the coroutine, then one collection so the\nfuture and what it holds are dropped, both with the memory cap lifted) and fail\nthe resume with \"a lur call that waits cannot run inside a coroutine ...\".\n\nA `lur.async` task's coroutine, parked on a call, can no longer be driven by a\nsibling task: `coroutine.resume` refuses it (checked once the script has\ncalled `coroutine.running()`, the only way to hold a task's thread, so a loop\nthat only resumes pays one atomic read) and `coroutine.close` always refuses\nit. Before, a resume hung until the time limit and a close failed the run with\n\"coroutine is non-resumable\". `coroutine.running` is replaced for that.\n\nBreaking: forwarding the pending marker by hand with `coroutine.yield` no\nlonger works. That was undocumented mlua behaviour. Three single-flight tests\nthat relied on parking a leader in a coroutine are rewritten or removed.\n\nBenchmarks against main, 5 interleaved rounds: `coroutine_resume_10k` +0.6%,\n`coroutine_wrap_generator_10k` +0.8%, everything else within +3.3% (noise).\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\nClaude-Session: https://claude.ai/code/session_01DLpzDER6spgK4GV4hqtJDY\n\n* fix(coroutine)!: refuse a lur call that waits inside a coroutine, and a task's thread\n\nInside a coroutine made by `coroutine.create` or `coroutine.wrap`, a lur call\nthat has to wait (a sleep, I/O, a combinator, `lur.db.tx`, a `fetch` that\nwaits) got mlua's pending marker back as its result and the rest of the call\nnever ran: `lur.db.tx` did not run its body, and `lur.state.fetch` with a\nloader that waits returned a light userdata and left its key parked.\n\nThe replaced `coroutine.resume`/`wrap` now see that marker right after the\nresume, cancel the call (reset the coroutine, then one collection so the\nfuture and what it holds are dropped, both with the memory cap lifted) and fail\nthe resume with \"a lur call that waits cannot run inside a coroutine ...\".\n\nA `lur.async` task's coroutine, parked on a call, can no longer be driven by a\nsibling task: `coroutine.resume` refuses it (checked once the script has\ncalled `coroutine.running()`, the only way to hold a task's thread, so a loop\nthat only resumes pays one atomic read) and `coroutine.close` always refuses\nit. Before, a resume hung until the time limit and a close failed the run with\n\"coroutine is non-resumable\". `coroutine.running` is replaced for that.\n\nBreaking: forwarding the pending marker by hand with `coroutine.yield` no\nlonger works. That was undocumented mlua behaviour. Three single-flight tests\nthat relied on parking a leader in a coroutine are rewritten or removed.\n\nBenchmarks against main, 5 interleaved rounds: `coroutine_resume_10k` +0.6%,\n`coroutine_wrap_generator_10k` +0.8%, everything else within +3.3% (noise).\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\nClaude-Session: https://claude.ai/code/session_01DLpzDER6spgK4GV4hqtJDY\n\n* docs(coroutine): state the refusal's cost measured on mlua 0.12.3\n\nRe-measured against main after the mlua 0.12.3 / Luau 748 bump:\ncoroutine_resume_10k +2.7%, coroutine_wrap_generator_10k +1.2%, the\nrest within +4.0% (noise). All under the 5% limit.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\nClaude-Session: https://claude.ai/code/session_01DLpzDER6spgK4GV4hqtJDY\n\n---------\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-09T22:24:20+08:00",
          "tree_id": "ead63f122792e21e763d307ba2d8d6bc078c3ce5",
          "url": "https://github.com/henry40408/lur/commit/9a72e6a6b2b5937cc05ff058742f9bec51e66ffc"
        },
        "date": 1796826574466,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 409522,
            "range": "± 15354",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 6276,
            "range": "± 98",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 195816,
            "range": "± 20925",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 21399557,
            "range": "± 252300",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3527974,
            "range": "± 43986",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1959169,
            "range": "± 38781",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1990461,
            "range": "± 22344",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2186783,
            "range": "± 47423",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1350142,
            "range": "± 20060",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1550242,
            "range": "± 30963",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 12211,
            "range": "± 121",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 12453,
            "range": "± 99",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 16840,
            "range": "± 264",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 308102,
            "range": "± 7273",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_article",
            "value": 1320723,
            "range": "± 43008",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_large_page",
            "value": 107823328,
            "range": "± 1760854",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6fac30fe510ed10f7f684c992ca8369e62577631",
          "message": "fix(serve): run a cron tick once when the timer wakes early (#298)\n\nThe cron loop computed each next fire time from the wall clock only,\nslept on a monotonic timer and fired after every wake. A timer that\nreturned before the wall clock reached the scheduled instant (slew, or a\nclock stepped back) fired the tick, then computed the same tick again, so\nthe handler ran twice for one scheduled instant.\n\nA per-job Ticker now remembers the tick it is waiting for and the last\ntick it fired. A wake fires only once the wall clock has reached the\ntick; an early wake sleeps the remainder. Sleeps are capped at 60 s so a\nsuspend or a clock step is noticed within a minute. A step back of more\nthan 5 s between two readings restarts the schedule from the new time\nand logs a warning, so jobs do not go silent for as long as the step.\n\nLate wakes still fire once and skip the ticks they slept through; the\nsingle-flight skip and shutdown handling are unchanged.\n\n\nClaude-Session: https://claude.ai/code/session_01DLpzDER6spgK4GV4hqtJDY\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-10T22:14:22+08:00",
          "tree_id": "d5de1313b3dbf33686e3871401c0dc95cfdbb942",
          "url": "https://github.com/henry40408/lur/commit/6fac30fe510ed10f7f684c992ca8369e62577631"
        },
        "date": 1796912388664,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 401083,
            "range": "± 17138",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5932,
            "range": "± 49",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 194222,
            "range": "± 6045",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 20332463,
            "range": "± 406123",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3430790,
            "range": "± 71568",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1899049,
            "range": "± 17541",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1950979,
            "range": "± 124659",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2203222,
            "range": "± 59380",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1362849,
            "range": "± 18285",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1556504,
            "range": "± 50922",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 11472,
            "range": "± 97",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 12061,
            "range": "± 63",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 16163,
            "range": "± 301",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 306240,
            "range": "± 7110",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_article",
            "value": 1296059,
            "range": "± 25056",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_large_page",
            "value": 106387246,
            "range": "± 2244630",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e7873073ee211ff27ee41b79aede0a11b7b4b980",
          "message": "fix(async): let a nested combinator run under `--max-concurrency` (#300)\n\nWith `--max-concurrency N`, every `lur.async` task took a permit and held\nit until it ended. A task that called `all`, `map`, `race`, `settled` or\n`any` waits for its own children, and the children need permits too. N\nparents waiting on their children held all N permits, so no child ever\nstarted and the script hung until `--timeout` (or for ever without one).\n`lur --max-concurrency 1` with an `all` inside an `all` task is enough.\n\nA capped task now lends its permit back to the semaphore while it waits\ninside a combinator call of its own, and takes one back before its Lua\ncode continues. At most N tasks run at once at any depth, and a task\nthat holds a permit never waits for one.\n\n- A task-local `Held` slot owns the task's permit. `drive` polls its\n  tasks through a `Lender`: the permit is lent only when the call stays\n  pending after its first poll, so a call that settles at once costs\n  nothing, and an uncapped VM never looks at the slot.\n- The task whose call ends the combinator (a `race`/`any` winner, the\n  first failure, or the last task of the list) hands its permit straight\n  to the caller. Returning it to the semaphore let tasks that wait for\n  that result, such as the followers of a `fetch` whose loader runs a\n  combinator, take it first and the loader never finished.\n- `run_task` returns the uncapped future unchanged and boxes the capped\n  one, so the hot uncapped path does not grow. `map_task` is folded into\n  `run_task`.\n- A cancelled task, a cancelled loser and a timed-out handler give every\n  permit back; the semaphore is never inflated.\n\nKnown limits, documented in ARCHITECTURE.md and README.md: only a\ncombinator call lends, so tasks that wait for one another through\nsomething else (the followers of a `fetch`, a `lur.db.tx` lock) can\nstill use up every permit; a combinator that has to wait where Lua\ncannot yield is cancelled with an error and its tasks keep their\npermits until a GC; a task that catches that error can exceed the cap by\none.\n\nTests cover nesting at every depth under caps of 1 and 2, `map` with a\nlimit, `race`/`any`/`settled`, failures, the real cap (peak concurrency),\ncancellation while waiting and while queueing, the `fetch` handoff, the\nCLI repro and a timed-out handler in `serve`. Nine of them time out on\nthe unfixed code. Two benches for the capped path are added.\n\n\nClaude-Session: https://claude.ai/code/session_01DLpzDER6spgK4GV4hqtJDY\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-10T22:20:27+08:00",
          "tree_id": "202c3d489a98725012db53379812da90708180b0",
          "url": "https://github.com/henry40408/lur/commit/e7873073ee211ff27ee41b79aede0a11b7b4b980"
        },
        "date": 1796912723348,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 193458,
            "range": "± 8214",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3392,
            "range": "± 41",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 282204,
            "range": "± 9134",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 14990269,
            "range": "± 232916",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2274684,
            "range": "± 187621",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1369056,
            "range": "± 84367",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_capped_x1000",
            "value": 2480875,
            "range": "± 24363",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_nested_capped_x1000",
            "value": 7987970,
            "range": "± 413952",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1357585,
            "range": "± 224382",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2125087,
            "range": "± 27356",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1119855,
            "range": "± 15741",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1426995,
            "range": "± 25953",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 7714,
            "range": "± 267",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 8137,
            "range": "± 255",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 11450,
            "range": "± 139",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 334686,
            "range": "± 32410",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_article",
            "value": 712453,
            "range": "± 18890",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_large_page",
            "value": 58533559,
            "range": "± 1946867",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "925690f735c1c80323251ed4bb7375445655ba67",
          "message": "fix(kv): refuse a counter step that would overflow the 64-bit range (#301)\n\nOn SQLite, `lur.kv.incr`/`decr` past `i64::MAX` or `i64::MIN` did not\nfail cleanly: SQLite promotes an overflowing integer sum to REAL, so the\ncounter was rewritten as a float and the call then failed with an opaque\nsqlx decode error (`mismatched types; Rust type i64 ... REAL`). The\nstored value stayed corrupted.\n\nOn Postgres an overflowing step already failed atomically, but with the\nopaque `bigint out of range`. A malformed counter row (`kind = 1`,\n`num IS NULL`) was written by the upsert (its expiry was set) and only\nthen failed to decode.\n\nNow an overflowing step fails with\n`lur.kv.incr: counter \"k\" would overflow the 64-bit integer range and\nwas left unchanged`, and nothing is written.\n\n- SQLite: the upsert's WHERE requires `typeof(value) = 'integer' AND\n  value BETWEEN ?6 AND ?7`. The bounds are the live values that still\n  fit after adding the step, computed in Rust (`counter_range_for_step`)\n  and bound as parameters, so the check and the write stay one atomic\n  statement and the SQL stays static. A refused call returns no row and\n  leaves the value and its expiry untouched. One extra read, judged at\n  the upsert's own time, only picks the message (overflow vs not an\n  integer).\n- Postgres: SQLSTATE 22003 is mapped to the same error, matched by code\n  and not by message text, and the conflict WHERE gains `num IS NOT NULL`\n  so a malformed row is refused before any write.\n- `decr(key, -(2^63))` raises the same wording instead of \"step too\n  large\".\n- `IncrRefusal` replaces `incr_result`.\n\nRows that the old behaviour already turned into a REAL are reported as\n\"not an integer\" and cannot be incremented.\n\nTests: `tests/kv_incr.rs` (9 SQLite tests, plus two for the review\nfixes) covers both ends of the range, large steps, a step of\n`i64::MIN`, the ends being reachable, an untouched expiry on refusal,\nan expired counter restarting, non-integer values, and four threads\nracing to exactly `i64::MAX`. Exact extremes are seeded through\n`lur.db.exec`, since Luau numbers are f64. Two Postgres tests cover the\noverflow and the malformed row. A `kv_incr_x100` bench is added.\n\n\nClaude-Session: https://claude.ai/code/session_01DLpzDER6spgK4GV4hqtJDY\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-10T22:26:33+08:00",
          "tree_id": "14416b09172df976142e695ba98e0f4bc3e9a5f5",
          "url": "https://github.com/henry40408/lur/commit/925690f735c1c80323251ed4bb7375445655ba67"
        },
        "date": 1796913106830,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 188112,
            "range": "± 2599",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3340,
            "range": "± 43",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 276184,
            "range": "± 24998",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 14626140,
            "range": "± 891215",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2222521,
            "range": "± 33282",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1322517,
            "range": "± 72457",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_capped_x1000",
            "value": 2405922,
            "range": "± 154816",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_nested_capped_x1000",
            "value": 7651556,
            "range": "± 632150",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1306336,
            "range": "± 13647",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2094167,
            "range": "± 31152",
            "unit": "ns/iter"
          },
          {
            "name": "kv_incr_x100",
            "value": 36864868,
            "range": "± 2888096",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1114471,
            "range": "± 21835",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1437615,
            "range": "± 56778",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 7560,
            "range": "± 353",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 7891,
            "range": "± 181",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 11225,
            "range": "± 157",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 325725,
            "range": "± 10342",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_article",
            "value": 710883,
            "range": "± 9094",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_large_page",
            "value": 57447503,
            "range": "± 2154280",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1c13f3bab100d7ccd357caa74e693b06f0648a5c",
          "message": "fix(db): open one shared in-memory database for `--db :memory:` (#299)\n\n`--db :memory:` failed on the first call (`no such table: main.lur_kv`):\nevery pooled connection opened its own private, empty in-memory\ndatabase, and under `lur serve` every VM's pool had another one.\nA shared-cache memory URI (`file:m?mode=memory&cache=shared`) hung a\nscript that called `lur.db.query` inside `lur.db.tx`: SQLite fails the\nreader with SQLITE_LOCKED, sqlx waits for the writer's transaction to\nend through unlock_notify, and the writer is the `tx` body waiting for\nthat same call. SQLite cannot see the cycle and `busy_timeout` does not\ncover it.\n\nEvery in-memory spelling (`:memory:`, `file::memory:`, a `file:` URI\nwith `mode=memory` or `vfs=memdb`, with or without `cache=shared`) now\nopens one SQLite `memdb` database. It is created per `RuntimeConfig`,\nshared by every pool, VM, request and cron run, and kept alive by a\nkeeper connection that runs no SQL. All connections still go through\nthe restricted pool options, the authorizer and the lockdown step.\n\n- The size is capped at `--memory` through SQLITE_FCNTL_SIZE_LIMIT\n  (clamped to what the allocator accepts, about 2 GiB). The limit is a\n  property of the database, so `PRAGMA max_page_count` cannot lift it.\n  This is the only new `unsafe` call (`memory.rs`).\n- A call made while the script's `db.tx` is open waits for the busy\n  timeout and then fails with `database is locked` instead of hanging\n  (about 5 s for a read, `kv.set` and `kv.delete`; about 25 s for the\n  writes that `retry_busy` repeats). `memdb` has no reader/writer\n  concurrency; the README and ARCHITECTURE say so.\n- `cache=shared` on a file database is refused at first use with a\n  clear error. It had the same hang and cannot be made to fail fast.\n- `RuntimeConfig` gains a public `memory_db` field, shared by every VM\n  built from one config. Embedders that build the struct without\n  `..Default::default()` must add it.\n- `StorageConfig` replaces the growing list of positional arguments of\n  `Shared::new` and `db::install`.\n\nTests (`tests/db_memory.rs`, 13, and unit tests in `memory.rs`) cover\nevery spelling, data outliving the connection that made it, separate\nconfigs staying separate, commit and rollback, the nested-call cases\nthrough the real CLI, the size cap, cross-VM visibility under `serve`,\nconcurrent writers, and an unchanged file database.\n\n\nClaude-Session: https://claude.ai/code/session_01DLpzDER6spgK4GV4hqtJDY\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-10T22:33:50+08:00",
          "tree_id": "f02efc0c3dd9fcd783bb4f4c6fbbdf7452cb899a",
          "url": "https://github.com/henry40408/lur/commit/1c13f3bab100d7ccd357caa74e693b06f0648a5c"
        },
        "date": 1796913580836,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 385968,
            "range": "± 9753",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5630,
            "range": "± 82",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 201951,
            "range": "± 10271",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 21219270,
            "range": "± 303172",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3464824,
            "range": "± 24922",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1945458,
            "range": "± 16333",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_capped_x1000",
            "value": 3728854,
            "range": "± 33495",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_nested_capped_x1000",
            "value": 12092441,
            "range": "± 284363",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2064460,
            "range": "± 18491",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2175458,
            "range": "± 34874",
            "unit": "ns/iter"
          },
          {
            "name": "kv_incr_x100",
            "value": 41516120,
            "range": "± 1696379",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1426201,
            "range": "± 20294",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1633350,
            "range": "± 79211",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 11650,
            "range": "± 248",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 12366,
            "range": "± 98",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 16432,
            "range": "± 319",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 388354,
            "range": "± 3258",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_article",
            "value": 1237471,
            "range": "± 20055",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_large_page",
            "value": 100947627,
            "range": "± 1174601",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e09c9cac7b098228739d937011004185fa884aa8",
          "message": "fix(db): free the connection of a cancelled SQLite call at once (#302)\n\n* fix(db): open one shared in-memory database for `--db :memory:`\n\n`--db :memory:` failed on the first call (`no such table: main.lur_kv`):\nevery pooled connection opened its own private, empty in-memory\ndatabase, and under `lur serve` every VM's pool had another one.\nA shared-cache memory URI (`file:m?mode=memory&cache=shared`) hung a\nscript that called `lur.db.query` inside `lur.db.tx`: SQLite fails the\nreader with SQLITE_LOCKED, sqlx waits for the writer's transaction to\nend through unlock_notify, and the writer is the `tx` body waiting for\nthat same call. SQLite cannot see the cycle and `busy_timeout` does not\ncover it.\n\nEvery in-memory spelling (`:memory:`, `file::memory:`, a `file:` URI\nwith `mode=memory` or `vfs=memdb`, with or without `cache=shared`) now\nopens one SQLite `memdb` database. It is created per `RuntimeConfig`,\nshared by every pool, VM, request and cron run, and kept alive by a\nkeeper connection that runs no SQL. All connections still go through\nthe restricted pool options, the authorizer and the lockdown step.\n\n- The size is capped at `--memory` through SQLITE_FCNTL_SIZE_LIMIT\n  (clamped to what the allocator accepts, about 2 GiB). The limit is a\n  property of the database, so `PRAGMA max_page_count` cannot lift it.\n  This is the only new `unsafe` call (`memory.rs`).\n- A call made while the script's `db.tx` is open waits for the busy\n  timeout and then fails with `database is locked` instead of hanging\n  (about 5 s for a read, `kv.set` and `kv.delete`; about 25 s for the\n  writes that `retry_busy` repeats). `memdb` has no reader/writer\n  concurrency; the README and ARCHITECTURE say so.\n- `cache=shared` on a file database is refused at first use with a\n  clear error. It had the same hang and cannot be made to fail fast.\n- `RuntimeConfig` gains a public `memory_db` field, shared by every VM\n  built from one config. Embedders that build the struct without\n  `..Default::default()` must add it.\n- `StorageConfig` replaces the growing list of positional arguments of\n  `Shared::new` and `db::install`.\n\nTests (`tests/db_memory.rs`, 13, and unit tests in `memory.rs`) cover\nevery spelling, data outliving the connection that made it, separate\nconfigs staying separate, commit and rollback, the nested-call cases\nthrough the real CLI, the size cap, cross-VM visibility under `serve`,\nconcurrent writers, and an unchanged file database.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\nClaude-Session: https://claude.ai/code/session_01DLpzDER6spgK4GV4hqtJDY\n\n* fix(db): free the connection of a cancelled SQLite call at once\n\nA SQLite call can be cancelled by the deadline, a timeout or as a\n`lur.async.race` loser. The connection's abandon mark was read by the\nprogress handler and the commit hook only, and neither runs while SQLite\nwaits for the write lock. A cancelled statement or `BEGIN IMMEDIATE`\ntherefore kept its pool connection for the whole busy timeout (about\n5 s), and about ten of them made the database unusable for that long.\n\n- A busy handler of our own (`sqlite/busy.rs`) follows SQLite's default\n  back-off up to the same busy timeout, sleeps in 5 ms slices and gives\n  up as soon as the call is abandoned. Its state lives in\n  `sqlite3_set_clientdata`, so the connection owns it.\n- `PinnedTransaction::begin` now runs under the same watch, so a dropped\n  `db.tx` that is still waiting to start is abandoned too.\n- The progress handler looks every 10 VM instructions instead of 1000.\n  A statement that calls a slow function per row could keep running for\n  more than 1.5 s after it was cancelled. This costs about 2% on a\n  CPU-bound scan.\n\n`sqlite3_interrupt` is not used: it is not checked inside a busy handler\nand does nothing for a statement still queued for the worker thread.\n\nKnown limits, documented in README.md and ARCHITECTURE.md: a single\nbuilt-in function call (such as `randomblob` over hundreds of MB) cannot\nbe interrupted; a script that runs `PRAGMA busy_timeout = n` replaces\nthe handler for that connection, so a cancelled call can then hold it for\nup to `n`; and the pragma now reads back 0.\n\nTests: unit tests for the handler, the dropped `begin` and the check\ninterval, and `tests/db_lock_wait.rs` for cancelled writes, transactions\nand `kv` writes (file and in-memory), a waiter that is not cancelled,\n`serve` pool isolation and the CLI deadline. A `sqlite_calls` bench\ngroup is added.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\nClaude-Session: https://claude.ai/code/session_01DLpzDER6spgK4GV4hqtJDY\n\n* test(db): loosen the prompt-return bound in the lock wait tests\n\nA coverage build on CI took 507 ms against the 500 ms bound. A kept connection would cost the 5 s busy timeout, so 2.5 s still catches it.\n\nCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>\nClaude-Session: https://claude.ai/code/session_01DLpzDER6spgK4GV4hqtJDY\n\n---------\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-10T22:50:56+08:00",
          "tree_id": "4e3d7d097cc1f8b969be9d8c5643616b66508351",
          "url": "https://github.com/henry40408/lur/commit/e09c9cac7b098228739d937011004185fa884aa8"
        },
        "date": 1796914633264,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 398120,
            "range": "± 12309",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 5998,
            "range": "± 114",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 191414,
            "range": "± 1906",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 22686360,
            "range": "± 441103",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3535058,
            "range": "± 28000",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1970760,
            "range": "± 27536",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_capped_x1000",
            "value": 3923376,
            "range": "± 24064",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_nested_capped_x1000",
            "value": 12566893,
            "range": "± 170359",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1934673,
            "range": "± 13373",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2172323,
            "range": "± 35195",
            "unit": "ns/iter"
          },
          {
            "name": "kv_incr_x100",
            "value": 50273934,
            "range": "± 2982496",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1286941,
            "range": "± 13947",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1538444,
            "range": "± 119632",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 11623,
            "range": "± 160",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 12242,
            "range": "± 99",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 16497,
            "range": "± 214",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 304279,
            "range": "± 2737",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/file_db_query_x200",
            "value": 11445286,
            "range": "± 371349",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/file_db_exec_x200",
            "value": 11255856,
            "range": "± 170336",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/file_db_tx_x50",
            "value": 8611371,
            "range": "± 306848",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/file_kv_get_x200",
            "value": 10779467,
            "range": "± 330750",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/file_kv_set_x200",
            "value": 49611341,
            "range": "± 1474009",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/memory_db_query_x200",
            "value": 11051196,
            "range": "± 225255",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/memory_db_exec_x200",
            "value": 10819765,
            "range": "± 266121",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/memory_db_tx_x50",
            "value": 8370445,
            "range": "± 164837",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/memory_kv_get_x200",
            "value": 10872089,
            "range": "± 199657",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/memory_kv_set_x200",
            "value": 11523183,
            "range": "± 354615",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_article",
            "value": 1315827,
            "range": "± 27010",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_large_page",
            "value": 104414797,
            "range": "± 1319335",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "752ec5ca38206380f09f8fa587afa00ce52ea182",
          "message": "chore(deps): bump taiki-e/install-action (#303)\n\nBumps the github-actions group with 1 update: [taiki-e/install-action](https://github.com/taiki-e/install-action).\n\n\nUpdates `taiki-e/install-action` from 2.90.11 to 2.90.14\n- [Release notes](https://github.com/taiki-e/install-action/releases)\n- [Changelog](https://github.com/taiki-e/install-action/blob/main/CHANGELOG.md)\n- [Commits](https://github.com/taiki-e/install-action/compare/073e1fd0bc889c9aee68dbaaa927cde1b5653a83...b5eb9569a29786d1a546d194cfecdb4cb75a3814)\n\n---\nupdated-dependencies:\n- dependency-name: taiki-e/install-action\n  dependency-version: 2.90.14\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: github-actions\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-14T21:56:33+08:00",
          "tree_id": "f663b1499e83814b21b9f5b357969e6db2556007",
          "url": "https://github.com/henry40408/lur/commit/752ec5ca38206380f09f8fa587afa00ce52ea182"
        },
        "date": 1797256934877,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 177544,
            "range": "± 5229",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 3288,
            "range": "± 144",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 271219,
            "range": "± 20504",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 14020052,
            "range": "± 301608",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 2129181,
            "range": "± 158409",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1307281,
            "range": "± 82287",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_capped_x1000",
            "value": 2326737,
            "range": "± 130586",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_nested_capped_x1000",
            "value": 7485602,
            "range": "± 363324",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 1241874,
            "range": "± 47132",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2085464,
            "range": "± 31087",
            "unit": "ns/iter"
          },
          {
            "name": "kv_incr_x100",
            "value": 38065110,
            "range": "± 1252385",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1062688,
            "range": "± 38323",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1405994,
            "range": "± 53067",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 7171,
            "range": "± 305",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 7549,
            "range": "± 122",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 10993,
            "range": "± 215",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 322039,
            "range": "± 7510",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/file_db_query_x200",
            "value": 6524178,
            "range": "± 601461",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/file_db_exec_x200",
            "value": 6792966,
            "range": "± 209949",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/file_db_tx_x50",
            "value": 4735159,
            "range": "± 1016208",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/file_kv_get_x200",
            "value": 6819554,
            "range": "± 227824",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/file_kv_set_x200",
            "value": 33757480,
            "range": "± 694552",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/memory_db_query_x200",
            "value": 6114963,
            "range": "± 281560",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/memory_db_exec_x200",
            "value": 6144151,
            "range": "± 140868",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/memory_db_tx_x50",
            "value": 4613392,
            "range": "± 375368",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/memory_kv_get_x200",
            "value": 6410187,
            "range": "± 204347",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/memory_kv_set_x200",
            "value": 6919925,
            "range": "± 222425",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_article",
            "value": 710634,
            "range": "± 46482",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_large_page",
            "value": 56202196,
            "range": "± 3083685",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "2316687+henry40408@users.noreply.github.com",
            "name": "Heng-Yi Wu",
            "username": "henry40408"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "91d035b8ff199654f028a6be99398be7a8d6991c",
          "message": "chore: group scraper and its shared crates in Dependabot (#305)\n\nselectors 0.43 was released before scraper, which still requires ^0.41, so the catch-all cargo group PRs failed to compile and held back unrelated updates. Put scraper, cssparser, ego-tree, html5ever and selectors in their own group above the catch-all so a mismatch only fails that group's PR.\n\nCo-authored-by: Claude Sonnet 5.5 <noreply@anthropic.com>",
          "timestamp": "2026-12-14T23:27:33+08:00",
          "tree_id": "f58073fc0f0f98e943e9cd0f7ae92b4e28e0aa65",
          "url": "https://github.com/henry40408/lur/commit/91d035b8ff199654f028a6be99398be7a8d6991c"
        },
        "date": 1797262427430,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 405202,
            "range": "± 7450",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 6047,
            "range": "± 93",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 192202,
            "range": "± 1880",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 20119980,
            "range": "± 294550",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3548194,
            "range": "± 55365",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 1990315,
            "range": "± 39039",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_capped_x1000",
            "value": 3964163,
            "range": "± 47934",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_nested_capped_x1000",
            "value": 12638677,
            "range": "± 73814",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2036268,
            "range": "± 10310",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2176790,
            "range": "± 37138",
            "unit": "ns/iter"
          },
          {
            "name": "kv_incr_x100",
            "value": 52368390,
            "range": "± 2891200",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1342878,
            "range": "± 22840",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1511352,
            "range": "± 19862",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 11658,
            "range": "± 125",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 12283,
            "range": "± 183",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 16381,
            "range": "± 175",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 303857,
            "range": "± 3352",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/file_db_query_x200",
            "value": 11223596,
            "range": "± 154899",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/file_db_exec_x200",
            "value": 11240764,
            "range": "± 379369",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/file_db_tx_x50",
            "value": 8363439,
            "range": "± 220082",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/file_kv_get_x200",
            "value": 10729771,
            "range": "± 278467",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/file_kv_set_x200",
            "value": 46854557,
            "range": "± 2479466",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/memory_db_query_x200",
            "value": 10891577,
            "range": "± 173987",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/memory_db_exec_x200",
            "value": 10592050,
            "range": "± 221692",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/memory_db_tx_x50",
            "value": 8271980,
            "range": "± 118562",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/memory_kv_get_x200",
            "value": 10550307,
            "range": "± 340441",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/memory_kv_set_x200",
            "value": 12031086,
            "range": "± 337320",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_article",
            "value": 1324413,
            "range": "± 24962",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_large_page",
            "value": 101331472,
            "range": "± 880966",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "49699333+dependabot[bot]@users.noreply.github.com",
            "name": "dependabot[bot]",
            "username": "dependabot[bot]"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f42770d406d68f3ef07f29fef5ef5f26cea454e6",
          "message": "chore(deps): bump the cargo group across 1 directory with 5 updates (#307)\n\nBumps the cargo group with 5 updates in the / directory:\n\n| Package | From | To |\n| --- | --- | --- |\n| [ammonia](https://github.com/rust-ammonia/ammonia) | `4.2.5` | `4.2.6` |\n| [getrandom](https://github.com/rust-random/getrandom) | `0.4.3` | `0.4.4` |\n| [jiff](https://github.com/BurntSushi/jiff) | `1.0.3` | `1.1.0` |\n| [serde_json](https://github.com/serde-rs/json) | `1.0.154` | `1.0.157` |\n| [sha2](https://github.com/RustCrypto/hashes) | `0.11.1` | `0.11.3` |\n\n\n\nUpdates `ammonia` from 4.2.5 to 4.2.6\n- [Release notes](https://github.com/rust-ammonia/ammonia/releases)\n- [Changelog](https://github.com/rust-ammonia/ammonia/blob/master/CHANGELOG.md)\n- [Commits](https://github.com/rust-ammonia/ammonia/compare/v4.2.5...v4.2.6)\n\nUpdates `getrandom` from 0.4.3 to 0.4.4\n- [Changelog](https://github.com/rust-random/getrandom/blob/master/CHANGELOG.md)\n- [Commits](https://github.com/rust-random/getrandom/compare/v0.4.3...v0.4.4)\n\nUpdates `jiff` from 1.0.3 to 1.1.0\n- [Changelog](https://github.com/BurntSushi/jiff/blob/master/CHANGELOG.md)\n- [Commits](https://github.com/BurntSushi/jiff/compare/1.0.3...1.1.0)\n\nUpdates `serde_json` from 1.0.154 to 1.0.157\n- [Release notes](https://github.com/serde-rs/json/releases)\n- [Commits](https://github.com/serde-rs/json/compare/v1.0.154...v1.0.157)\n\nUpdates `sha2` from 0.11.1 to 0.11.3\n- [Commits](https://github.com/RustCrypto/hashes/compare/sha2-v0.11.1...sha2-v0.11.3)\n\n---\nupdated-dependencies:\n- dependency-name: ammonia\n  dependency-version: 4.2.6\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n- dependency-name: getrandom\n  dependency-version: 0.4.4\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n- dependency-name: jiff\n  dependency-version: 1.1.0\n  dependency-type: direct:production\n  update-type: version-update:semver-minor\n  dependency-group: cargo\n- dependency-name: serde_json\n  dependency-version: 1.0.157\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n- dependency-name: sha2\n  dependency-version: 0.11.3\n  dependency-type: direct:production\n  update-type: version-update:semver-patch\n  dependency-group: cargo\n...\n\nSigned-off-by: dependabot[bot] <support@github.com>\nCo-authored-by: dependabot[bot] <49699333+dependabot[bot]@users.noreply.github.com>",
          "timestamp": "2026-12-14T23:53:02+08:00",
          "tree_id": "c5d2789c0a25eacb6a79421a9cb07f967d9134d8",
          "url": "https://github.com/henry40408/lur/commit/f42770d406d68f3ef07f29fef5ef5f26cea454e6"
        },
        "date": 1797263998250,
        "tool": "cargo",
        "benches": [
          {
            "name": "vm_cold_start",
            "value": 408354,
            "range": "± 14876",
            "unit": "ns/iter"
          },
          {
            "name": "trivial_script",
            "value": 6075,
            "range": "± 55",
            "unit": "ns/iter"
          },
          {
            "name": "compute_loop_hook_overhead",
            "value": 194256,
            "range": "± 1740",
            "unit": "ns/iter"
          },
          {
            "name": "async_map_20k_limit_64",
            "value": 21854654,
            "range": "± 525901",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_x1000",
            "value": 3706181,
            "range": "± 40467",
            "unit": "ns/iter"
          },
          {
            "name": "async_race_small_x1000",
            "value": 2067950,
            "range": "± 18455",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_small_capped_x1000",
            "value": 4120817,
            "range": "± 23522",
            "unit": "ns/iter"
          },
          {
            "name": "async_all_nested_capped_x1000",
            "value": 13123760,
            "range": "± 105792",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_hit_x1000",
            "value": 2064316,
            "range": "± 108301",
            "unit": "ns/iter"
          },
          {
            "name": "state_fetch_concurrent_miss_x16",
            "value": 2197852,
            "range": "± 50058",
            "unit": "ns/iter"
          },
          {
            "name": "kv_incr_x100",
            "value": 52485439,
            "range": "± 2488463",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_wrap_generator_10k",
            "value": 1553561,
            "range": "± 23879",
            "unit": "ns/iter"
          },
          {
            "name": "coroutine_resume_10k",
            "value": 1488256,
            "range": "± 15816",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_0_globals",
            "value": 11498,
            "range": "± 375",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_10_globals",
            "value": 12086,
            "range": "± 196",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_100_globals",
            "value": 16382,
            "range": "± 95",
            "unit": "ns/iter"
          },
          {
            "name": "serve_dispatch_global_loop_10k",
            "value": 308109,
            "range": "± 3371",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/file_db_query_x200",
            "value": 12447392,
            "range": "± 144340",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/file_db_exec_x200",
            "value": 12290352,
            "range": "± 261354",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/file_db_tx_x50",
            "value": 9062371,
            "range": "± 322471",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/file_kv_get_x200",
            "value": 11832019,
            "range": "± 272722",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/file_kv_set_x200",
            "value": 52227597,
            "range": "± 2122612",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/memory_db_query_x200",
            "value": 11959818,
            "range": "± 197289",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/memory_db_exec_x200",
            "value": 12519685,
            "range": "± 641819",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/memory_db_tx_x50",
            "value": 9023074,
            "range": "± 174727",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/memory_kv_get_x200",
            "value": 11615765,
            "range": "± 286862",
            "unit": "ns/iter"
          },
          {
            "name": "sqlite_calls/memory_kv_set_x200",
            "value": 12640432,
            "range": "± 105136",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_article",
            "value": 1282957,
            "range": "± 16635",
            "unit": "ns/iter"
          },
          {
            "name": "html_sanitize_large_page",
            "value": 103836866,
            "range": "± 1530470",
            "unit": "ns/iter"
          }
        ]
      }
    ]
  }
}