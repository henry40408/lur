//! `lur.feed` — serialize RSS 2.0, Atom 1.0 and JSON Feed 1.1 from plain tables.
//! Dates are epoch milliseconds (as everywhere in `lur`). XML text is escaped and
//! characters illegal in XML 1.0 are dropped, since scraped content often has them.
//!
//! ## Design notes
//!
//! - RSS/Atom are written with `quick-xml`'s `Writer` (closures guarantee balanced tags; text
//!   and attributes are escaped), not hand-built strings; only characters XML 1.0 forbids are
//!   stripped. Rejected: `rss`/`atom_syndication` (two typed models to map from Lua tables,
//!   less control over output). Text is escaped rather than CDATA (no `]]>` edge case).
//! - Dates are epoch ms and the serializers format them; there is no date-format option.
//!   Atom/JSON items without `guid`/`link` raise instead of inventing an id. Feed parsing is
//!   `lur.xml`'s job and HTML sanitizing is `lur.html.sanitize`'s.
//! - `skip_invalid` skips an item only when `title` is `nil` (which raises by default) or
//!   empty/blank (accepted by default, so also dropped): the one field scrapes routinely
//!   lack. Wrong types, bad dates and a missing `guid`/`link` still raise so real bugs are not
//!   hidden; meta is never skipped.

use std::borrow::Cow;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use mlua::{Error, Lua, Table, Value};
use quick_xml::Writer;
use quick_xml::events::{BytesDecl, BytesText, Event};
use serde_json::{Map, json};

use crate::capabilities::{argcheck, json};
use crate::host_memory::{Meter, sum_per_byte};
use crate::runtime::RunError;

struct Meta {
    title: String,
    link: Option<String>,
    feed_url: Option<String>,
    description: Option<String>,
    language: Option<String>,
    id: Option<String>,
    updated: Option<i64>,
}

struct Enclosure {
    url: String,
    mime: Option<String>,
    length: Option<i64>,
}

struct Item {
    title: String,
    link: Option<String>,
    guid: Option<String>,
    date: Option<i64>,
    updated: Option<i64>,
    summary: Option<String>,
    content: Option<String>,
    author: Option<String>,
    categories: Vec<String>,
    enclosure: Option<Enclosure>,
}

/// Estimate of what an item takes beyond its text: the copy read here and the
/// object built from it.
const ITEM_BYTES: usize = 1024;

/// Copies of a string alive at once: read here, in the document being built, and
/// in the output.
const TEXT_COPIES: usize = 3;

/// What rendering a feed takes, counted as its tables are read.
struct Cost<'a> {
    meter: Meter<'a>,
    /// What writing a string out in the feed's format adds to it.
    escaping: fn(&[u8]) -> usize,
}

impl Cost<'_> {
    /// An owned copy of `text`, counted before it is made along with what it
    /// takes until the feed is rendered.
    fn copy(&mut self, text: &str) -> mlua::Result<String> {
        let escaped = (self.escaping)(text.as_bytes());
        self.meter.add(TEXT_COPIES * text.len() + escaped)?;
        Ok(text.to_owned())
    }
}

/// What escaping adds to `text` written out in XML.
#[expect(
    clippy::needless_bitwise_bool,
    reason = "`||` would branch on every byte"
)]
fn xml_escaping(text: &[u8]) -> usize {
    sum_per_byte(text, |byte| {
        let quote = (byte == b'"') | (byte == b'\'');
        let angle = (byte == b'<') | (byte == b'>');
        5 * u8::from(quote) + 4 * u8::from(byte == b'&') + 3 * u8::from(angle)
    })
}

pub fn install(lua: &Lua, lur: &Table) -> Result<(), RunError> {
    let feed = lua.create_table()?;
    let formats = [
        Format {
            name: "rss",
            render: render_rss,
            escaping: xml_escaping,
        },
        Format {
            name: "atom",
            render: render_atom,
            escaping: xml_escaping,
        },
        Format {
            name: "json",
            render: render_json,
            escaping: json::escaping,
        },
    ];
    for format in formats {
        install_format(lua, &feed, format)?;
    }
    lur.set("feed", feed)?;
    Ok(())
}

