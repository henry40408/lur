//! `lur.xml` — parse XML (RSS, Atom, sitemaps, …) into a tree you walk with
//! slash paths. The tree is plain owned data behind an `Arc`, so unlike
//! `lur.html` a node is just a document handle plus an index: `Send`, no
//! re-parsing, no cache.
//!
//! Names are matched exactly as written (`dc:creator`); namespaces are not
//! resolved. Entities other than the predefined five and numeric references are
//! kept as literal text instead of failing, because feeds in the wild use
//! `&nbsp;` without declaring it. `DOCTYPE` is ignored, so nothing expands.
//!
//! ## Design notes
//!
//! - Unlike `lur.html`, the tree is owned data (an arena of elements behind an `Arc`), so a
//!   node is a handle plus an index: `Send`, no re-parsing, no cache. Parsing and traversal
//!   are iterative, so nesting depth cannot overflow the stack.
//! - Selection is a small slash-path grammar rather than CSS or full `XPath`: feeds need
//!   `a/b`, `//a`, `*` and little else, and CSS would force a second selector engine over this
//!   tree. Names match as written without namespace resolution (`dc:creator`); a different
//!   prefix mapping is rare and the workaround is one extra `if`.
//! - Structure errors raise (a half-parsed feed is worse than none), but unknown entities are
//!   kept literally because real feeds use `&nbsp;` undeclared. `DOCTYPE` is dropped, so
//!   custom entities never expand (no billion-laughs).
//! - Not done: namespaces, `XPath` predicates, streaming, serialization back to XML.

use std::sync::Arc;

use encoding_rs::{Encoding, UTF_8};
use mlua::{Error, Lua, Table, UserData, UserDataMethods, Value, Variadic};
use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

use crate::capabilities::argcheck;
use crate::host_memory::{Charge, Meter};
use crate::runtime::{RunError, check_deadline};

/// Index 0 is the document itself; it has no name and holds the root element.
struct Doc {
    nodes: Vec<Elem>,
    /// Estimate of the host memory `nodes` takes.
    bytes: usize,
    /// Counts `bytes` against the VM for as long as the tree is kept.
    _charge: Option<Charge>,
}

/// Estimates of what a tree takes beyond the text it holds, from the peak
/// memory of documents made of many small nodes.
const ELEM_BYTES: usize = 128;
const ATTR_BYTES: usize = 80;
const TEXT_BYTES: usize = 72;

struct Elem {
    name: String,
    attrs: Vec<(String, String)>,
    parent: Option<u32>,
    kids: Vec<Kid>,
}

enum Kid {
    Text(String),
    Elem(u32),
}

impl Doc {
    fn push_text(&mut self, at: u32, text: &str) {
        if text.is_empty() {
            return;
        }
        self.bytes += text.len();
        let kids = &mut self.nodes[at as usize].kids;
        if let Some(Kid::Text(last)) = kids.last_mut() {
            last.push_str(text);
        } else {
            self.bytes += TEXT_BYTES;
            kids.push(Kid::Text(text.to_owned()));
        }
    }

    fn open(&mut self, parent: u32, start: &BytesStart<'_>) -> Result<u32, String> {
        let mut attrs = Vec::new();
        for attr in start.attributes() {
            let attr = attr.map_err(|e| e.to_string())?;
            let (key, value) = (attr.key.as_ref().to_owned(), unescape(&attr.value));
            self.bytes += ATTR_BYTES + key.len() + value.len();
            attrs.push((key, value));
        }
        let id = u32::try_from(self.nodes.len()).map_err(|e| format!("document too large: {e}"))?;
        let name = start.name().as_ref().to_owned();
        self.bytes += ELEM_BYTES + name.len();
        self.nodes.push(Elem {
            name,
            attrs,
            parent: Some(parent),
            kids: Vec::new(),
        });
        self.nodes[parent as usize].kids.push(Kid::Elem(id));
        Ok(id)
    }

