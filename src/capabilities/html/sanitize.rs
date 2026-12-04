//! `lur.html.sanitize` — strip scripts, event handlers and unsafe URLs from
//! untrusted HTML with `ammonia`'s allowlist (not hand-rolled on purpose).
//!
//! ## Design notes
//!
//! **`lur.html.sanitize`**: delegated to `ammonia` rather than hand-rolled, since an
//! allowlist sanitizer is security code where the long tail (mXSS, scheme tricks) is the whole
//! job. Cost measured: +275 KB release (ammonia 4.1.4 shares `html5ever` 0.39 with `scraper`,
//! so no second parser). Schemes are narrowed to `http`/`https`/`mailto` (ammonia's default
//! also allows `ftp`, `tel`, `magnet`, …), and `opts.base` to `http`/`https`: ammonia applies
//! the scheme list to URLs as written, not to the result of resolving them. Not done: custom
//! tag/attribute allowlists and returning a node instead of a string.
//!
//! **Memory**: HTML lets a tree grow with the square of its input, and `ammonia` builds its
//! tree out of sight. So the same tree is built here first, counted against the VM's host
//! budget as it grows ([`cleaning`](super::cleaning) adds what cleaning copies), and
//! dropped; its charge is kept while `ammonia` works and the output is written. A call takes
//! about 70% longer for it. Rejected: a scan of the input to tell when the count can be
//! skipped, which has to foresee all that the parser and the sanitizer may copy. Rejected:
//! a counting global allocator, which cannot refuse an allocation without ending the process.

use std::collections::HashSet;

use ammonia::{Builder, UrlRelative};
use mlua::{Error, Lua, Table, Value};

use super::cleaning::Cleaning;
use super::interrupt::{self, DeadlineReader};
use crate::capabilities::argcheck;
use crate::runtime::{RunError, deadline_error};

pub fn install(lua: &Lua, html: &Table) -> Result<(), RunError> {
    let f = lua.create_function(|lua, (text, opts): (Value, Option<Table>)| {
        let text: mlua::LuaString = argcheck::arg(
            lua,
            text,
            argcheck::ArgSpec {
                fname: "lur.html.sanitize",
                n: 1,
                expected: "string",
            },
        )?;
        let text = String::from_utf8_lossy(&text.as_bytes()).into_owned();
        let base = match opts {
            Some(opts) => opts
                .get::<Option<String>>("base")
                .map_err(|e| Error::runtime(format!("lur.html.sanitize: base: {e}")))?,
            None => None,
        };
        let base = base.map(|base| parse_base(&base)).transpose()?;
        let cleaning = Cleaning {
            base_len: base.as_ref().map(|base| base.as_str().len()),
        };
        let _tree = interrupt::count_sanitizer_tree(lua, &text, cleaning)?;
        let mut builder = Builder::default();
        builder.url_schemes(HashSet::from(["http", "https", "mailto"]));
        if let Some(base) = base {
            builder.url_relative(UrlRelative::RewriteWithBase(base));
        }
        let clean = builder
            .clean_from_reader(DeadlineReader::new(lua, &text))
            .map_err(|_expired| deadline_error())?;
        interrupt::collect(lua, |out| clean.write_to(out))
    })?;
    html.set("sanitize", f).map_err(RunError::from)
}

/// `ammonia` does not re-check a URL it resolved against the base, and such a
/// URL takes the base's scheme, so the base is held to an allowlist here.
fn parse_base(base: &str) -> mlua::Result<url::Url> {
    let url = url::Url::parse(base)
        .map_err(|e| Error::runtime(format!("lur.html.sanitize: invalid base {base:?}: {e}")))?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(Error::runtime(format!(
            "lur.html.sanitize: base must be an http or https URL, got {base:?}"
        )));
    }
    Ok(url)
}