#[derive(Clone, Copy)]
struct Format {
    name: &'static str,
    render: Render,
    escaping: fn(&[u8]) -> usize,
}

type Render = fn(&Meta, &[Item]) -> mlua::Result<String>;

fn install_format(lua: &Lua, feed: &Table, format: Format) -> Result<(), RunError> {
    let Format {
        name,
        render,
        escaping,
    } = format;
    let f = lua.create_function(move |lua, (meta, items, opts): (Value, Value, Value)| {
        let fname = format!("lur.feed.{name}");
        let meta: Table = argcheck::arg(
            lua,
            meta,
            argcheck::ArgSpec {
                fname: &fname,
                n: 1,
                expected: "table",
            },
        )?;
        let items: Table = argcheck::arg(
            lua,
            items,
            argcheck::ArgSpec {
                fname: &fname,
                n: 2,
                expected: "table",
            },
        )?;
        let skip_invalid = skip_invalid_opt(lua, opts, &fname)?;
        // Held until the feed is rendered.
        let mut cost = Cost {
            meter: Meter::new(lua),
            escaping,
        };
        let meta = read_meta(&mut cost, &meta, &fname)?;
        let items = read_items(&mut cost, &items, &fname, skip_invalid)?;
        render(&meta, &items).map_err(|e| Error::runtime(format!("lur.feed.{name}: {e}")))
    })?;
    feed.set(name, f)?;
    Ok(())
}

// ---- reading Lua tables ----

fn opt_str(cost: &mut Cost<'_>, t: &Table, key: &str, ctx: &str) -> mlua::Result<Option<String>> {
    match t.get::<Value>(key)? {
        Value::Nil => Ok(None),
        Value::String(s) => {
            let text = s
                .to_str()
                .map_err(|e| Error::runtime(format!("{ctx}.{key}: {e}")))?;
            cost.copy(&text).map(Some)
        }
        other => Err(Error::runtime(format!(
            "{ctx}.{key} must be string, got {}",
            other.type_name()
        ))),
    }
}

fn req_str(cost: &mut Cost<'_>, t: &Table, key: &str, ctx: &str) -> mlua::Result<String> {
    opt_str(cost, t, key, ctx)?.ok_or_else(|| Error::runtime(format!("{ctx}.{key} is required")))
}

fn opt_ms(t: &Table, key: &str, ctx: &str) -> mlua::Result<Option<i64>> {
    let ms = argcheck::integer_arg(t.get::<Value>(key)?, &format!("{ctx}.{key}"), 1)
        .map_err(|e| Error::runtime(e.to_string().replace("argument #1 ", "")))?;
    if let Some(ms) = ms {
        timestamp(ms).map_err(|e| Error::runtime(format!("{ctx}.{key}: {e}")))?;
    }
    Ok(ms)
}

fn read_meta(cost: &mut Cost<'_>, t: &Table, fname: &str) -> mlua::Result<Meta> {
    let ctx = format!("{fname}: meta");
    Ok(Meta {
        title: req_str(cost, t, "title", &ctx)?,
        link: opt_str(cost, t, "link", &ctx)?,
        feed_url: opt_str(cost, t, "feed_url", &ctx)?,
        description: opt_str(cost, t, "description", &ctx)?,
        language: opt_str(cost, t, "language", &ctx)?,
        id: opt_str(cost, t, "id", &ctx)?,
        updated: opt_ms(t, "updated", &ctx)?,
    })
}

/// `opts.skip_invalid` (third argument): skip items with no usable title
/// instead of raising.
fn skip_invalid_opt(lua: &Lua, opts: Value, fname: &str) -> mlua::Result<bool> {
    let Some(opts) = argcheck::arg::<Option<Table>>(
        lua,
        opts,
        argcheck::ArgSpec {
            fname,
            n: 3,
            expected: "table",
        },
    )?
    else {
        return Ok(false);
    };
    match opts.get::<Value>("skip_invalid")? {
        Value::Nil => Ok(false),
        Value::Boolean(b) => Ok(b),
        other => Err(Error::runtime(format!(
            "{fname}: opts.skip_invalid must be boolean, got {}",
            other.type_name()
        ))),
    }
}

