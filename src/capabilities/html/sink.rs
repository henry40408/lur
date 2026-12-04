//! The sink a document's tree is built through, watching the VM's host budget and
//! the deadline as the tree grows.
//!
//! ## Design notes
//!
//! - A piece of input does not bound what is built from it: elements a page left
//!   open are built again in each paragraph that follows. So the tree is counted
//!   where it is built, and not only between pieces.
//! - `TreeSink` has no way to fail, so the sink unwinds out of the parser, which
//!   is then dropped. It unwinds without running the panic hook, and
//!   [`unless_stopped`] catches it. Rejected: building on to the end of the piece
//!   after a refusal, which is the memory the budget is there to bound.

use std::borrow::Cow;
use std::cell::{Ref, RefCell};
use std::collections::HashSet;
use std::panic::{self, AssertUnwindSafe};

use ego_tree::NodeId;
use html5ever::tendril::StrTendril;
use html5ever::tree_builder::{ElementFlags, NodeOrText, QuirksMode, TreeSink};
use html5ever::{Attribute, QualName};
use mlua::Lua;
use scraper::{Html, HtmlTreeSink, Node};

use super::cleaning::Cleaning;
use crate::host_memory::{Charge, Meter};
use crate::runtime::check_deadline;

/// Estimates of what a tree takes, from the peak memory of documents made of
/// many small nodes. A class takes its place in a list the element makes when it
/// is first matched by class.
const NODE_BYTES: usize = 140;
pub(super) const ATTR_BYTES: usize = 64;
const CLASS_BYTES: usize = 8;
const ERROR_BYTES: usize = 32;

/// How far a tree may outgrow what has been charged for it.
const CHARGE_STEP: usize = 64 * 1024;

/// Changes to a tree between looks at the time.
const CHANGES_PER_CHECK: u32 = 1024;

/// Errors between one count and the next: so many take far less than a step to
/// hold, and a page may have one for every few bytes.
const ERRORS_PER_COUNT: usize = 256;

/// Why a sink unwound.
struct Stopped(mlua::Error);

/// What `parse`, which builds through a [`CountedSink`], returns, or why the
/// sink stopped it.
pub(super) fn unless_stopped<T>(parse: impl FnOnce() -> mlua::Result<T>) -> mlua::Result<T> {
    panic::catch_unwind(AssertUnwindSafe(parse)).unwrap_or_else(|payload| {
        match payload.downcast::<Stopped>() {
            Ok(stopped) => Err(stopped.0),
            Err(panic) => panic::resume_unwind(panic),
        }
    })
}

/// [`HtmlTreeSink`], counting what it builds. It finishes with the tree and the
/// charge for it.
pub(super) struct CountedSink<'a> {
    inner: HtmlTreeSink,
    tally: RefCell<Tally<'a>>,
    /// The `MathML` integration points, kept only for a tree built as the
    /// sanitizer's parser builds it: `scraper` forgets them, and what they hold
    /// is parsed as HTML only where they are known.
    integration_points: Option<RefCell<HashSet<NodeId>>>,
}

impl<'a> CountedSink<'a> {
    pub(super) fn new(lua: &'a Lua) -> Self {
        Self {
            inner: HtmlTreeSink::new(Html::new_document()),
            tally: RefCell::new(Tally {
                lua,
                meter: Meter::new(lua),
                size: TreeSize::default(),
                changes: 0,
            }),
            integration_points: None,
        }
    }

    /// One that builds as the sanitizer's parser does, and also counts what
    /// cleaning the tree would add.
    pub(super) fn like_sanitizer(lua: &'a Lua, cleaning: Cleaning) -> Self {
        let mut sink = Self::new(lua);
        sink.integration_points = Some(RefCell::default());
        sink.tally.get_mut().size.cleaning = Some(cleaning);
        sink
    }

    /// Count input about to be parsed, which bounds the text the nodes hold.
    pub(super) fn count_input(&self, bytes: usize) {
        self.tally.borrow_mut().size.input += bytes;
        self.count();
    }

    /// Look at what the tree has grown to, and unwind out of the parser when
    /// that is too much or the time is up.
    fn count(&self) {
        let counted = self.tally.borrow_mut().count(&self.inner.0.borrow());
        if let Err(why) = counted {
            panic::resume_unwind(Box::new(Stopped(why)));
        }
    }

    fn attr_count(&self, element: NodeId) -> usize {
        let html = self.inner.0.borrow();
        let element = html
            .tree
            .get(element)
            .and_then(|node| node.value().as_element());
        element.map_or(0, |element| element.attrs.len())
    }
}

struct Tally<'a> {
    lua: &'a Lua,
    meter: Meter<'a>,
    size: TreeSize,
    changes: u32,
}

impl Tally<'_> {
    fn count(&mut self, tree: &Html) -> mlua::Result<()> {
        self.changes = self.changes.wrapping_add(1);
        if self.changes.is_multiple_of(CHANGES_PER_CHECK) {
            check_deadline(self.lua)?;
        }
        let bytes = self.size.measure(tree);
        if bytes < self.meter.counted() + CHARGE_STEP {
            return Ok(());
        }
        self.meter.grow_to(bytes)
    }
}

/// What a tree being built takes, looking at each node once.
#[derive(Default)]
struct TreeSize {
    input: usize,
    nodes: usize,
    attr_bytes: usize,
    /// For a tree that is going to be cleaned.
    cleaning: Option<Cleaning>,
}