    fn parse(lua: &Lua, text: &str) -> mlua::Result<Self> {
        let mut meter = Meter::new(lua);
        let mut doc = Doc {
            nodes: vec![Elem {
                name: String::new(),
                attrs: Vec::new(),
                parent: None,
                kids: Vec::new(),
            }],
            bytes: 0,
            _charge: None,
        };
        let mut reader = Reader::from_str(text);
        let mut stack: Vec<u32> = vec![0];
        loop {
            let at = *stack.last().expect("the document root is never popped");
            let event = reader.read_event().map_err(|e| {
                invalid(format!(
                    "{e} at {}",
                    line_col(text, reader.buffer_position())
                ))
            })?;
            // `Empty` (`<a/>`) has no matching `End`, so it must not be pushed.
            let is_start = matches!(event, Event::Start(_));
            match event {
                Event::Eof => break,
                Event::Start(e) | Event::Empty(e) => {
                    if at == 0 && !doc.nodes[0].kids.is_empty() {
                        return Err(invalid(format!(
                            "more than one root element at {}",
                            line_col(text, reader.buffer_position())
                        )));
                    }
                    let id = doc.open(at, &e).map_err(invalid)?;
                    if is_start {
                        stack.push(id);
                    }
                }
                Event::End(_) => {
                    if stack.len() > 1 {
                        stack.pop();
                    }
                }
                // Text outside the root element is whitespace or garbage.
                Event::Text(t) if at != 0 => doc.push_text(at, &t.xml10_content()),
                Event::CData(c) if at != 0 => doc.push_text(at, &c),
                Event::GeneralRef(r) if at != 0 => doc.push_text(at, &resolve_ref(&r)),
                _ => {}
            }
            meter.grow_to(doc.bytes)?;
        }
        if stack.len() > 1 {
            let open = &doc.nodes[*stack.last().expect("non-empty") as usize].name;
            return Err(invalid(format!("unclosed element <{open}>")));
        }
        if doc.nodes[0].kids.is_empty() {
            return Err(invalid("no root element"));
        }
        Ok(Doc {
            _charge: Some(meter.into_charge()),
            ..doc
        })
    }
}

fn invalid(reason: impl std::fmt::Display) -> Error {
    Error::runtime(format!("lur.xml.parse: {reason}"))
}

fn resolve_ref(r: &quick_xml::events::BytesRef<'_>) -> String {
    let name: &str = r;
    entity(name).unwrap_or_else(|| format!("&{name};"))
}

/// The predefined five and numeric references; `None` for anything else.
fn entity(name: &str) -> Option<String> {
    match name {
        "lt" => Some("<".into()),
        "gt" => Some(">".into()),
        "amp" => Some("&".into()),
        "quot" => Some("\"".into()),
        "apos" => Some("'".into()),
        _ => {
            let digits = name.strip_prefix('#')?;
            let code = match digits.strip_prefix(['x', 'X']) {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => digits.parse().ok()?,
            };
            char::from_u32(code)
                .filter(|c| *c != '\0')
                .map(String::from)
        }
    }
}

/// Attribute values arrive escaped; unknown entities stay as written.
fn unescape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        if let Some(end) = rest.find(';').filter(|end| *end <= 32) {
            match entity(&rest[1..end]) {
                Some(text) => out.push_str(&text),
                None => out.push_str(&rest[..=end]),
            }
            rest = &rest[end + 1..];
        } else {
            out.push('&');
            rest = &rest[1..];
        }
    }
    out.push_str(rest);
    out
}

/// `line N, column M` (1-based) for a byte offset.
fn line_col(text: &str, pos: u64) -> String {
    let end = usize::try_from(pos).unwrap_or(usize::MAX).min(text.len());
    let end = (0..=end)
        .rev()
        .find(|i| text.is_char_boundary(*i))
        .unwrap_or(0);
    let before = &text[..end];
    let line = before.matches('\n').count() + 1;
    let col = before.rsplit('\n').next().map_or(0, |l| l.chars().count()) + 1;
    format!("line {line}, column {col}")
}

/// XML declares its own encoding: a BOM wins, then `<?xml … encoding="…"?>`,
/// else UTF-8 (invalid bytes replaced, since input is often a raw HTTP body).
fn decode_input(bytes: &[u8]) -> Result<String, String> {
    if Encoding::for_bom(bytes).is_some() {
        return Ok(UTF_8.decode(bytes).0.into_owned());
    }
    if bytes.starts_with(b"<?xml") {
        let decl_end = bytes
            .windows(2)
            .position(|w| w == b"?>")
            .unwrap_or(bytes.len());
        let decl = String::from_utf8_lossy(&bytes[..decl_end.min(256)]).to_ascii_lowercase();
        if let Some(i) = decl.find("encoding") {
            let value = decl[i + "encoding".len()..]
                .trim_start()
                .strip_prefix('=')
                .map(|v| v.trim_start().trim_start_matches(['"', '\'']));
            if let Some(value) = value {
                let label = value.split(['"', '\'']).next().unwrap_or("");
                let enc = Encoding::for_label(label.as_bytes())
                    .ok_or_else(|| format!("unknown encoding {label:?} in the XML declaration"))?;
                // UTF-16 can't be what's declared in bytes that read as ASCII.
                if enc != UTF_8 && enc.output_encoding() == enc {
                    return Ok(enc.decode(bytes).0.into_owned());
                }
            }
        }
    }
    Ok(String::from_utf8_lossy(bytes).into_owned())
}

