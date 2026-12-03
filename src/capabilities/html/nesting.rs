//! Keeps `:has` queries off documents nested too deeply to match them on.
//!
//! ## Design notes
//!
//! - `selectors` matches `:has` by recursing once per level of the tree, so deep enough
//!   markup overflows the thread's stack, which aborts the whole process and no `pcall`
//!   can catch. HTML is usually somebody else's, so the query is refused instead.
//! - The limit applies to the whole document, whichever node is queried: an ancestor
//!   combinator makes a query on one node evaluate `:has` above it.
//! - Rejected: matching on a thread with a bigger stack, which still needs a limit;
//!   refusing `:has` altogether.

use ego_tree::iter::Edge;
use mlua::Error;
use scraper::selector::ToCss;
use scraper::{Html, Selector};

/// Deepest element nesting a `:has` query accepts. A release build on a 2 MiB server
/// thread survives about seven times this, however deeply the Lua calls around the query
/// are nested.
const MAX_HAS_DEPTH: usize = 1024;

/// Raise if matching `selector` on a document `depth` elements deep is not safe.
/// `depth` is only asked for when the answer depends on it.
pub(super) fn check(selector: &Selector, depth: impl FnOnce() -> usize) -> mlua::Result<()> {
    // The parsed selector, because the source may spell it `:HAS(` or with escapes. A
    // quoted ":has(" counts too: erring that way only refuses a query on a document this deep.
    if !selector.to_css_string().contains(":has(") {
        return Ok(());
    }
    let depth = depth();
    if depth <= MAX_HAS_DEPTH {
        return Ok(());
    }
    Err(Error::runtime(format!(
        "lur.html: ':has' needs a document nested at most {MAX_HAS_DEPTH} elements deep, \
         this one is {depth}"
    )))
}

/// The most elements on any path from the root of `html` downwards.
pub(super) fn element_depth(html: &Html) -> usize {
    let (mut depth, mut deepest) = (0_usize, 0);
    for edge in html.tree.root().traverse() {
        match edge {
            Edge::Open(node) if node.value().is_element() => {
                depth += 1;
                deepest = deepest.max(depth);
            }
            Edge::Close(node) if node.value().is_element() => depth -= 1,
            _ => {}
        }
    }
    deepest
}