/// A title that is absent, or empty/whitespace-only, is what `skip_invalid`
/// skips; any other malformed field still raises.
fn lacks_title(item: &Table) -> mlua::Result<bool> {
    Ok(match item.get::<Value>("title")? {
        Value::Nil => true,
        // Unicode-aware like `node:text({trim})`; non-UTF-8 is left to later errors.
        Value::String(s) => s.to_str().is_ok_and(|s| s.trim().is_empty()),
        _ => false,
    })
}

fn read_items(
    cost: &mut Cost<'_>,
    t: &Table,
    fname: &str,
    skip_invalid: bool,
) -> mlua::Result<Vec<Item>> {
    let mut items = Vec::new();
    for (i, value) in t.sequence_values::<Value>().enumerate() {
        let n = i + 1;
        let ctx = format!("{fname}: items[{n}]");
        let Value::Table(item) = value? else {
            return Err(Error::runtime(format!("{ctx} must be a table")));
        };
        if skip_invalid && lacks_title(&item)? {
            continue;
        }
        cost.meter.add(ITEM_BYTES)?;
        items.push(read_item(cost, &item, &ctx)?);
    }
    Ok(items)
}

fn read_item(cost: &mut Cost<'_>, t: &Table, ctx: &str) -> mlua::Result<Item> {
    let categories = read_categories(cost, t, ctx)?;
    let enclosure = read_enclosure(cost, t, ctx)?;
    Ok(Item {
        title: req_str(cost, t, "title", ctx)?,
        link: opt_str(cost, t, "link", ctx)?,
        guid: opt_str(cost, t, "guid", ctx)?,
        date: opt_ms(t, "date", ctx)?,
        updated: opt_ms(t, "updated", ctx)?,
        summary: opt_str(cost, t, "summary", ctx)?,
        content: opt_str(cost, t, "content", ctx)?,
        author: opt_str(cost, t, "author", ctx)?,
        categories,
        enclosure,
    })
}

fn read_categories(cost: &mut Cost<'_>, t: &Table, ctx: &str) -> mlua::Result<Vec<String>> {
    let list = match t.get::<Value>("categories")? {
        Value::Nil => return Ok(Vec::new()),
        Value::Table(list) => list,
        other => {
            return Err(Error::runtime(format!(
                "{ctx}.categories must be table, got {}",
                other.type_name()
            )));
        }
    };
    let mut categories = Vec::new();
    for c in list.sequence_values::<Value>() {
        match c? {
            Value::String(s) => {
                let text = s
                    .to_str()
                    .map_err(|e| Error::runtime(format!("{ctx}.categories: {e}")))?;
                // One string may be listed any number of times.
                cost.meter.add(size_of::<String>())?;
                categories.push(cost.copy(&text)?);
            }
            other => {
                return Err(Error::runtime(format!(
                    "{ctx}.categories must contain strings, got {}",
                    other.type_name()
                )));
            }
        }
    }
    Ok(categories)
}

fn read_enclosure(cost: &mut Cost<'_>, t: &Table, ctx: &str) -> mlua::Result<Option<Enclosure>> {
    let e = match t.get::<Value>("enclosure")? {
        Value::Nil => return Ok(None),
        Value::Table(e) => e,
        other => {
            return Err(Error::runtime(format!(
                "{ctx}.enclosure must be table, got {}",
                other.type_name()
            )));
        }
    };
    let ectx = format!("{ctx}.enclosure");
    Ok(Some(Enclosure {
        url: req_str(cost, &e, "url", &ectx)?,
        mime: opt_str(cost, &e, "type", &ectx)?,
        length: argcheck::integer_arg(e.get::<Value>("length")?, &format!("{ectx}.length"), 1)
            .map_err(|err| Error::runtime(err.to_string().replace("argument #1 ", "")))?,
    }))
}

// ---- writing ----

/// 0000-01-01T00:00:00Z. RFC 2822 (RSS) cannot write an earlier year.
const YEAR_ZERO_MS: i64 = -62_167_219_200_000;