struct Step {
    descendant: bool,
    name: String,
}

/// `a/b` child steps, `//a` descendants, `a//b` descendants of `a`, `*` any name.
fn parse_path(path: &str, fname: &str) -> mlua::Result<Vec<Step>> {
    let bad = |why: &str| Error::runtime(format!("{fname}: invalid path {path:?}: {why}"));
    let mut rest = path;
    let mut descendant = false;
    if let Some(r) = rest.strip_prefix("//") {
        descendant = true;
        rest = r;
    } else if rest.starts_with('/') {
        return Err(bad("use `a/b` or `//a`, not a leading single `/`"));
    }
    let mut steps = Vec::new();
    loop {
        let end = rest.find('/').unwrap_or(rest.len());
        let name = &rest[..end];
        if name.is_empty() || name.contains(char::is_whitespace) {
            return Err(bad("empty or malformed step"));
        }
        steps.push(Step {
            descendant,
            name: name.to_owned(),
        });
        rest = &rest[end..];
        if rest.is_empty() {
            return Ok(steps);
        }
        if let Some(r) = rest.strip_prefix("//") {
            descendant = true;
            rest = r;
        } else {
            descendant = false;
            rest = &rest[1..];
        }
        if rest.is_empty() {
            return Err(bad("trailing `/`"));
        }
    }
}

#[derive(Clone)]
struct Node {
    doc: Arc<Doc>,
    idx: u32,
}

impl Node {
    fn derive(&self, idx: u32) -> Self {
        Self {
            doc: Arc::clone(&self.doc),
            idx,
        }
    }

    fn elem(&self) -> &Elem {
        &self.doc.nodes[self.idx as usize]
    }

    fn child_elems(&self, of: u32) -> impl Iterator<Item = u32> + '_ {
        self.doc.nodes[of as usize]
            .kids
            .iter()
            .filter_map(|k| match k {
                Kid::Elem(i) => Some(*i),
                Kid::Text(_) => None,
            })
    }

    /// Pre-order, so results stay in document order. An element already
    /// `reached` brought its whole subtree with it, so it is not entered again:
    /// nested starting points then cost the document once, not once each.
    fn descendants(&self, of: u32, reached: &mut [bool], out: &mut Vec<u32>) {
        let mut stack: Vec<u32> = self.child_elems(of).collect();
        stack.reverse();
        while let Some(i) = stack.pop() {
            if std::mem::replace(&mut reached[i as usize], true) {
                continue;
            }
            out.push(i);
            let before = stack.len();
            stack.extend(self.child_elems(i));
            stack[before..].reverse();
        }
    }

    /// The elements one step looks at, each once, in the order first reached.
    fn candidates(&self, from: &[u32], descendant: bool) -> Vec<u32> {
        if !descendant {
            // Distinct elements have distinct children.
            return from.iter().flat_map(|&i| self.child_elems(i)).collect();
        }
        let mut reached = vec![false; self.doc.nodes.len()];
        let mut out = Vec::new();
        for &i in from {
            self.descendants(i, &mut reached, &mut out);
        }
        out
    }

    fn select(
        &self,
        lua: &Lua,
        path: &str,
        fname: &str,
        first_only: bool,
    ) -> mlua::Result<Vec<Node>> {
        let steps = parse_path(path, fname)?;
        let mut current = vec![self.idx];
        for step in &steps {
            // A path has as many steps as the script cares to write.
            check_deadline(lua)?;
            current = self
                .candidates(&current, step.descendant)
                .into_iter()
                .filter(|i| step.name == "*" || self.doc.nodes[*i as usize].name == step.name)
                .collect();
            if current.is_empty() {
                break;
            }
        }
        if first_only {
            current.truncate(1);
        }
        Ok(current.into_iter().map(|i| self.derive(i)).collect())
    }

    /// Text of the node and everything under it, in document order.
    fn text(&self) -> String {
        let mut out = String::new();
        let mut stack = vec![(self.idx, 0usize)];
        while let Some((at, pos)) = stack.pop() {
            let Some(kid) = self.doc.nodes[at as usize].kids.get(pos) else {
                continue;
            };
            stack.push((at, pos + 1));
            match kid {
                Kid::Text(t) => out.push_str(t),
                Kid::Elem(i) => stack.push((*i, 0)),
            }
        }
        out
    }
}