impl TreeSize {
    fn measure(&mut self, html: &Html) -> usize {
        let nodes = html.tree.values().len();
        let added = html.tree.values().rev().take(nodes - self.nodes);
        let cleaning = self.cleaning;
        self.attr_bytes += added
            .map(|node| attr_bytes(node) + cleaning.map_or(0, |cleaning| cleaning.bytes(node)))
            .sum::<usize>();
        self.nodes = nodes;
        self.input + nodes * NODE_BYTES + self.attr_bytes + html.errors.len() * ERROR_BYTES
    }
}

fn attr_bytes(node: &Node) -> usize {
    let Node::Element(element) = node else {
        return 0;
    };
    let classes = element
        .attrs()
        .find(|(name, _)| *name == "class")
        .map_or(0, |(_, value)| value.split_ascii_whitespace().count());
    element.attrs.len() * ATTR_BYTES + classes * CLASS_BYTES
}

/// Every method [`HtmlTreeSink`] defines, handed on to it, so the tree is the
/// one it would build alone, unless it is built like the sanitizer's.
impl TreeSink for CountedSink<'_> {
    type Output = mlua::Result<(Html, Charge)>;
    type Handle = NodeId;
    type ElemName<'b>
        = Ref<'b, QualName>
    where
        Self: 'b;

    fn finish(self) -> Self::Output {
        let mut tally = self.tally.into_inner();
        let html = self.inner.finish();
        let bytes = tally.size.measure(&html);
        tally.meter.grow_to(bytes)?;
        Ok((html, tally.meter.into_charge()))
    }

    fn parse_error(&self, msg: Cow<'static, str>) {
        self.inner.parse_error(msg);
        let errors = self.inner.0.borrow().errors.len();
        if errors.is_multiple_of(ERRORS_PER_COUNT) {
            self.count();
        }
    }

    fn set_quirks_mode(&self, mode: QuirksMode) {
        self.inner.set_quirks_mode(mode);
    }

    fn get_document(&self) -> NodeId {
        self.inner.get_document()
    }

    fn same_node(&self, x: &NodeId, y: &NodeId) -> bool {
        self.inner.same_node(x, y)
    }

    fn elem_name<'b>(&'b self, target: &'b NodeId) -> Ref<'b, QualName> {
        self.inner.elem_name(target)
    }

    fn create_element(&self, name: QualName, attrs: Vec<Attribute>, flags: ElementFlags) -> NodeId {
        let integration_point = flags.mathml_annotation_xml_integration_point;
        let element = self.inner.create_element(name, attrs, flags);
        if integration_point && let Some(points) = &self.integration_points {
            points.borrow_mut().insert(element);
        }
        self.count();
        element
    }

    fn create_comment(&self, text: StrTendril) -> NodeId {
        let comment = self.inner.create_comment(text);
        self.count();
        comment
    }

    fn create_pi(&self, target: StrTendril, data: StrTendril) -> NodeId {
        let instruction = self.inner.create_pi(target, data);
        self.count();
        instruction
    }

    fn append_doctype_to_document(
        &self,
        name: StrTendril,
        public_id: StrTendril,
        system_id: StrTendril,
    ) {
        self.inner
            .append_doctype_to_document(name, public_id, system_id);
        self.count();
    }

    fn append(&self, parent: &NodeId, child: NodeOrText<NodeId>) {
        self.inner.append(parent, child);
        self.count();
    }

    fn append_before_sibling(&self, sibling: &NodeId, new_node: NodeOrText<NodeId>) {
        self.inner.append_before_sibling(sibling, new_node);
        self.count();
    }

    fn append_based_on_parent_node(
        &self,
        element: &NodeId,
        prev_element: &NodeId,
        child: NodeOrText<NodeId>,
    ) {
        self.inner
            .append_based_on_parent_node(element, prev_element, child);
        self.count();
    }

    fn remove_from_parent(&self, target: &NodeId) {
        self.inner.remove_from_parent(target);
    }

    fn reparent_children(&self, node: &NodeId, new_parent: &NodeId) {
        self.inner.reparent_children(node, new_parent);
    }

    fn add_attrs_if_missing(&self, target: &NodeId, attrs: Vec<Attribute>) {
        let before = self.attr_count(*target);
        self.inner.add_attrs_if_missing(target, attrs);
        let added = self.attr_count(*target) - before;
        self.tally.borrow_mut().size.attr_bytes += added * ATTR_BYTES;
        self.count();
    }

    fn get_template_contents(&self, target: &NodeId) -> NodeId {
        self.inner.get_template_contents(target)
    }

    fn is_mathml_annotation_xml_integration_point(&self, target: &NodeId) -> bool {
        let points = self.integration_points.as_ref();
        points.is_some_and(|points| points.borrow().contains(target))
    }

    fn mark_script_already_started(&self, node: &NodeId) {
        self.inner.mark_script_already_started(node);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host_memory;

    /// Input such as a run of NULs adds errors and no nodes.
    #[test]
    fn errors_alone_stop_a_sink() {
        let lua = Lua::new();
        host_memory::install(&lua, CHARGE_STEP);
        let sink = CountedSink::new(&lua);
        let stopped = unless_stopped(|| {
            for _ in 0..CHARGE_STEP {
                sink.parse_error(Cow::Borrowed("x"));
            }
            Ok(())
        });
        assert!(stopped.is_err());
    }
}