fn timestamp(ms: i64) -> Result<Timestamp, String> {
    Timestamp::from_millisecond(ms)
        .ok()
        .filter(|_| ms >= YEAR_ZERO_MS)
        .ok_or_else(|| "timestamp out of range (0000-01-01 to 9999-12-30)".to_owned())
}

fn rfc3339(ms: i64) -> String {
    timestamp(ms).map_or_default(|t| format!("{t:.0}"))
}

fn rfc2822(ms: i64) -> String {
    timestamp(ms).map_or_default(|t| {
        jiff::fmt::rfc2822::to_string(&t.to_zoned_datetime(TimeZone::UTC)).unwrap_or_default()
    })
}

/// Drop characters XML 1.0 forbids; scraped content often has them. quick-xml
/// escapes the rest.
fn clean(s: &str) -> Cow<'_, str> {
    let illegal = |c: char| {
        (c < ' ' && !matches!(c, '\t' | '\n' | '\r')) || c == '\u{FFFE}' || c == '\u{FFFF}'
    };
    if s.contains(illegal) {
        Cow::Owned(s.chars().filter(|&c| !illegal(c)).collect())
    } else {
        Cow::Borrowed(s)
    }
}

type XmlWriter = Writer<Vec<u8>>;

fn xml_err(e: &std::io::Error) -> Error {
    Error::runtime(format!("xml write failed: {e}"))
}

fn new_writer() -> std::io::Result<XmlWriter> {
    let mut w = Writer::new_with_indent(Vec::new(), b' ', 2);
    w.write_event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)))?;
    Ok(w)
}

fn finish(w: XmlWriter) -> mlua::Result<String> {
    let mut out = String::from_utf8(w.into_inner())
        .map_err(|e| Error::runtime(format!("xml output is not UTF-8: {e}")))?;
    out.push('\n');
    Ok(out)
}

/// `<tag>text</tag>`, skipped when `value` is `None`.
fn text_el(w: &mut XmlWriter, tag: &str, value: Option<&str>) -> std::io::Result<()> {
    if let Some(v) = value {
        w.create_element(tag)
            .write_text_content(BytesText::new(&clean(v)))?;
    }
    Ok(())
}