impl Node {
    /// `text(path)`: shorthand for `select_one(path):text()`; `nil` when
    /// nothing matches, `""` when the match has no text.
    fn text_or_select(&self, lua: &Lua, args: &[Value]) -> mlua::Result<Option<String>> {
        match args {
            [] => Ok(Some(self.text())),
            [arg] if arg.is_nil() => Ok(Some(self.text())),
            [arg] => {
                let path = string_arg(lua, arg.clone(), "lur.xml.text")?;
                Ok(self
                    .select(lua, &path, "lur.xml.text", true)?
                    .into_iter()
                    .next()
                    .map(|n| n.text()))
            }
            more => Err(Error::runtime(format!(
                "lur.xml.text: expected at most 1 argument, got {}",
                more.len()
            ))),
        }
    }

    fn attr_value(&self, lua: &Lua, name: Value) -> mlua::Result<Option<String>> {
        let name = string_arg(lua, name, "lur.xml.attr")?;
        Ok(self
            .elem()
            .attrs
            .iter()
            .find(|(k, _)| *k == name)
            .map(|(_, v)| v.clone()))
    }

    fn attrs_table(&self, lua: &Lua) -> mlua::Result<Table> {
        let out = lua.create_table()?;
        for (k, v) in &self.elem().attrs {
            out.set(k.as_str(), v.as_str())?;
        }
        Ok(out)
    }
}

impl UserData for Node {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("select", |lua, this, path: Value| {
            let path = string_arg(lua, path, "lur.xml.select")?;
            this.select(lua, &path, "lur.xml.select", false)
        });
        methods.add_method("select_one", |lua, this, path: Value| {
            let path = string_arg(lua, path, "lur.xml.select_one")?;
            Ok(this
                .select(lua, &path, "lur.xml.select_one", true)?
                .into_iter()
                .next())
        });
        methods.add_method("text", |lua, this, args: Variadic<Value>| {
            this.text_or_select(lua, &args)
        });
        methods.add_method("tag", |_, this, ()| {
            Ok((this.idx != 0).then(|| this.elem().name.clone()))
        });
        methods.add_method("attr", |lua, this, name: Value| this.attr_value(lua, name));
        methods.add_method("attrs", |lua, this, ()| this.attrs_table(lua));
        methods.add_method("parent", |_, this, ()| {
            Ok(this
                .elem()
                .parent
                .filter(|p| *p != 0)
                .map(|p| this.derive(p)))
        });
        methods.add_method("children", |_, this, ()| {
            Ok(this
                .child_elems(this.idx)
                .map(|i| this.derive(i))
                .collect::<Vec<_>>())
        });
    }
}

fn string_arg(lua: &Lua, value: Value, fname: &str) -> mlua::Result<String> {
    let s: mlua::LuaString = argcheck::arg(
        lua,
        value,
        argcheck::ArgSpec {
            fname,
            n: 1,
            expected: "string",
        },
    )?;
    s.to_str()
        .map(|s| s.to_string())
        .map_err(|e| Error::runtime(format!("{fname}: {e}")))
}

pub fn install(lua: &Lua, lur: &Table) -> Result<(), RunError> {
    let xml = lua.create_table()?;

    let parse = lua.create_function(|lua, data: Value| {
        let data: mlua::LuaString = argcheck::arg(
            lua,
            data,
            argcheck::ArgSpec {
                fname: "lur.xml.parse",
                n: 1,
                expected: "string",
            },
        )?;
        let text = decode_input(&data.as_bytes()).map_err(invalid)?;
        let doc = Doc::parse(lua, &text)?;
        Ok(Node {
            doc: Arc::new(doc),
            idx: 0,
        })
    })?;
    xml.set("parse", parse)?;

    lur.set("xml", xml)?;
    Ok(())
}
