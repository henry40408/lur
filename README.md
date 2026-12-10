# lur

> A small, sandboxed Lua runtime written in Rust.

[![CI](https://github.com/henry40408/lur/actions/workflows/ci.yml/badge.svg)](https://github.com/henry40408/lur/actions/workflows/ci.yml)
[![codecov](https://codecov.io/gh/henry40408/lur/graph/badge.svg)](https://codecov.io/gh/henry40408/lur)
[![Release](https://img.shields.io/github/v/release/henry40408/lur)](https://github.com/henry40408/lur/releases/latest)
[![License](https://img.shields.io/github/license/henry40408/lur)](LICENSE.txt)
[![Rust toolchain](https://img.shields.io/badge/dynamic/toml?url=https://raw.githubusercontent.com/henry40408/lur/main/rust-toolchain.toml&query=$.toolchain.channel&label=rust%20toolchain&logo=rust)](https://www.rust-lang.org/)
[![Docker](https://img.shields.io/badge/docker-ghcr.io-blue.svg)](https://ghcr.io/henry40408/lur)
[![Casual Maintenance Intended](https://casuallymaintained.tech/badge.svg)](https://casuallymaintained.tech/)
[![Vibe Coded](https://img.shields.io/badge/vibe_coded-Claude-d97757?logo=anthropic&logoColor=white)](https://claude.com/claude-code)

Write automation and services in [Luau](https://luau.org/); `lur` runs them behind a
capability sandbox. One binary, two modes:

- **one-shot** — `lur script.lua` runs a script once and exits (glue, ETL, cron jobs).
- **server** — `lur serve app.lua` runs a long-lived HTTP service with scheduled jobs.

## Design principles

- **Sandboxed always.** Scripts may be semi-trusted or untrusted, so every side effect
  goes through a capability policy.
- **Secure by default.** The default `strict` profile grants no filesystem, network,
  environment, or private-IP access.
- **One core.** Both modes share the sandboxed Luau VM, the `lur.*` host modules, the
  policy layer, and a tokio async core.

## Install

Requires a Rust toolchain (edition 2024).

```sh
git clone https://github.com/henry40408/lur
cd lur
cargo build --release   # binary at ./target/release/lur
```

### Docker

A multi-arch (`linux/amd64`, `linux/arm64`) image on GHCR: a static musl binary on
`distroless/static` (CA certificates, non-root, no shell). `:main` tracks `main`;
releases publish `:X.Y.Z`, `:X.Y`, and `:latest`.

`lur --version` reports the release tag, `<ref>-<short-sha>` (e.g. `main-1a2b3c4`) for
`:main`, `git describe` for a local build, or `dev` as a last resort.

```sh
docker run --rm ghcr.io/henry40408/lur:latest --version

# mount the script; grant capabilities with the usual flags
docker run --rm -v "$PWD/app.lua:/app.lua:ro" \
  ghcr.io/henry40408/lur:latest --allow-net example.com /app.lua
```

Build locally (cross-compiles via `cargo-zigbuild`, no qemu):

```sh
LOAD=true PLATFORMS=linux/amd64 ./scripts/docker-build.sh   # single arch into local docker
./scripts/docker-build.sh                                   # validate both arches
```

## Quick Start

### One-shot

```lua
-- hello.lua
lur.stdout.write("hello, " .. (lur.args.positional[1] or "world") .. "\n")
```

```sh
lur hello.lua there          # → hello, there
```

### Server

```lua
-- app.lua
lur.serve.http("GET", "/health", function(req)
  return { status = 200, body = "ok" }
end)

lur.serve.cron("0 */5 * * * *", function()
  lur.log.info("tick every 5 minutes")
end)
```

```sh
lur serve app.lua
```

## The sandbox

Every capability is denied until a policy grants it. Two profiles set the baseline:

| Profile | Filesystem | Network | Env | Private IPs |
| --- | --- | --- | --- | --- |
| `strict` *(default)* | none | none | none | denied |
| `loose` (`-A`) | full | any host | all | allowed |

`os.execute`, `io`, `loadfile`/`dofile`, and `package` are absent; `require`, `getfenv`,
`setfenv`, and `loadstring` are removed (they would reach the writable global
environment). `string`, `table`, `math`, `bit32`, `utf8`, and `coroutine` remain (a `lur.*` call that waits cannot run inside a coroutine; see
[`lur.async`](#lurasync)). Globals
and the whole `lur.*` tree (nested tables included) are frozen, so scripts cannot monkeypatch
`lur.*`; in server mode every request/job starts from the globals `app.lua` left at load
(see [Server mode](#server-mode-lur-serve)).

## CLI reference

```
lur <script.lua> [SCRIPT_ARGS...]      # one-shot
lur serve <app.lua> [FLAGS]            # server
lur docs                               # print the embedded usage guide
```

Scripts are Luau source text; precompiled bytecode is refused.

`SIZE` takes a binary (×1024) suffix: bare/`b`, `k`/`kb`, `m`/`mb`, `g`/`gb` (e.g.
`256m`). `DURATION` takes `ms`, `s` (or bare), `m` (minutes), `h` (e.g. `500ms`, `2m`).

### Common flags

| Flag | Value | Default | Description |
| --- | --- | --- | --- |
| `--strict` | — | (default) | Deny-by-default profile. Conflicts with `--loose`. |
| `--loose`, `-A`/`--allow-all` | — | | Permissive profile (full access). |
| `--allow-fs-read` | PATH | | Add a readable root (repeatable). |
| `--allow-fs-write` | PATH | | Add a writable root (repeatable). |
| `--allow-fs` | PATH | | Add a read + write root (repeatable). |
| `--allow-env` | NAME | | Allow reading an environment variable (repeatable). |
| `--allow-net` | HOST | | Allow a host or `host:port` (repeatable); see [Network rules](#network-rules). |
| `--allow-private` | — | off | Permit loopback/private/link-local/CGNAT/multicast and cloud-metadata addresses, incl. IPv6 forms embedding them (SSRF guard off). |
| `--memory` | SIZE | `256m` | Per-VM memory cap, on the Lua heap and again on [what is held outside it](#memory); `0` = unlimited. |
| `--max-http-body` | SIZE | `16m` | Cap on a buffered `lur.http` response body. |
| `--http-cache-max-entries` | N | `1024` | Cap on cached `lur.http` responses; least recently used are evicted; `0` = unlimited. |
| `--http-cache-max-bytes` | SIZE | `64m` | Cap on the total size of cached `lur.http` responses; `0` = unlimited. |
| `--replacer-max-bytes` | SIZE | `64m` | Cap on live `lur.text.replacer` size: per VM for unkeyed replacers, per process for `opts.key` ones; over it the call raises; `0` = unlimited. |
| `--state-max-entries` | N | `0` | Cap on `lur.state` entries; only `evictable` ones are dropped for room, otherwise the write raises; `0` = unlimited. |
| `--state-max-bytes` | SIZE | `0` | Cap on the total size of `lur.state`; same rule; `0` = unlimited. |
| `--max-concurrency` | N (>= 1) | unbounded | Cap on running `lur.async.*` tasks per VM; a task waiting for the tasks of a combinator call (`all`, `map`, ...) of its own is not running. |
| `--db` | PATH or URL | | SQLite file, `:memory:` (an [in-memory database](#storage-requires---db)) or `postgres://`/`postgresql://` URL backing `lur.db` / `lur.kv`. |
| `--config` | FILE | | Load a specific config file. Conflicts with `--no-config`. |
| `--no-config` | — | | Ignore all config — pure strict, zero grants. |

### Memory

`--memory` caps each VM's Lua heap. A second budget of the same size covers what `lur`
holds for that VM outside the heap, so a VM may take about twice `--memory`:

- documents parsed by `lur.html` (their text, and a cached tree for each) and `lur.xml`,
  for as long as the script can reach them;
- the markup `html()` and `inner_html()` write out, while they write;
- the tree `lur.html.sanitize` works on and the markup it returns, while it runs. HTML can
  make that tree far larger than its source: formatting elements left open are opened again
  in each block that follows. The page is parsed once beforehand, to count the tree;
- the copies made while `lur.json.encode` (also behind JSON request and response bodies)
  and `lur.feed` run;
- the tasks of a running `lur.async` combinator given more than 16 of them, roughly 600
  bytes each; `map`'s `limit` or `--max-concurrency` brings that down to about 100 bytes
  for each task still waiting its turn;
- the error messages `lur.async.any` and `settled` hold for failed tasks.

These sizes are estimates, usually several times the size of the input for markup made of
many small elements. A call that would go over the budget first collects garbage, and then
fails like any other allocation over the cap.

An [in-memory `--db` database](#storage-requires---db) is outside both budgets. It is one
database for the process, and `--memory` caps its size (with `--memory 0`, SQLite's own limit
of 1 GiB applies; a larger `--memory` is held to just under 2 GiB).

### One-shot only

| Flag | Value | Default | Description |
| --- | --- | --- | --- |
| `--timeout` | DURATION | none | Wall-clock limit. |

Exit status: the script's top-level `return` sets it (a number as-is, `nil`/`false` →
`1`, otherwise or no return → `0`); an uncaught error → `1`; timeout → `124`; exceeding
`--memory` → `137`; unreadable script or bad flags/config → `2`.

If the process is still running one second after `--timeout`, for example blocked writing
output that nothing reads, it is ended with `124` within about another second. Output not
yet written by then may be lost.

### Server only

| Flag | Value | Default | Description |
| --- | --- | --- | --- |
| `--bind` | ADDR | `127.0.0.1:8080` | Listener address (env `BIND`; the container image sets `0.0.0.0:8080`). |
| `--pool-size` | N | CPU count | Pre-warmed VMs; caps concurrent requests. |
| `--timeout` | DURATION | none | Limit on a request's wait for a free VM, and again on its handler, which covers the reading of the table it returns; exceeding either → `503`. |
| `--client-timeout` | DURATION | `30s` | How long a client may stall before it is disconnected (see [Server mode](#server-mode-lur-serve)); `0` = no limit. |
| `--max-body` | SIZE | none | Max request body; larger → `413`. |
| `--shutdown-grace` | DURATION | `10s` | Drain window on `SIGTERM`/`SIGINT`. |
| `--log-format` | `full`/`compact`/`pretty`/`json` | `full` | Log format (env `LOG_FORMAT`). Filter with `RUST_LOG` (default `error,lur=info`). |

### Config file

Without `--config`/`--no-config`, `lur` reads `$XDG_CONFIG_HOME/lur/config` (else
`~/.config/lur/config`) if it exists. TOML:

```toml
default_profile = "strict"   # or "loose"

[allow]
net      = ["api.github.com", "10.0.0.5:6379"]
fs_read  = ["~/data", "/var/log"]
fs_write = ["~/out"]
env      = ["API_KEY", "DEBUG"]
```

Each `[allow]` value is an array of strings, and each `fs_read` or `fs_write` entry is an
absolute path, `~`, or a path starting with `~/`. A value of the wrong type or a relative
path is a startup error under any profile; a relative path given as a flag still resolves
against the working directory. An unknown key, at the top level or in `[allow]`, is a startup
error too, so a misspelled grant (`fs_raed`) fails loudly instead of granting nothing.

`XDG_CONFIG_HOME` and `HOME` count only when they hold an absolute path; an empty or
relative value is ignored, so `lur` never picks up a config from the working directory
through them.

The profile is last-wins (`--strict`/`--loose`/`-A` override `default_profile`);
allowlists are additive (config ∪ flags). A leading `~` in config paths expands to `$HOME`.
When the allowlists are used (not under `loose`), startup also fails on an fs path that does
not exist, on a `~` path if `HOME` holds no absolute path, and on an env name containing `=`.

### Network rules

A rule is `host`, `host:port`, an IPv6 address (`::1`, `[::1]`, `[::1]:port`), or `*` /
`*:port` for any host. A bare IPv6 address is read whole (`::1:8080` is an address), so put
brackets around it to add a port. Startup fails (exit `2`) on a rule that could never mean
what it says: a port outside 0–65535, a URL or path, a partial wildcard such as
`*.example.com`, or a host spelled differently from how a request URL reports it, letter
case aside (write `127.0.0.1`, not `127.1`, and punycode, not non-ASCII). Under the `loose`
profile every host is allowed and rules are not read.

## Lua API

Everything lives under the `lur` global. Failures, including policy denials, raise a
Lua error (catch with `pcall`); the exception is `lur.env`, which returns `nil` for denied
and unset alike. Every `lur.*` table is read-only.

Sections: [Data & I/O](#data--io) · [Validation](#validation-lurvalidate) ·
[Capabilities](#capabilities-policy-gated) · [Storage](#storage-requires---db) ·
[Concurrency](#concurrency) · [Server mode](#server-mode-lur-serve) ·
[Diagnostics](#diagnostics)

### Data & I/O

| Module | Purpose |
| --- | --- |
| [`lur.null`](#lurnull) | sentinel for JSON `null` / SQL `NULL` |
| [`lur.json`](#lurjson) | encode / decode JSON |
| [`lur.base64`](#lurbase64) | base64 encode / decode |
| [`lur.crypto`](#lurcrypto) | digests, HMAC, hex, random bytes |
| [`lur.cookie`](#lurcookie) | `Cookie` / `Set-Cookie` helpers |
| [`lur.time`](#lurtime) | clocks, parsing and formatting |
| [`lur.url`](#lururl) | URL parse / join / query strings |
| [`lur.charset`](#lurcharset) | non-UTF-8 text |
| [`lur.text`](#lurtext) | many-to-many literal replacement |
| [`lur.html`](#lurhtml) | HTML parse, CSS selectors, sanitize |
| [`lur.xml`](#lurxml) | XML parse, slash-path selection |
| [`lur.feed`](#lurfeed) | RSS / Atom / JSON Feed output |
| [`lur.log`](#lurlog), [`lur.stdin`](#lurstdin), [`lur.stdout`](#lurstdout), [`lur.args`](#lurargs) | process I/O |

#### `lur.null`

Sentinel distinct from `nil` (which means *absent*); round-trips JSON `null` and SQL
`NULL`.

#### `lur.json`

| Call | Returns |
| --- | --- |
| `encode(value)` | string |
| `decode(text, opts?)` | value |

- JSON `null` decodes to `lur.null`; strings must be UTF-8 (base64 binary first).
- `decode(text, { null = "drop" })` omits object keys whose value is `null` and removes
  `null` array elements (compacting the array); `"keep"` is the default, and a bare
  top-level `null` stays `lur.null`.

#### `lur.base64`

`encode(bytes) → string`, `decode(text) → bytes`.

#### `lur.crypto`

| Call | Returns | Notes |
| --- | --- | --- |
| `sha256` / `sha512` / `sha1` / `md5(data)` | bytes | `sha1`/`md5` are for legacy interop only |
| `hmac_sha256` / `hmac_sha512` / `hmac_sha1(key, msg)` | bytes | |
| `hex.encode(bytes)` / `hex.decode(text)` | string / bytes | |
| `random_bytes(n)` | bytes | OS CSPRNG |
| `constant_eq(a, b)` | bool | timing-safe |

Digests are raw bytes.

```lua
print(lur.crypto.hex.encode(lur.crypto.sha256("hello")))
```

#### `lur.cookie`

| Call | Returns | Notes |
| --- | --- | --- |
| `parse(header)` | `{ name = value, … }` | reads a `Cookie` header |
| `serialize(name, value, opts?)` | string | builds one `Set-Cookie` value (no prefix) |

- `parse` is lenient: malformed segments are skipped, a later duplicate wins, nothing is
  decoded.
- `serialize` options:

  | Option | Type |
  | --- | --- |
  | `domain`, `path`, `expires` | string |
  | `max_age` | integer seconds |
  | `secure`, `http_only` | boolean |
  | `same_site` | `"Strict"` / `"Lax"` / `"None"` |

- An invalid name, a value with `;`/CR/LF, or `same_site="None"` without `secure=true`
  raises.
- Format `expires` with `os.date("!%a, %d %b %Y %H:%M:%S GMT", t)`.

```lua
print(lur.cookie.serialize("sid", "abc", { path = "/", http_only = true, max_age = 3600 }))
```

#### `lur.time`

Integer milliseconds throughout (divide by `1000` for `os.date`). Malformed input raises.

| Call | Returns | Notes |
| --- | --- | --- |
| `now_ms()` | epoch ms | Unix time |
| `monotonic_ms()` | ms | for elapsed-time differences |
| `parse_rfc3339(text)` | epoch ms | a UTC offset such as `Z` is required |
| `parse_http_date(text)` | epoch ms | |
| `parse_rfc2822(text)` | epoch ms | honors the offset in the text |
| `format_rfc3339(ms, tz?)` | string | |
| `format_rfc2822(ms, tz?)` | string | |
| `format(ms, strftime, tz?)` | string | |
| `parse(text, fmt?, tz?)` | epoch ms | see below |
| `try_parse(text, fmt?, tz?)` | epoch ms or `nil` | `parse` that returns `nil` for unparseable (or `nil`) text; a bad `fmt` or `tz` still raises |

- `tz` is an IANA name (`"Asia/Taipei"`), a fixed offset (`"+08:00"`), or `nil`/`"UTC"`.
- `parse` without `fmt` accepts RFC 3339, RFC 2822, HTTP-date, then
  `YYYY-MM-DD[ T]HH:MM[:SS[.f]]` and `YYYY/MM/DD[ HH:MM[:SS]]`; wall-clock text with no
  offset is read in `tz`.
- A local time in a DST gap raises; in an overlap the earlier instant wins.

```lua
local ms = lur.time.parse("2024-03-01 12:00", nil, "Asia/Taipei")
print(lur.time.format_rfc3339(ms, "+08:00"))
```

#### `lur.url`

| Call | Returns | Notes |
| --- | --- | --- |
| `parse(url)` | `{ href, scheme, host?, port?, username?, password?, path, query?, fragment? }` | `port` only when explicit and non-default; an invalid URL raises |
| `join(base, relative)` | string | resolves relative links; `base` must be absolute |
| `encode_query(table)` | string | keys sorted; an array value repeats the key; string, number and boolean values |
| `decode_query(text)` | table | leading `?` optional, last duplicate wins, `+` is a space |

```lua
print(lur.url.join("https://example.com/a/b", "../c?x=1"))
print(lur.url.encode_query({ b = 2, a = { "x", "y" } }))
```

#### `lur.charset`

For non-UTF-8 pages (Big5, GBK, Shift_JIS, … via `encoding_rs`, WHATWG labels).

| Call | Returns |
| --- | --- |
| `decode(bytes, hint?)` | string |
| `encode(text, label)` | bytes |

- `hint` is a charset label or a whole `Content-Type` value.
- Precedence: BOM, then `hint`, then a `<meta charset>` in the first 1 KiB, then UTF-8.
- Invalid bytes become U+FFFD; an unknown label raises.
- `encode` writes unmappable characters as `&#NNN;` and refuses UTF-16.

#### `lur.text`

| Call | Returns |
| --- | --- |
| `replacer(pairs, opts?)` | replacer |
| `replacer:replace(s)` | string |

- `pairs` is an array of `{ old, new }` strings. It is not tied to any dictionary format;
  parse your own file into pairs.
- One left-to-right pass over `s`: matches never overlap and replaced text is not
  rescanned. Unmatched bytes (invalid UTF-8 included) pass through unchanged.
- `opts.match`: `"first"` (default, Go `strings.NewReplacer`) picks the pair listed first
  among those matching at a position; `"longest"` picks the longest `old`. A repeated `old`
  keeps its first pair. An empty `old` inserts `new` between *bytes* (it splits multi-byte characters;
  under `"longest"` only where nothing longer matches).
- `opts.key`: replacers built with the same key share one matcher across the pool; later
  `pairs` are ignored, and a different `#pairs` or `match` raises. Without a key each VM
  builds its own, released by GC.
- Size is capped by `--replacer-max-bytes`; over it the call raises (nothing is evicted).
  `replace` raises rather than build output past the VM `--memory` cap or run past the deadline.
- Keep request-specific pairs out of a shared key: which `pairs` define a key can depend on
  garbage-collection timing.

#### `lur.html`

`parse(html) → doc`. Invalid UTF-8 is replaced; decode other encodings with `lur.charset`
first. Parsing follows the HTML5 algorithm, so `<td>` outside a `<table>` is dropped.

Nodes (the doc and its elements) share these methods; call them with `:`.

| Method | Returns | Notes |
| --- | --- | --- |
| `select(css)` | array | descendants only |
| `select_one(css)` | node or `nil` | descendants only; for both, an invalid selector raises |
| `text(opts?)` | string | `{ trim = true }` strips surrounding whitespace; `lur.html` only |
| `text(css)` | string or `nil` | shorthand for `select_one(css):text()`; `nil` when nothing matches |
| `html()`, `inner_html()`, `tag()` | string | |
| `attr(name)` | string or `nil` | |
| `attrs()` | table | |
| `parent()` | node or `nil` | `nil` for the document and the root element |
| `children()` | array | elements only |

A selector using `:has` raises on a document whose elements, `<html>` and `<body>`
included, nest more than 1024 deep.

`lur.html.sanitize(html, opts?) → string` strips scripts, styles, event handlers and unsafe
URLs with `ammonia`'s allowlist.

- Only `http`, `https` and `mailto` links survive, and links get
  `rel="noopener noreferrer"`.
- `opts.base` (absolute `http` or `https` URL; anything else raises) resolves relative
  `href`/`src`; without it they are kept as written.
- Broken markup is repaired.

```lua
local doc = lur.html.parse('<ul><li class="a">one</li><li>two</li></ul>')
print(doc:text("li.a"), #doc:select("li"))
print(lur.html.sanitize('<a href="javascript:x" onclick="y">hi</a><script>1</script>'))
```

#### `lur.xml`

`parse(xml) → doc`. Same node methods as `lur.html` (`select`, `select_one`, `text`,
`tag`, `attr`, `attrs`, `parent`, `children`) but selection takes a slash path.

| Path | Meaning |
| --- | --- |
| `a/b` | children |
| `//a` | descendants (also mid-path) |
| `*` | any name |

- Results are in document order and deduplicated.
- Names match exactly as written (`dc:creator`); namespaces are not resolved.
- Malformed XML raises with line/column.
- Unknown entities such as `&nbsp;` are kept as text; `DOCTYPE` is ignored, so custom
  entities are not expanded.
- A BOM or the declaration's `encoding` selects the charset; otherwise invalid UTF-8 is
  replaced.

```lua
local doc = lur.xml.parse("<r><a>1</a><b><a>2</a></b></r>")
print(#doc:select("//a"), doc:select_one("r/a"):text())
```

#### `lur.feed`

`rss(meta, items)`, `atom(meta, items)`, `json(meta, items)` → string (RSS 2.0 / Atom 1.0 /
JSON Feed 1.1).

| Field | Where | Notes |
| --- | --- | --- |
| `title` | `meta`, item | required |
| `feed_url`, `description`, `language`, `updated` | `meta` | optional |
| `link`, `id` | `meta` | optional (see format requirements below) |
| `guid`, `link` | item | optional (see format requirements below) |
| `date`, `updated`, `summary`, `content` (HTML), `author` | item | optional |
| `categories` | item | array of strings |
| `enclosure` | item | `{ url, type?, length? }` |

- Dates are epoch ms.
- RSS needs `meta.link`; Atom needs `meta.id` or `meta.link`; Atom/JSON items need `guid`
  or `link`.
- XML is escaped and characters illegal in XML 1.0 are dropped.
- An optional third argument `{ skip_invalid = true }` skips items whose `title` is missing
  (these raise by default) and also drops empty or blank titles, which are accepted by
  default; other item errors still raise.

```lua
print(lur.feed.rss(
  { title = "Blog", link = "https://example.com/" },
  { { title = "Hello", link = "https://example.com/1", date = lur.time.now_ms() } }
))
```

#### `lur.log`

`info`/`warn`/`error(msg)` write `<level>: <msg>\n` to stderr (stdout is the data channel).

#### `lur.stdin`

`read()` drains all bytes, `read(n)` reads up to `n` (`nil` at EOF), `lines()` iterates
newline-stripped lines. Under a time limit, a read still waiting for input when the limit
passes raises.

#### `lur.stdout`

`write(bytes)`, `flush()`. Raw bytes, no implicit newline.

#### `lur.args`

`positional` (1-indexed array) and `flags` (`--name value`/`--name=value` → `"value"`,
bare `--flag` → `true`). Read-only, like every `lur.*` table; copy into a local table to
modify.

### Validation (`lur.validate`)

Validate and convert untrusted input (query strings, JSON bodies) with small composable
schemas. Pure compute, no policy, same in one-shot and serve mode. The result is always a
new table; the input is never modified.

#### Entry points

| Call | Returns | On failure |
| --- | --- | --- |
| `parse(schema, value)` | converted value | raises `err` |
| `try(schema, value)` | `true, converted` or `false, err` | returns the same `err` |

#### Schemas

`opts` is always optional.

| Schema | Options | Accepts |
| --- | --- | --- |
| `str{ … }` | `pattern?`, `min_len?`, `max_len?`, `default?` | strings only (numbers are not coerced); `pattern` is a Lua pattern as in `string.find`, unanchored; lengths count characters |
| `int{ … }` | `min?`, `max?`, `default?`, `clamp?` | a number with an integral value, or a string that is strictly `-?%d+`; \|n\| must be <= 2^53 |
| `number{ … }` | `min?`, `max?`, `default?`, `clamp?` | finite numbers only; strings must be decimal floats |
| `bool{ … }` | `default?` | a boolean, or the strings `"true"` / `"false"` |
| `one_of{ … }` | the allowed values | strict equality over strings / numbers / booleans |
| `list(item, opts?)` | `min_items?`, `max_items?` | an array whose items match `item` |
| `object(fields, opts?)` | `strict?` | a table whose fields match `fields` |
| `optional(schema)` | | `schema`, or an absent value |
| `function(value) → value` | | a plain function is a schema anywhere one is accepted; raising rejects (the message, minus its position, becomes the issue message) |

- `clamp = true` clamps into `[min, max]` instead of failing.
- Unknown `object` keys are dropped; `strict = true` makes them issues.
- Bad arguments (unknown option, `min > max`) raise `lur.validate.<fn>: …`.
- Schemas nest at most 64 levels.

#### Missing values and defaults

- Values are required unless wrapped in `optional(...)` or given a `default` (which fills
  a missing value as-is).
- For `int`/`number`/`bool`, `""` counts as missing, so `?limit=` falls back to the default.
- `optional(x)` only waives "required": an inner `default` still fills.
- A `lur.null` (JSON `null`) given for an object field or the root counts as absent:
  `optional` yields `nil`, `default` fills, and a required value reports `is required`.
  Function validators still receive the raw `lur.null`, and `null` list items are not
  absent (they fail normally).
- `default` values are returned as given, not checked against `min`/`max`/`pattern`.
- A function validator's result is used as is, so returning (or mutating) its input table
  aliases it — the input is not deep-copied there.

#### Errors

On failure `err` is a table:

```lua
{ kind = "validation", message = "…", issues = { { path = "a.b[2].c", message = "…" }, … } }
```

- All issues are collected; paths read `a.b[2].c`, the root is `""`.
- At most 100 issues are kept, then `truncated = true`.
- `tostring(err)` is `message`, an uncaught one prints that message, and it is catchable
  with `pcall`.
- Raised inside a `lur.async` task it stays a table: `pcall` around `all`/`race`/`map`
  gets it, and `settled` puts it in `err` (see [`lur.async`](#lurasync)).

#### Examples

```lua
local v = lur.validate
local q = v.parse(v.object({
  q = v.str({ min_len = 1 }),
  limit = v.int({ min = 1, max = 100, default = 20 }),
}), { q = "luau", limit = "5" })           -- { q = "luau", limit = 5 }
print(q.q, q.limit)
```

```lua
local v = lur.validate
local ok, err = v.try(v.int({ max = 10 }), "11")
print(ok, err.issues[1].message)           -- false   must be <= 10
```

### Capabilities (policy-gated)

#### `lur.fs`

`read(path) → bytes`, `write(path, bytes)`.

- Paths are canonicalized before the allowlist check, defeating `..` and symlink escapes.
- Files are opened confined to the granted root, so a symlink swapped in mid-call cannot
  escape either.
- A symlink put in place of a file granted by name, after startup, is not followed to a file
  the policy does not grant.
- `read` takes regular files only, and no more than `--memory` bytes when that limit is set.
  A FIFO, a device or a directory is an error, because reading one can wait without end, and
  `--timeout` cannot interrupt the wait. `write` takes regular files and character devices
  such as `/dev/null`; a FIFO or any other pipe is an error, including `/dev/stdout` when
  output is piped (use `lur.stdout.write`).
- Hard links are not detected. Whoever can write to a granted directory, or to the directory
  holding a granted file, can put a hard link there to another file on the same filesystem,
  and `lur.fs` then treats it as granted. Linux limits who may create such a link when
  `fs.protected_hardlinks` is on, as it is in most distributions, but never stops the
  file's owner, so a process running as that user can still create one.

#### `lur.http`

`request(method, url, opts?)` plus `get`/`post`/`put`/`patch`/`delete`/`head(url, opts?)`.

| `opts` | Type | Meaning |
| --- | --- | --- |
| `headers` | table | request headers (at most 1000) |
| `query` | table | query parameters |
| `body` / `json` / `form` | one of | raw body, JSON-encoded value, or a flat table of string/number/boolean (url-encoded with sorted keys; `Content-Type` set unless `headers` has one) |
| `timeout` | ms | per-request timeout; no default of its own (the global `--timeout` still applies) |
| `cache` | table | see [Caching](#caching) |

Returns `{ status, body, headers, headers_all, json(), text(), html() }`. The helpers are
closures: call them with a dot, e.g. `res.text()`, not `res:text()`.

| Helper | Behaviour |
| --- | --- |
| `res.json(opts?)` | decodes `body`; `opts` as in `lur.json.decode` |
| `res.text()` | decodes `body` with the `lur.charset` rules: a BOM, then the `Content-Type` charset, then `<meta charset>` in the first 1 KiB, then UTF-8 (an unknown header charset falls back to the `<meta>`/UTF-8 steps; invalid bytes become U+FFFD) |
| `res.html()` | `lur.html.parse(res.text())` |

Guards:

- Every request and redirect hop is checked against the allowlist and the private-IP
  (SSRF) guard.
- One call sends at most 10 requests, redirects included, and `opts.timeout` covers all
  of them. 301, 302, 303, 307 and 308 are followed: 303, and 301 or 302 after a `POST`,
  continue as a `GET` (`HEAD` stays `HEAD`) without the body.
- Once a redirect leaves an origin (scheme, host and port), `Authorization`, `Cookie`,
  `Cookie2`, `Proxy-Authorization`, `WWW-Authenticate` and `Host` are not sent again, even
  if a later hop returns. Other headers, such as an API key under its own name, are sent on
  every hop.
- TLS is always verified; the body is capped by `--max-http-body`.
- Proxy environment variables (`HTTP_PROXY`, `HTTPS_PROXY`, `ALL_PROXY`) are ignored.

##### Caching

`cache = { ttl_ms = 60000, vary? }`

- GET only; in memory, no `--db`. Stores 2xx responses and adds `res.cached`.
- Requests with `Authorization`/`Cookie` bypass it unless named in `vary`, and the policy
  check runs before the lookup.
- `lur.http.cache_clear()` drops all entries and returns the count.
- The cache is bounded by `--http-cache-max-entries` and `--http-cache-max-bytes`: an
  insert over either cap evicts expired entries, then the least recently used; a single
  response larger than the byte cap is simply not cached.

#### `lur.env`

`lur.env(name) → string | nil` (`lur.env` is itself the function). `nil` for both denied
and unset, so it is not an oracle. A name containing `=` always reads as `nil`; listing one in
the env allowlist is a startup error, except under `loose`, which does not use the
allowlists.

### Storage (requires `--db`)

`--db` takes a SQLite path or `:memory:`, or a `postgres://`/`postgresql://` URL; the scheme
picks the backend at first use. There is no SQL-portability layer — placeholders and types are
native to the backend.

#### `lur.db`

| Call | Returns | Notes |
| --- | --- | --- |
| `exec(sql, ...params)` | `{ rows_affected, last_insert_id }` | |
| `query(sql, ...params)` | rows (tables keyed by column) | |
| `tx(fn, opts?)` | | runs `fn(tx)` on a pinned connection, committing on return and rolling back on error |

- Placeholders: `?` on SQLite, `$1, $2, …` on Postgres. JSON-encode tables before binding. SQLite also
  binds `$1, $2, …` by position, but `$0` is an error, and so is a NUL byte in the SQL text.
- **Postgres parameter types** — each call sends a value as the type it has in Lua: whole
  numbers as `int8`, other numbers as `float8`, booleans as `bool`, strings as `text`
  (`bytea` if not valid UTF-8), and `nil`/`lur.null` as `text`. Postgres converts or
  rejects it like any typed parameter, so cast where the target needs another type, e.g.
  `$1::jsonb`, or `$1::bigint` for a `nil` bound to an integer column.
- **`last_insert_id` is SQLite-only** — always `0` on Postgres; use
  `INSERT … RETURNING id` via `db.query`.
- **Postgres row types** — only `int2`/`int4`/`int8` (integer), `float4`/`float8`
  (number), and `text`/`varchar`/`bpchar`/`name`/`bytea` (string) map to Lua. Anything
  else (`numeric`, `timestamptz`, `jsonb`, `uuid`, `bool`, arrays, …) raises
  `lur.db: unsupported column type '<T>' in column '<name>'; CAST it to text (e.g.
  <name>::text)`.
- **TLS** — append `?sslmode=require` (or another `sslmode`) to the Postgres URL.
- **SQLite contention** — write transactions use `BEGIN IMMEDIATE`; a 5 s `busy_timeout`
  plus up to 5 jittered attempts on single-statement writes, lock acquisition, and open
  absorb "database is locked".
- **In-memory SQLite** — `--db :memory:` opens a database that lives in memory and is gone
  when the process ends. `file::memory:` and any `file:` URI with `mode=memory` (or
  `vfs=memdb`) mean the same, whatever else the URI says, a name or `cache=shared` included.
  - It is one database for the process, not one per connection: every connection of the pool
    sees the same tables and `lur.kv` keys, and under `lur serve` so does every VM, in every
    request and cron run. A second `lur` process has a database of its own.
  - `--memory` caps its size, and a statement that would go past the cap fails with
    `database or disk is full`; with `--memory 0` SQLite's own limit of 1 GiB applies. The cap
    never goes above 2,147,483,391 bytes (just under 2 GiB) however large `--memory` is,
    because SQLite cannot grow the database past that. A script cannot lift the cap with
    `PRAGMA max_page_count`.
  - It has no concurrency between a writer and anything else: while one connection holds a
    write transaction, every other connection, readers too, waits up to the 5 s
    `busy_timeout` and then fails with `database is locked`. A call made through `lur.db` or
    `lur.kv`, and not through `tx`, while a `db.tx` of the same script is open (or, for
    `lur.db`, a `kv.update` transform is running) fails the same way. It does not hang; use
    `tx.exec` and `tx.query` inside `db.tx`. How long it takes to fail:
    - a read, `lur.kv.set` and `lur.kv.delete`: about 5 s;
    - `lur.db.exec`, `lur.kv.add`, `lur.kv.incr`, `lur.kv.expire` and starting another
      transaction are tried again, up to 5 times: about 25 to 27 s.

    A `lur.kv` call inside a `kv.update` transform is refused at once and does not wait.
  - `cache=shared` on a database file is refused when `lur.db` or `lur.kv` first opens it: a
    call like that would wait for the transaction that it is made in, for ever. Without
    `cache=shared` such a file works as before.
- **SQLite refuses some SQL**, in every profile, so that a script stays within the `--db`
  database:
  - `ATTACH`, `DETACH` and `VACUUM INTO` a file (plain `VACUUM` works);
  - the pragmas `temp_store_directory`, `data_store_directory`, `lock_proxy_file`,
    `soft_heap_limit`, `hard_heap_limit` and `threads`, reading them included, also as
    `pragma_*` table-valued functions where SQLite has one;
  - the `fts3_tokenizer` SQL function, which does not exist (`no such function`, or
    `unknown function` in a column default).

  The first two fail with SQLite's `not authorized` or `authorization denied` error. This also
  applies to views and triggers already in the database. Connections run in SQLite's
  [defensive mode](https://sqlite.org/c3ref/c_dbconfig_defensive.html): SQL cannot write the
  internal tables behind FTS and R-Tree tables, and `PRAGMA writable_schema`,
  `PRAGMA schema_version = …` and `PRAGMA journal_mode = OFF` have no effect.
  `VACUUM INTO ''` and `VACUUM temp INTO …` succeed without writing any file you can read.
- **Only `db.tx` begins and ends transactions.** `BEGIN`, `COMMIT`, `END` and `ROLLBACK` are
  refused, in `db.tx` too; so are `START TRANSACTION`, `ABORT`, `PREPARE TRANSACTION` and
  `COMMIT`/`ROLLBACK PREPARED` on Postgres. SQLite fails them with `not authorized` (in text
  holding several statements, those before it have already run); Postgres raises
  `lur.db: transaction statements are not allowed; use lur.db.tx`. `SAVEPOINT`, `RELEASE` and
  `ROLLBACK TO` work inside `db.tx` only.
- **A SQLite connection's state lasts one call.** Temporary tables, views, indexes and
  triggers, and `PRAGMA` settings held by the connection (`query_only`,
  `case_sensitive_like`, …),
  last until the `exec`/`query` call that made them returns, or until the end of the `db.tx`
  they were made in. To use them, do so in one `db.tx`. `lur` then closes that connection and
  opens another when one is next needed, which takes about a millisecond. Reading a pragma,
  and setting `user_version` or `application_id` (both stored in the database file), do not
  cost the connection.
- **SQLite foreign keys are on**, so dropping a referenced table runs the `ON DELETE` actions
  of the rows that reference it: with `ON DELETE CASCADE`, rebuilding a parent table this way
  deletes its child rows. SQLite ignores `PRAGMA foreign_keys` inside a transaction, so setting
  it in `db.tx` is refused (`not authorized`).
- **`db.tx(fn, { foreign_keys = false })`** runs one transaction with foreign key checks and
  actions off, for rebuilding such a table. Before committing, `lur` runs
  `PRAGMA foreign_key_check` over the whole database; any violation, including one that was
  there before, rolls the transaction back:
  `lur.db.tx: foreign key check failed: …`. So does a check that cannot run, such as with a
  foreign key mismatch in the schema: `lur.db.tx: foreign key check: …`. SQLite only:
  Postgres raises if `opts.foreign_keys` is given. Unknown `opts` keys raise.
- **SQLite can roll a transaction back by itself** (`INSERT OR ROLLBACK`, a trigger's
  `RAISE(ROLLBACK, …)`, a full disk). Later statements in that `db.tx` then fail, and so does
  `db.tx` even if the callback caught the error:
  `lur.db.tx: SQLite rolled the transaction back after an earlier error (…)`.
- **A call is cancelled** when it runs out of time, or when a `lur.async` combinator drops it
  because the result is already settled (the loser of a `race`, say, or the siblings of a
  failure in `all`). A cancelled `db.tx` or `kv.update` rolls back (on Postgres, unless its
  `COMMIT` was already under way). Cancelling a `tx.exec` or `tx.query` that is under way
  rolls the whole transaction back, even if the callback carries on: later statements fail,
  and so does `db.tx`, with
  `lur.db.tx: transaction rolled back because a statement in it was cancelled`.
- **On SQLite, a cancelled call commits nothing more.** A statement that has not committed
  never does, and `lur` interrupts one that is working through rows. A statement that had
  already committed keeps its effect. One that is waiting for the write lock stops waiting
  and gives its connection back at once, not after the rest of the 5 s `busy_timeout`, so
  cancelled calls cannot use up the pool's connections while another writer holds the lock.
- **On Postgres, a cancelled statement outside a transaction may still commit** if it ends
  within about a second. After that `lur` closes its connection, and the server stops the
  statement, logging `FATAL: connection to client lost`. For that `lur` sets
  `client_connection_check_interval` to 100 ms, whatever the `--db` URL says. A statement
  that turns the setting off, or that waits where the server does not check (a `COMMIT`
  waiting for a synchronous standby), runs on beyond the pool's size and may commit later.
  Where the server cannot check at all (before PostgreSQL 14, PostgreSQL 14 on most systems
  other than Linux, Windows), the connection instead stays in use until the statement ends.
  For a write that a cancelled call must not leave behind, use `db.tx`.
- **A Postgres connection's state lasts one call.** Settings (`SET`, `set_config`), the
  role, temporary tables, session advisory locks, `LISTEN`, cursors held open and statements
  made with `PREPARE` are for the `exec`/`query` call that made them, or for the `db.tx` they
  were made in. To use them, do so in one `db.tx`. `lur` resets the connection just after
  that returns, so a lock can stay held for a moment longer. Settings given in the `--db` URL
  stay, except `client_connection_check_interval` (above). The reset leaves a custom setting
  (`my.name`) defined with an empty value, a seed set with `setseed`, and whatever extensions
  or procedural languages keep for a session. `PREPARE`, `DEALLOCATE` and `DISCARD ALL` cost
  the connection, which is replaced. Behind a connection pooler, use session mode.
- **A Postgres connection is checked before use only after a second of idling.** One that the
  server drops sooner (a restart, `pg_terminate_backend`) fails the next call that gets it.
- **`db.tx` stays `SERIALIZABLE`.** It takes its snapshot as it starts, so Postgres refuses
  `SET TRANSACTION` with another isolation level, `DEFERRABLE`, `SNAPSHOT`, or `READ WRITE`
  where the default is read-only. A `LOCK TABLE` at its start therefore does not show it what
  was committed while it waited for the lock; updating such a row raises `SQLSTATE 40001`.
- **A failed statement aborts a Postgres transaction**, even when the callback catches the
  error with `pcall`: later statements fail too, and if the callback still returns, `db.tx`
  raises `lur.db.tx: transaction was aborted by an earlier error and rolled back (…)`. Both
  errors carry the message of the statement that aborted it in the parentheses (so a caught
  serialization conflict still reads `SQLSTATE 40001`). To carry on after an error, run
  `tx.exec("SAVEPOINT s")` before the statement and `tx.exec("ROLLBACK TO SAVEPOINT s")`
  after it fails.
- **`db.tx` / `kv.update` can fail** — on Postgres they run at `SERIALIZABLE` and may
  raise a serialization conflict with a stable, locale-independent message containing
  `SQLSTATE 40001`; on SQLite they may raise once busy retries run out. `lur` does
  **not** retry them:

  ```lua
  local ok, err = pcall(function()
    return lur.db.tx(function(tx) --[[ … ]] end)
  end)
  ```

#### `lur.kv`

| Call | Returns | Notes |
| --- | --- | --- |
| `get(key)` | bytes or `nil` | counters come back as decimal strings |
| `set(key, bytes)` | | |
| `delete(key)` | | |
| `add(key, value)` | bool | atomic set-if-absent |
| `cas(key, expected, new)` | bool | atomic; `nil` expected = must be absent, `nil` new = delete |
| `incr` / `decr(key, n?)` | new integer | atomic integer counters, start from 0, step 1; raises and leaves the counter as it was when the result would leave the 64-bit integer range |
| `update(key, fn)` | | atomic read-modify-write; return `nil` to delete |
| `expire(key, ms)` | bool | |
| `ttl(key)` | `ms, exists` | |

Expiry: pass `{ ttl_ms = n }` (positive milliseconds) as the last argument of
`set`/`add`/`cas`/`update`/`incr`/`decr`; expired keys read as absent.

| Call | Effect on an existing expiry |
| --- | --- |
| `set` without `ttl_ms` | clears it |
| `cas` / `update` | keep it |
| `incr` / `decr` | set it only when the key has none (fixed window); `renew_ttl = true` resets it every call |

### Concurrency

#### `lur.async`

`sleep(ms)`, and combinators over arrays of zero-arg functions:

| Call | Behaviour |
| --- | --- |
| `all(fns)` | fail-fast |
| `race(fns)` | first to settle |
| `any(fns)` | first to succeed |
| `settled(fns)` | a failing task does not raise → `{ ok, value \| err }` |
| `map(list, fn, opts?)` | applies `fn(item, index)` to every array element concurrently; results in input order |

- `map` options: `opts.limit` (integer ≥ 1) caps that call's in-flight tasks;
  `opts.drop_errors` omits failed items instead of failing fast.
- Lua runs one step at a time; tasks interleave only at I/O awaits.
- `--max-concurrency` caps the tasks running at once per VM. A task that calls `all`, `map` or
  another combinator gives up its slot while it waits for that call's tasks and takes one again
  before it runs on, so a call nested in a task no longer waits for a slot that its own caller
  holds. A task that waits on anything else keeps its slot, such as for a `sleep` or I/O, so
  tasks that wait for one another that way can still use up every slot: for example, followers
  of a `fetch` whose `fn` needs a slot, or tasks waiting for a `lur.db.tx` lock.
- A `lur.*` call that has to wait (a sleep, I/O, a combinator, `lur.db.tx`, a `fetch` that
  waits for its `fn` or for another caller's) cannot run inside a coroutine made by
  `coroutine.create` or `coroutine.wrap`, so whether a call waits can depend on other
  traffic. The resume fails with `a lur call that waits cannot run inside a coroutine…`
  (a `wrap` function raises it) and the coroutine is dead. The call is cancelled, and what
  it holds is freed by the next garbage collection (calls inside its own tasks, by later
  ones). Call it from the script or from a task instead. A coroutine that only yields its
  own values is unaffected. A task's own coroutine is not yours to drive:
  `coroutine.resume` on it fails and `coroutine.close` raises, while it waits.
  (`coroutine.resume`/`wrap`/`running` are lur's own for this; otherwise they behave as
  Luau's.)
- `settled` holds failed tasks' error messages until every task has ended. If they go over
  the memory limit, the call raises and the tasks still running are cancelled.
- Errors from tasks: a `lur.validate` or `lur.serve.abort` table reaches `pcall` around
  `all`/`race`/`map` as the original table, and `settled`'s `err` as that table. `any`
  still reports failures as text (joined). Any other error, including a script's own
  `error({ ... })` table, is flattened to its text, as before (a string in `settled`'s
  `err`; under `pcall` an error object whose `tostring` is that text, not the table).

```lua
local r = lur.async.map({ 1, 2, 3 }, function(n) lur.async.sleep(10); return n * 2 end,
  { limit = 2 })
print(table.concat(r, ","))
```

#### `lur.state`

Process-wide state shared across the VM pool, primitives only.

| Call | Returns | Notes |
| --- | --- | --- |
| `get(key)` | value | |
| `set(key, value)` | | `nil` deletes |
| `incr` / `decr(key, n?)` | new integer | atomic; integer step, default 1 |
| `add(key, value)` | bool | set-if-absent |
| `cas(key, expected, new)` | bool | `nil` = absent |
| `update(key, fn)` | new value | optimistic CAS retry: `fn` runs unlocked and may run more than once if it loses a race |
| `ttl(key)` | `ms, exists` | |
| `fetch(key, { ttl_ms, stale_ms? }, fn)` | `value, "hit"\|"miss"\|"stale"` | see below |

- Writes (`set`/`add`/`cas`/`update`/`incr`/`decr`) take `{ ttl_ms = n, evictable = bool }`
  last, with the same expiry rules as the [`lur.kv` expiry table](#lurkv). `evictable` is
  state-only: `set`/`add` without `evictable = true` make the entry non-evictable, while
  `cas`/`update`/`incr`/`decr` keep its current setting.
- `fetch` runs `fn` on a miss (async, unlocked, not retried) and stores the value as
  evictable. If `fn` raises and a value within `stale_ms` of expiry exists, that value
  comes back as `"stale"`. `nil` from `fn` is not cached, and a value that does not fit
  under the caps is still returned (`"miss"`) but silently left uncached.
- `fetch` is single-flight across the whole VM pool: concurrent misses on one key run `fn`
  once, and the other callers wait (each within its own timeout) and share its outcome — the
  value (including `nil` and an uncacheable one) as `"hit"`, or its error, after the same
  stale fallback. If the running caller times out or is cancelled, one waiter runs `fn`
  instead. A `fetch` that would wait on itself runs its own `fn` directly instead of
  deadlocking. That covers a `fetch` from inside `fn` (same key, or a cycle of keys). A
  `fetch` that waits inside a coroutine from `coroutine.create`/`wrap` (for its `fn`, or
  for another caller's) is cancelled with an error (see [`lur.async`](#lurasync)), and
  its key is free at once. Waiters
  do not store: the first `fn` to finish does (normally the running caller's), with its
  caller's `ttl_ms`/`stale_ms`.
  Waiters get a loader's error as plain text: a `lur.serve.abort` inside `fn` reaches them
  as a 500, not the abort's status.
- `--state-max-entries` / `--state-max-bytes` (default unlimited) drop only `evictable`
  entries, expired first, then least recently used; a write that cannot fit raises.
- A stale value is invisible to everything but `fetch`.

### Server mode (`lur serve`)

Handlers are registered once at load time. On `SIGTERM`/`SIGINT`, in-flight requests and
cron runs drain within `--shutdown-grace`.

- **A client that stalls is disconnected** after `--client-timeout`; the time a handler
  takes does not count.
  - A request head must arrive in full within it, counted from when the server starts
    waiting, so it also closes an idle keep-alive connection. Behind a reverse proxy, set
    it above the proxy's idle timeout for upstream connections, or the proxy may reuse a
    connection just as it is closed.
  - A request body may take longer as long as it never pauses for that long; a stalled one
    gets a `408` and the handler does not run.
  - A response may take longer too, but is cut off if one write stays blocked that long.
    A blocked write resumes only once the client has taken a good part of the socket's send
    buffer, so a very slow reader is cut off even while reading (on Linux, 25 KiB/s can be
    too slow at `30s`). Raise the limit for slow clients and large downloads.
- **A request waits for a free VM** when all `--pool-size` of them are busy: for at most
  `--timeout` (then `503`, without running the handler), or without limit if that is unset.
  The handler then has the whole of `--timeout`.
- If a connection cannot be accepted, for example because the process is out of file
  descriptors, the server logs it and tries again.
- **Globals are per call.** Every request and cron run starts from the globals `app.lua`
  left at load. Within a run, all functions see the same globals; what the run writes to a
  global is gone before the next.
- **Tables and upvalues are not copied.** A table or local that `app.lua` created at load
  keeps what a run writes into it, for later runs on the same VM. Do not store request data
  there; use [`lur.state`](#lurstate) or `lur.kv`.

#### Routing: `lur.serve.http(method, path, handler)`

`method` is `"GET"`…/`"ANY"`.

- **Path params**: `:name` segments (e.g. `/users/:id`) bind into `req.params`. A trailing
  `:name?` is optional (`/feed/:tag?` matches `/feed` and `/feed/lua`, absent = `nil`); it
  may not share a static/param shape with another route of the same method, e.g. `/feed`.
- **Precedence**: the most specific route wins regardless of order: at the first segment
  where two routes differ a static segment beats a param; then a concrete method beats
  `ANY`.
- **Response**: `handler(req)` returns a table:

  | Field | Default | Notes |
  | --- | --- | --- |
  | `status` | `200` | must be in `100..=599` |
  | `headers` | none | a name maps to a string or an array of strings (repeated header, e.g. two `Set-Cookie`) |
  | `body` | empty | |

- No `Content-Type` is inferred.
- An invalid header name/value (including CR/LF), or `Content-Length` /
  `Transfer-Encoding`, is a **500**.

#### `lur.serve.cron(spec, handler, opts?)`

6-field cron (`sec min hour dom mon dow`).

| `opts` | Default | Meaning |
| --- | --- | --- |
| `name` | `cron[<spec>]` | job name, shown in logs |
| `overlap` | `false` | `false` skips a tick while the previous run is going |
| `timeout` | `--timeout` | ms; overrides the global per-event timeout |

#### `lur.serve.abort(status, message, data?)`

Ends the handler at once with an HTTP error.

- `status` must be an integer in `400..=599` (`abort(200, …)` is an argument error),
  `message` a string, `data` any JSON-encodable value.
- Uncaught, the client gets that status with `Content-Type: application/json` and
  `{"error": message, "data": data}` (`data` omitted when `nil`); not-encodable `data` is
  an ordinary error (a 500).
- It raises a table `{ kind = "abort", status, message, data }` that `pcall` can catch;
  side effects made before the abort (db writes, …) are **not** rolled back.
- Only valid inside an HTTP handler: in a cron job or one-shot script it is an ordinary
  runtime error.
- Raised inside a `lur.async` task it stays a table: `pcall` around `all`/`race`/`map`
  sees it, and uncaught it still sets the response status.

#### The `req` object

| Field | Meaning |
| --- | --- |
| `method`, `path` | request method and path |
| `origin`, `url` | `scheme://host` and the full URL, from `Host` and `X-Forwarded-Proto`; `nil` without a valid `Host`; client-controlled, so for links only |
| `params` | path params |
| `query` | last value per key |
| `query_all` | all values |
| `headers` | lowercased names |
| `cookies` | parsed `Cookie`; empty table if absent |
| `body` | raw bytes |
| `json()` | decoded JSON body |
| `form()`, `form_all()` | urlencoded body, see [Forms](#forms) |
| `read(n)` | streams large bodies in chunks; after that, `body`/`json()`/`form()`/`form_all()`/`valid_body` raise |
| `valid_query`, `valid_params`, `valid_body` | see [Validation helpers](#validation-helpers) |

##### Forms

`req.form()` parses an `application/x-www-form-urlencoded` body into `{key = last value}`;
`req.form_all()` returns `{key = {values...}}`, like `query` / `query_all`.

- The media type is matched case-insensitively; parameters such as `; charset=utf-8` are
  ignored.
- Decoding is the query-string decoding: `+` is a space, `%XX` is decoded, a malformed `%`
  stays literal, a key without `=` has value `""`, an empty body gives `{}`; `;` is not a
  separator and `%00` yields a NUL byte.
- The body is first read as lossy UTF-8, so invalid bytes in it become U+FFFD (bytes
  produced by `%XX` escapes are kept raw).
- Any other content type (or none) raises an ordinary error naming it, so branch on
  `req.headers["content-type"]` first if you accept several.
- Multipart is not supported. `--max-body` applies as usual.

##### Validation helpers

`req.valid_query(schema, opts?)`, `req.valid_params(schema, opts?)` and
`req.valid_body(schema, opts?)` run [`lur.validate`](#validation-lurvalidate) over client
input and return the converted value (a fresh table, except `valid_body` may return
`nil`; see below).

| Helper | Reads |
| --- | --- |
| `req.valid_query` | `req.query` (and `req.query_all` for `list(...)` fields) |
| `req.valid_params` | `req.params` |
| `req.valid_body` | the request body, decoded by `Content-Type` |

- `opts.fail_status` is an integer `400..=599`, default `400`, checked at call time. On a
  validation failure they abort with that status, `message = "validation failed"` and
  `data = issues`:
  `{"error":"validation failed","data":[{"path":"limit","message":"must be <= 100"}]}`.
- Use `fail_status = 404` for path params.
- For an `object` schema, `list(...)` fields in `valid_query` read every value
  (`query_all`) and other fields the last one (`query`).
- Anything that is not a validation failure (a bad schema argument, a timeout) propagates
  unchanged.
- A bare `lur.validate.parse` that fails inside a handler stays a **500** on purpose: use
  `req.valid_*` for client input.

`valid_body` picks the decoder from `Content-Type`:

- Only `application/json` and `*+json` types count as JSON (so `text/json` is a 415) and
  decode as `req.json()`.
- Urlencoded forms are validated with `list(...)` fields of an `object` schema fed from
  `form_all`.
- With several `Content-Type` headers the last one wins, as for `req.headers`.
- A JSON `null` (top level or as an object field) counts as absent, as in
  [Missing values and defaults](#missing-values-and-defaults).

| Case | Status | Message | Notes |
| --- | --- | --- | --- |
| Any other content type, including a missing type and `multipart/*` | **415** | `unsupported content type` | `data = { content_type }` (no `data` when the header is missing) |
| Body is not valid JSON | **400** | `invalid JSON body` | always 400, regardless of `fail_status` |
| Empty JSON body | **400** | `invalid JSON body` | always 400, unless the schema accepts `nil` (`v.optional(...)`), in which case it returns `nil` |
| Validation failure | `opts.fail_status` (default 400) | `validation failed` | `data = issues` |

#### Server examples

```lua
lur.serve.http("GET", "/users/:id", function(req)
  local v = lur.validate
  local p = req.valid_params(v.object({ id = v.int({ min = 1 }) }), { fail_status = 404 })
  return { body = "user " .. p.id }
end)

lur.serve.http("GET", "/users", function(req)
  local v = lur.validate
  local q = req.valid_query(v.object({
    limit = v.int({ min = 1, max = 100, default = 20 }),
    tag = v.optional(v.list(v.str())), -- absent => nil (a plain list is required)
  }))
  if not q.tag then lur.serve.abort(422, "need at least one tag") end
  return { body = lur.json.encode(q) }
end)

lur.serve.http("POST", "/signup", function(req)
  local v = lur.validate
  local b = req.valid_body(v.object({ email = v.str(), age = v.int({ min = 13 }) }))
  return { status = 201, body = lur.json.encode(b) } -- 415 unless JSON or urlencoded
end)

lur.serve.http("POST", "/echo", function(req)
  local data = req.json()
  return {
    headers = {
      ["Content-Type"] = "application/json",
      ["Set-Cookie"] = { lur.cookie.serialize("seen", "1"), "theme=dark" },
    },
    body = lur.json.encode(data),
  }
end)

lur.serve.cron("0 * * * * *", function() lur.log.info("tick") end, { name = "minutely" })
```

### Diagnostics

Errors show the script path, failing line, and a source snippet (rustc-style), then a
stack traceback. Server handler and cron errors render the same way (a handler error
still returns `500`). Capability argument mistakes name the function, e.g.
`lur.crypto.sha256: argument #1 must be string, got table`.

Output is colorized only on a terminal; a non-empty [`NO_COLOR`](https://no-color.org)
disables it.

## Limitations

- **Numbers are f64.** Integers above 2^53 lose precision; store large IDs as text.
- Sandbox: no OS-level hardening (landlock/seccomp). The SQLite `--db` path is opened
  outside `lur.fs`'s confinement.
- Allowlists: no subdomain wildcards, CIDR ranges, path globs, or env-name prefixes.
- SQLite cannot be stopped inside one function call. A cancelled statement, or one past
  `--timeout`, ends between rows or at its next lock wait, but a call that builds one huge
  value (`randomblob(n)` or `replace` over hundreds of MB, up to SQLite's limit of 1e9 bytes)
  runs to its end first, which holds its connection for that long.
- A script that sets `PRAGMA busy_timeout = n` on SQLite makes a call that is cancelled while
  it waits for a lock go on waiting for up to `n` ms. `n` can be as large as 2147483647 (about
  24.8 days), so one call can hold a connection of the pool until the other writer releases the
  lock, and ten such calls use up the pool. A script that has not set it reads 0 from
  `PRAGMA busy_timeout`, although its calls do wait up to 5 s for a lock.
- A `lur.db` write inside a `kv.update` transform blocks on the lock; on Postgres it hangs
  unless `--timeout` is set. On a `:memory:` database a `lur.db` read waits too, and fails
  with `database is locked` after about 5 s.
- Cron: UTC only (no timezone setting), in-memory schedule, no missed-run replay, no
  `@every` interval syntax. A system clock set back by more than 5 s plus the time since a
  job last read it (at most a minute) is logged as a warning and restarts the schedule from
  the new time, so ticks the clock re-reads run again. A smaller step back only delays the
  next run.
- Not implemented: streaming response bodies / `lur.http` downloads, multipart bodies
  (`req.valid_body` answers 415; no `req.multipart`), retries, cookie jar, proxies, a
  TLS-verification opt-out, managed migrations, named SQL params,
  socket/queue trigger sources, `lur.serve.on_start`,
  configurable SQLite `busy_timeout`, machine-readable (`--error-format=json`) diagnostics,
  symmetric/asymmetric crypto and KDFs, signed cookies, `lur docs <section>`.

## Development

```sh
cargo nextest run        # tests
cargo clippy --all-targets -- -D warnings
cargo fmt --all
cargo bench --bench runtime
docker compose up -d     # Postgres for tests/pg.rs (skipped locally if down)
```

CI runs lint, tests, coverage (Codecov), and a benchmark report on every push and PR.
Internals: [ARCHITECTURE.md](ARCHITECTURE.md).

## License

Licensed under the [MIT License](LICENSE.txt).