/// `<tag a="1" .../>`; attribute values are escaped by quick-xml.
fn empty_el(w: &mut XmlWriter, tag: &str, attrs: &[(&str, &str)]) -> std::io::Result<()> {
    let attrs: Vec<(&str, Cow<'_, str>)> = attrs.iter().map(|&(k, v)| (k, clean(v))).collect();
    w.create_element(tag)
        .with_attributes(attrs.iter().map(|(k, v)| (*k, v.as_ref())))
        .write_empty()?;
    Ok(())
}

fn render_rss(meta: &Meta, items: &[Item]) -> mlua::Result<String> {
    let link = meta
        .link
        .as_deref()
        .ok_or_else(|| Error::runtime("meta.link is required"))?;
    write_rss(meta, link, items)
        .map_err(|e| xml_err(&e))
        .and_then(finish)
}

fn write_rss(meta: &Meta, link: &str, items: &[Item]) -> std::io::Result<XmlWriter> {
    let mut w = new_writer()?;
    w.create_element("rss")
        .with_attributes([
            ("version", "2.0"),
            ("xmlns:atom", "http://www.w3.org/2005/Atom"),
            ("xmlns:content", "http://purl.org/rss/1.0/modules/content/"),
            ("xmlns:dc", "http://purl.org/dc/elements/1.1/"),
        ])
        .write_inner_content(|w| {
            w.create_element("channel").write_inner_content(|w| {
                text_el(w, "title", Some(&meta.title))?;
                text_el(w, "link", Some(link))?;
                text_el(
                    w,
                    "description",
                    Some(meta.description.as_deref().unwrap_or(&meta.title)),
                )?;
                text_el(w, "language", meta.language.as_deref())?;
                if let Some(ms) = meta
                    .updated
                    .or_else(|| items.iter().filter_map(|i| i.date).max())
                {
                    text_el(w, "lastBuildDate", Some(&rfc2822(ms)))?;
                }
                if let Some(url) = &meta.feed_url {
                    empty_el(
                        w,
                        "atom:link",
                        &[
                            ("href", url),
                            ("rel", "self"),
                            ("type", "application/rss+xml"),
                        ],
                    )?;
                }
                for item in items {
                    w.create_element("item")
                        .write_inner_content(|w| write_rss_item(w, item))?;
                }
                Ok(())
            })?;
            Ok(())
        })?;
    Ok(w)
}

fn write_rss_item(w: &mut XmlWriter, item: &Item) -> std::io::Result<()> {
    text_el(w, "title", Some(&item.title))?;
    text_el(w, "link", item.link.as_deref())?;
    if let Some(guid) = item.guid.as_deref().or(item.link.as_deref()) {
        let permalink = if item.guid.is_none() || item.guid == item.link {
            "true"
        } else {
            "false"
        };
        w.create_element("guid")
            .with_attribute(("isPermaLink", permalink))
            .write_text_content(BytesText::new(&clean(guid)))?;
    }
    if let Some(ms) = item.date {
        text_el(w, "pubDate", Some(&rfc2822(ms)))?;
    }
    text_el(w, "dc:creator", item.author.as_deref())?;
    for c in &item.categories {
        text_el(w, "category", Some(c))?;
    }
    text_el(
        w,
        "description",
        item.summary.as_deref().or(item.content.as_deref()),
    )?;
    if item.summary.is_some() {
        text_el(w, "content:encoded", item.content.as_deref())?;
    }
    if let Some(e) = &item.enclosure {
        let length = e.length.unwrap_or(0).to_string();
        empty_el(
            w,
            "enclosure",
            &[
                ("url", &e.url),
                ("length", &length),
                (
                    "type",
                    e.mime.as_deref().unwrap_or("application/octet-stream"),
                ),
            ],
        )?;
    }
    Ok(())
}

fn render_atom(meta: &Meta, items: &[Item]) -> mlua::Result<String> {
    let id = meta
        .id
        .as_deref()
        .or(meta.link.as_deref())
        .ok_or_else(|| Error::runtime("meta.id or meta.link is required"))?;
    for (i, item) in items.iter().enumerate() {
        if item.guid.is_none() && item.link.is_none() {
            return Err(Error::runtime(format!(
                "items[{}] needs guid or link",
                i + 1
            )));
        }
    }
    write_atom(meta, id, items)
        .map_err(|e| xml_err(&e))
        .and_then(finish)
}

fn write_atom(meta: &Meta, id: &str, items: &[Item]) -> std::io::Result<XmlWriter> {
    let feed_updated = meta
        .updated
        .or_else(|| items.iter().filter_map(|i| i.updated.or(i.date)).max())
        .unwrap_or(0);
    let mut w = new_writer()?;
    let mut root = w
        .create_element("feed")
        .with_attribute(("xmlns", "http://www.w3.org/2005/Atom"));
    let lang = meta.language.as_deref().map(clean);
    if let Some(l) = &lang {
        root = root.with_attribute(("xml:lang", l.as_ref()));
    }
    root.write_inner_content(|w| {
        text_el(w, "title", Some(&meta.title))?;
        text_el(w, "id", Some(id))?;
        text_el(w, "updated", Some(&rfc3339(feed_updated)))?;
        if let Some(l) = &meta.link {
            empty_el(w, "link", &[("rel", "alternate"), ("href", l)])?;
        }
        if let Some(l) = &meta.feed_url {
            empty_el(w, "link", &[("rel", "self"), ("href", l)])?;
        }
        text_el(w, "subtitle", meta.description.as_deref())?;
        for item in items {
            w.create_element("entry")
                .write_inner_content(|w| write_atom_entry(w, item, feed_updated))?;
        }
        Ok(())
    })?;
    Ok(w)
}

fn write_atom_entry(w: &mut XmlWriter, item: &Item, feed_updated: i64) -> std::io::Result<()> {
    // `render_atom` has already checked that `guid` or `link` is present.
    let entry_id = item.guid.as_deref().or(item.link.as_deref());
    text_el(w, "title", Some(&item.title))?;
    text_el(w, "id", entry_id)?;
    let updated = item.updated.or(item.date).unwrap_or(feed_updated);
    text_el(w, "updated", Some(&rfc3339(updated)))?;
    if let Some(ms) = item.date {
        text_el(w, "published", Some(&rfc3339(ms)))?;
    }
    if let Some(l) = &item.link {
        empty_el(w, "link", &[("rel", "alternate"), ("href", l)])?;
    }
    if let Some(a) = &item.author {
        w.create_element("author")
            .write_inner_content(|w| text_el(w, "name", Some(a)))?;
    }
    for c in &item.categories {
        empty_el(w, "category", &[("term", c)])?;
    }
    for (tag, value) in [("summary", &item.summary), ("content", &item.content)] {
        if let Some(v) = value {
            w.create_element(tag)
                .with_attribute(("type", "html"))
                .write_text_content(BytesText::new(&clean(v)))?;
        }
    }
    if let Some(e) = &item.enclosure {
        let length = e.length.map(|n| n.to_string());
        let mut attrs = vec![("rel", "enclosure"), ("href", e.url.as_str())];
        if let Some(m) = &e.mime {
            attrs.push(("type", m));
        }
        if let Some(n) = &length {
            attrs.push(("length", n));
        }
        empty_el(w, "link", &attrs)?;
    }
    Ok(())
}

fn render_json(meta: &Meta, items: &[Item]) -> mlua::Result<String> {
    let mut feed = Map::new();
    feed.insert("version".into(), json!("https://jsonfeed.org/version/1.1"));
    feed.insert("title".into(), json!(meta.title));
    for (key, value) in [
        ("home_page_url", &meta.link),
        ("feed_url", &meta.feed_url),
        ("description", &meta.description),
        ("language", &meta.language),
    ] {
        if let Some(v) = value {
            feed.insert(key.into(), json!(v));
        }
    }
    let mut out_items = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        let id = item
            .guid
            .as_deref()
            .or(item.link.as_deref())
            .ok_or_else(|| Error::runtime(format!("items[{}] needs guid or link", i + 1)))?;
        out_items.push(json_item(item, id));
    }
    feed.insert("items".into(), serde_json::Value::Array(out_items));
    serde_json::to_string(&feed).map_err(|e| Error::runtime(e.to_string()))
}

