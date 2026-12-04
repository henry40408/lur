//! `lur.html` — parse HTML and query it with CSS selectors.
//!
//! `scraper::Html` is `!Send` (tendril uses non-atomic refcounts) but mlua's
//! `send` mode needs `Send` userdata. A [`Node`] therefore holds only the source
//! text and an `ego_tree::NodeId`; the parsed tree lives in a small per-thread
//! LRU and is re-parsed on a miss. Parsing is deterministic, so a `NodeId`
//! stays valid across re-parses — the cache affects speed, never results.
//!
//! ## Design notes
//!
//! - `scraper::Html` (and `dom_query`) are `!Send` because tendril uses non-atomic
//!   refcounts, while mlua's `send` mode needs `Send` userdata. A node therefore stores the
//!   source text plus an `ego_tree::NodeId`; parsed trees live in an 8-slot per-thread LRU
//!   and are re-parsed on a miss. Parsing is deterministic, so ids stay valid and the cache
//!   only affects speed. Known cost: holding many live docs on one thread re-parses on access.
//! - Rejected: `unsafe impl Send` (denied by lint, unsound); eager conversion to Lua tables
//!   (loses `select` on sub-nodes; fragment re-parse drops `<td>`).
//! - A document is charged to the VM's host budget (`crate::host_memory`) for its text and
//!   for one tree. A pooled VM moves between threads, each with a cache of its own, so a
//!   tree may be left where it cannot be dropped from; when room is short the VM stops
//!   counting all its trees, which can be parsed again. Up to a cache full on each thread
//!   can thus go uncounted. Rejected: counting every copy, which fails a handler for no
//!   more than running on a second thread.
//! - Invalid UTF-8 input is replaced rather than rejected, since it is usually a raw HTTP
//!   body.
//! - `node:text({ trim = true })` is opt-in so existing output is unchanged; it trims Unicode
//!   whitespace at both ends only (inner whitespace is untouched). `lur.xml` nodes do not
//!   take it.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use ego_tree::NodeId;
use html5ever::serialize::TraversalScope;
use mlua::{Error, Lua, Table, UserData, UserDataMethods, Value, Variadic};
use scraper::{ElementRef, Html};

use crate::capabilities::argcheck;
use crate::host_memory::{Charge, Meter};
use crate::runtime::RunError;
use query::Query;

mod cleaning;
mod interrupt;
mod nesting;
mod query;
mod sanitize;
mod sink;

/// Parsed documents kept per thread.
const CACHE_SLOTS: usize = 8;

/// Tells documents, and the trees parsed from them, apart.
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

fn next_id() -> u64 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

thread_local! {
    static CACHE: RefCell<Vec<Cached>> = const { RefCell::new(Vec::new()) };
}

/// A tree in this thread's cache, most recently used first.
struct Cached {
    doc: u64,
    tree: u64,
    charges: TreeCharges,
    html: Rc<Html>,
}

impl Drop for Cached {
    fn drop(&mut self) {
        self.charges.release_tree(self.doc, self.tree);
    }
}

fn cached_tree(doc: u64) -> Option<Rc<Html>> {
    CACHE.with_borrow_mut(|cache| {
        let pos = cache.iter().position(|cached| cached.doc == doc)?;
        cache[..=pos].rotate_right(1);
        Some(Rc::clone(&cache[0].html))
    })
}

fn forget(unwanted: impl Fn(&Cached) -> bool) {
    // Out of reach as the thread ends, and while dropping an entry drops more.
    let _ = CACHE.try_with(|cache| {
        if let Ok(mut cache) = cache.try_borrow_mut() {
            cache.retain(|cached| !unwanted(cached));
        }
    });
}

/// Make room: stop counting the trees of `lua`'s documents, and drop every tree
/// this thread keeps. They can all be parsed again.
pub(crate) fn forget_trees(lua: &Lua) {
    TreeCharges::of(lua).clear();
    forget(|_| true);
}

/// What a VM is charged for the trees of its documents, kept in its app data:
/// for one tree of each. A VM moves between threads that each keep trees of
/// their own, and those on another thread cannot be dropped from here.
#[derive(Clone, Default)]
struct TreeCharges(Arc<Mutex<HashMap<u64, CountedTree>>>);