fn json_item(item: &Item, id: &str) -> serde_json::Value {
    let mut o = Map::new();
    o.insert("id".into(), json!(id));
    o.insert("title".into(), json!(item.title));
    if let Some(v) = &item.link {
        o.insert("url".into(), json!(v));
    }
    if let Some(v) = &item.content {
        o.insert("content_html".into(), json!(v));
    }
    if let Some(v) = &item.summary {
        o.insert("summary".into(), json!(v));
    }
    if let Some(ms) = item.date {
        o.insert("date_published".into(), json!(rfc3339(ms)));
    }
    if let Some(ms) = item.updated {
        o.insert("date_modified".into(), json!(rfc3339(ms)));
    }
    if let Some(a) = &item.author {
        o.insert("authors".into(), json!([{ "name": a }]));
    }
    if !item.categories.is_empty() {
        o.insert("tags".into(), json!(item.categories));
    }
    if let Some(e) = &item.enclosure {
        o.insert("attachments".into(), json!([json_attachment(e)]));
    }
    serde_json::Value::Object(o)
}

fn json_attachment(e: &Enclosure) -> Map<String, serde_json::Value> {
    let mut att = Map::new();
    att.insert("url".into(), json!(e.url));
    att.insert(
        "mime_type".into(),
        json!(e.mime.as_deref().unwrap_or("application/octet-stream")),
    );
    if let Some(n) = e.length {
        att.insert("size_in_bytes".into(), json!(n));
    }
    att
}

#[cfg(test)]
mod tests {
    use super::{clean, xml_escaping};

    #[test]
    fn xml_escaping_is_what_writing_text_adds() {
        let text = "a\"'\"'&<>é".repeat(50);
        let written = quick_xml::escape::escape(text.as_str());
        assert_eq!(xml_escaping(text.as_bytes()), written.len() - text.len());
    }

    #[test]
    fn clean_drops_illegal_controls_only() {
        assert_eq!(clean("a<&\u{1}\u{b}\tz\u{FFFE}"), "a<&\tz");
    }
}