struct CountedTree {
    tree: u64,
    _charge: Charge,
}

impl TreeCharges {
    fn of(lua: &Lua) -> Self {
        lua.app_data_ref::<Self>()
            .map_or_default(|charges| Self::clone(&charges))
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<u64, CountedTree>> {
        self.0.lock().expect("tree charges mutex poisoned")
    }

    fn count(&self, doc: u64, counted: CountedTree) {
        self.lock().insert(doc, counted);
    }

    fn release(&self, doc: u64) {
        self.lock().remove(&doc);
    }

    /// `tree` is gone; a later tree of the same document stays counted.
    fn release_tree(&self, doc: u64, tree: u64) {
        let mut counted = self.lock();
        if counted.get(&doc).is_some_and(|c| c.tree == tree) {
            counted.remove(&doc);
        }
    }

    fn clear(&self) {
        self.lock().clear();
    }
}

/// One parsed input; shared by every [`Node`] derived from it.
struct Source {
    id: u64,
    text: Box<str>,
    charges: TreeCharges,
    _text_charge: Charge,
    depth: OnceLock<usize>,
}

impl Source {
    fn new(lua: &Lua, text: String) -> mlua::Result<Arc<Self>> {
        let mut meter = Meter::new(lua);
        meter.add(text.len())?;
        Ok(Arc::new(Self {
            id: next_id(),
            text: text.into_boxed_str(),
            charges: TreeCharges::of(lua),
            _text_charge: meter.into_charge(),
            depth: OnceLock::new(),
        }))
    }

    fn tree(&self, lua: &Lua) -> mlua::Result<Rc<Html>> {
        if let Some(html) = cached_tree(self.id) {
            return Ok(html);
        }
        // A tree counted until now is on another thread: this one stands in for
        // it in the budget.
        self.charges.release(self.id);
        // Parsed with the cache free: making room for the tree may drop other
        // documents, and with them their entries.
        let (html, charge) = interrupt::parse_document(lua, &self.text)?;
        Ok(self.keep(html, charge))
    }

    /// How deeply the elements of `html`, a tree of this source, nest. Counted once.
    fn depth(&self, html: &Html) -> usize {
        *self.depth.get_or_init(|| nesting::element_depth(html))
    }

    fn keep(&self, html: Html, charge: Charge) -> Rc<Html> {
        let html = Rc::new(html);
        let tree = next_id();
        let counted = CountedTree {
            tree,
            _charge: charge,
        };
        self.charges.count(self.id, counted);
        let entry = Cached {
            doc: self.id,
            tree,
            charges: self.charges.clone(),
            html: Rc::clone(&html),
        };
        CACHE.with_borrow_mut(|cache| {
            cache.insert(0, entry);
            cache.truncate(CACHE_SLOTS);
        });
        html
    }
}

impl Drop for Source {
    /// A collected document's tree must not stay behind. Only this thread's can
    /// be reached; any other stays, uncounted, until newer ones push it out.
    fn drop(&mut self) {
        let id = self.id;
        self.charges.release(id);
        forget(|cached| cached.doc == id);
    }
}

/// A document root or an element.
#[derive(Clone)]
pub(crate) struct Node {
    source: Arc<Source>,
    id: NodeId,
}

impl Node {
    fn derive(&self, id: NodeId) -> Self {
        Self {
            source: Arc::clone(&self.source),
            id,
        }
    }

    /// Run `f` with the element this node points at (`None` for the document root).
    fn with_element<R>(
        &self,
        lua: &Lua,
        f: impl FnOnce(&Html, Option<ElementRef<'_>>) -> R,
    ) -> mlua::Result<R> {
        let html = self.source.tree(lua)?;
        let node = html
            .tree
            .get(self.id)
            .ok_or_else(|| Error::runtime("lur.html: stale node"))?;
        Ok(f(&html, ElementRef::wrap(node)))
    }

    fn select(&self, lua: &Lua, css: &str, first_only: bool) -> mlua::Result<Vec<Node>> {
        let query = Query::parse(css)?;
        let limit = if first_only { 1 } else { usize::MAX };
        self.with_element(lua, |html, el| {
            nesting::check(&query, || self.source.depth(html))?;
            query
                .matches_in(lua, html, el)
                .take(limit)
                .map(|found| found.map(|e| self.derive(e.id())))
                .collect()
        })?
    }
}

impl Node {
    /// `node:text()`, `node:text({ trim = true })` or `node:text(css)`.
    fn text(&self, lua: &Lua, args: Variadic<Value>) -> mlua::Result<Option<String>> {
        if args.len() > 1 {
            return Err(Error::runtime(format!(
                "lur.html.text: expected at most 1 argument, got {}",
                args.len()
            )));
        }
        let opts = args.into_iter().next().unwrap_or(Value::Nil);
        // `text(css)`: shorthand for `select_one(css)` then `:text()`;
        // `nil` when nothing matches, `""` when the match has no text.
        if matches!(opts, Value::String(_)) {
            let css = css_arg(lua, opts, "lur.html.text")?;
            let Some(found) = self.select(lua, &css, true)?.into_iter().next() else {
                return Ok(None);
            };
            return found
                .with_element(lua, |html, el| {
                    el.unwrap_or_else(|| html.root_element())
                        .text()
                        .collect::<String>()
                })
                .map(Some);
        }
        let trim = text_opts(lua, opts)?;
        self.with_element(lua, |html, el| {
            let el = el.unwrap_or_else(|| html.root_element());
            let text = el.text().collect::<String>();
            if trim { text.trim().to_owned() } else { text }
        })
        .map(Some)
    }

    fn attr(&self, lua: &Lua, name: Value) -> mlua::Result<Option<String>> {
        let name: mlua::LuaString = argcheck::arg(
            lua,
            name,
            argcheck::ArgSpec {
                fname: "lur.html.attr",
                n: 1,
                expected: "string",
            },
        )?;
        let name = name
            .to_str()
            .map_err(|e| Error::runtime(format!("lur.html.attr: {e}")))?;
        self.with_element(lua, |_, el| {
            el.and_then(|e| e.value().attr(&name).map(str::to_owned))
        })
    }

    fn attrs(&self, lua: &Lua) -> mlua::Result<Table> {
        let pairs: Vec<(String, String)> = self.with_element(lua, |_, el| {
            el.map_or_default(|e| {
                e.value()
                    .attrs()
                    .map(|(k, v)| (k.to_owned(), v.to_owned()))
                    .collect()
            })
        })?;
        let out = lua.create_table()?;
        for (k, v) in pairs {
            out.set(k, v)?;
        }
        Ok(out)
    }
}

impl UserData for Node {
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("select", |lua, this, css: Value| {
            let css = css_arg(lua, css, "lur.html.select")?;
            this.select(lua, &css, false)
        });
        methods.add_method("select_one", |lua, this, css: Value| {
            let css = css_arg(lua, css, "lur.html.select_one")?;
            Ok(this.select(lua, &css, true)?.into_iter().next())
        });
        methods.add_method("text", |lua, this, args: Variadic<Value>| {
            this.text(lua, args)
        });
        methods.add_method("html", |lua, this, ()| {
            let scope = TraversalScope::IncludeNode;
            this.with_element(lua, |html, el| match el {
                Some(el) => interrupt::serialize(lua, &el, scope),
                None => interrupt::serialize(lua, html, scope),
            })?
        });
        methods.add_method("inner_html", |lua, this, ()| {
            this.with_element(lua, |html, el| {
                let el = el.unwrap_or_else(|| html.root_element());
                interrupt::serialize(lua, &el, TraversalScope::ChildrenOnly(None))
            })?
        });
        methods.add_method("tag", |lua, this, ()| {
            this.with_element(lua, |_, el| el.map(|e| e.value().name().to_owned()))
        });
        methods.add_method("attr", |lua, this, name: Value| this.attr(lua, name));
        methods.add_method("attrs", |lua, this, ()| this.attrs(lua));
        methods.add_method("parent", |lua, this, ()| {
            this.with_element(lua, |_, el| {
                el.and_then(|e| e.parent())
                    .and_then(ElementRef::wrap)
                    .map(|p| this.derive(p.id()))
            })
        });
        methods.add_method("children", |lua, this, ()| {
            this.with_element(lua, |html, el| {
                let el = el.unwrap_or_else(|| html.root_element());
                el.child_elements()
                    .map(|c| this.derive(c.id()))
                    .collect::<Vec<_>>()
            })
        });
    }
}

/// `node:text({ trim = true })`; returns whether to trim.
fn text_opts(lua: &Lua, opts: Value) -> mlua::Result<bool> {
    let Some(opts) = argcheck::arg::<Option<Table>>(
        lua,
        opts,
        argcheck::ArgSpec {
            fname: "lur.html.text",
            n: 1,
            expected: "string or table",
        },
    )?
    else {
        return Ok(false);
    };
    match opts.get::<Value>("trim")? {
        Value::Nil => Ok(false),
        Value::Boolean(b) => Ok(b),
        other => Err(Error::runtime(format!(
            "lur.html.text: opts.trim must be boolean, got {}",
            other.type_name()
        ))),
    }
}

fn css_arg(lua: &Lua, value: Value, fname: &str) -> mlua::Result<String> {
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

/// The document node `lur.html.parse` returns; also used by `res.html()`.
pub(crate) fn parse_document(lua: &Lua, text: String) -> mlua::Result<Node> {
    let source = Source::new(lua, text)?;
    let root = source.tree(lua)?.tree.root().id();
    Ok(Node { source, id: root })
}

pub fn install(lua: &Lua, lur: &Table) -> Result<(), RunError> {
    lua.set_app_data(TreeCharges::default());
    let html = lua.create_table()?;

    // Input is often a raw HTTP body, so invalid UTF-8 is replaced, not rejected.
    let parse = lua.create_function(|lua, text: Value| {
        let text: mlua::LuaString = argcheck::arg(
            lua,
            text,
            argcheck::ArgSpec {
                fname: "lur.html.parse",
                n: 1,
                expected: "string",
            },
        )?;
        let text = String::from_utf8_lossy(&text.as_bytes()).into_owned();
        parse_document(lua, text)
    })?;
    html.set("parse", parse)?;
    sanitize::install(lua, &html)?;

    lur.set("html", html)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;
    use crate::host_memory;

    const LIMIT: usize = 4 * 1024 * 1024;

    fn vm() -> Lua {
        let lua = Lua::new();
        host_memory::install(&lua, LIMIT);
        lua.set_app_data(TreeCharges::default());
        lua
    }

    fn document(lua: &Lua) -> Node {
        parse_document(lua, "<p>x</p>".repeat(2000)).unwrap()
    }

    /// Query `doc` on another thread, which then drops it, and run `then` while
    /// that thread, as a server's workers do, stays and keeps its trees.
    fn after_a_query_elsewhere(lua: &Lua, doc: Node, then: impl FnOnce()) {
        std::thread::scope(|scope| {
            let (queried, wait_for_query) = mpsc::channel();
            let (leave, stay) = mpsc::channel::<()>();
            scope.spawn(move || {
                doc.select(lua, "p", true).unwrap();
                drop(doc);
                queried.send(()).unwrap();
                let _left = stay.recv();
            });
            wait_for_query.recv().expect("the query returns");
            then();
            drop(leave);
        });
    }

    #[test]
    fn a_document_read_on_many_threads_is_charged_for_one_tree() {
        let lua = vm();
        let doc = document(&lua);
        let one_tree = host_memory::used(&lua);
        after_a_query_elsewhere(&lua, doc.clone(), || {
            assert_eq!(host_memory::used(&lua), one_tree);
            after_a_query_elsewhere(&lua, doc.clone(), || {
                assert_eq!(host_memory::used(&lua), one_tree);
            });
        });
    }

    #[test]
    fn a_tree_kept_by_another_thread_stops_counting_when_room_is_short() {
        let lua = vm();
        let doc = document(&lua);
        let text = doc.source.text.len();
        after_a_query_elsewhere(&lua, doc.clone(), || {
            // All but the text.
            let mut meter = Meter::new(&lua);
            meter.add(LIMIT - text).unwrap();
            assert_eq!(host_memory::used(&lua), LIMIT);
        });
    }

    #[test]
    fn a_collected_document_counts_nothing() {
        let lua = vm();
        let doc = document(&lua);
        after_a_query_elsewhere(&lua, doc.clone(), || {
            drop(doc);
            assert_eq!(host_memory::used(&lua), 0);
        });
    }
}
