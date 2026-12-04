//! CSS queries that check the deadline between elements. These are `scraper`'s own walks
//! (`ElementRef::select`, `Html::select`) written out, because its iterators
//! offer no place for the check. Matching is still `selectors`', with one
//! cache per query, so `:nth-*` and `:has` cost what they did.

use cssparser::ToCss;
use mlua::Lua;
use scraper::error::SelectorErrorKind;
use scraper::selector::{Parser, Simple};
use scraper::{ElementRef, Html};
use selectors::matching::{
    self, MatchingContext, MatchingForInvalidation, MatchingMode, NeedsSelectorFlags, QuirksMode,
    SelectorCaches,
};
use selectors::parser::{ParseRelative, SelectorList};

use crate::runtime::{DeadlinePoll, check_deadline};

/// A comma-separated selector group.
pub(super) struct Query {
    selectors: SelectorList<Simple>,
    uses_has: bool,
}

impl Query {
    pub(super) fn parse(css: &str) -> mlua::Result<Self> {
        let selectors =
            SelectorList::parse(&Parser, &mut cssparser::Parser::new(css), ParseRelative::No)
                .map_err(|e| {
                    let e = SelectorErrorKind::from(e);
                    mlua::Error::runtime(format!("lur.html: invalid selector '{css}': {e}"))
                })?;
        // `selectors` has no flag for `:has`. Its own spelling of the parsed list is
        // searched, because the source may say `:HAS(` or use escapes. A quoted
        // ":has(" counts too, which only errs on the careful side.
        let uses_has = selectors.to_css_string().contains(":has(");
        Ok(Self {
            selectors,
            uses_has,
        })
    }

    /// Whether any selector of the group has a `:has`.
    pub(super) fn uses_has(&self) -> bool {
        self.uses_has
    }

    /// The matches under `scope` (itself excluded), or in all of `html`
    /// without one. Ends with an error once the deadline has passed.
    pub(super) fn matches_in<'a>(
        &'a self,
        lua: &'a Lua,
        html: &'a Html,
        scope: Option<ElementRef<'a>>,
    ) -> impl Iterator<Item = mlua::Result<ElementRef<'a>>> {
        let mut candidates = candidates(html, scope);
        let mut caches = SelectorCaches::default();
        let mut poll = DeadlinePoll::new(lua);
        std::iter::from_fn(move || {
            for element in candidates.by_ref() {
                // With `:has`, one element can cost too much to leave a stride of
                // them unchecked.
                let checked = if self.uses_has {
                    check_deadline(lua)
                } else {
                    poll.step()
                };
                if let Err(e) = checked {
                    return Some(Err(e));
                }
                if self.matches(element, scope, &mut caches) {
                    return Some(Ok(element));
                }
            }
            None
        })
    }

    fn matches(
        &self,
        element: ElementRef<'_>,
        scope: Option<ElementRef<'_>>,
        caches: &mut SelectorCaches,
    ) -> bool {
        let mut context = MatchingContext::new(
            MatchingMode::Normal,
            None,
            caches,
            QuirksMode::NoQuirks,
            NeedsSelectorFlags::No,
            MatchingForInvalidation::No,
        );
        context.scope_element = scope.map(|s| scraper::Element::opaque(&s));
        self.selectors
            .slice()
            .iter()
            .any(|s| matching::matches_selector(s, 0, None, &element, &mut context))
    }
}

/// The elements a query looks at, in `scraper`'s order.
fn candidates<'a>(
    html: &'a Html,
    scope: Option<ElementRef<'a>>,
) -> Box<dyn Iterator<Item = ElementRef<'a>> + 'a> {
    match scope {
        // The first step of a traversal opens the scope itself.
        Some(scope) => Box::new(scope.traverse().skip(1).filter_map(|edge| match edge {
            ego_tree::iter::Edge::Open(node) => ElementRef::wrap(node),
            ego_tree::iter::Edge::Close(_) => None,
        })),
        // A node without a parent was detached while parsing.
        None => Box::new(
            html.tree
                .nodes()
                .filter_map(ElementRef::wrap)
                .filter(|element| element.parent().is_some()),
        ),
    }
}

#[cfg(test)]
mod tests {
    use scraper::Selector;

    use super::*;
    use crate::runtime::lua_past_deadline;

    const PAGE: &str = "<div id=a class=x><ul><li>1<li class=x>2<li><p>3</p></ul>\
        <table>stray<tr><td data-k=v>4</table><b><i>5</b>6</i></div><div><span></span></div>";

    const SELECTORS: &[&str] = &[
        "li",
        "div li",
        "div > ul > li",
        "li + li",
        "li ~ li",
        ".x, #a, td",
        "[data-k=v]",
        "li:first-child",
        "li:nth-child(2n+1)",
        "li:nth-last-of-type(1)",
        "div:has(p)",
        "div:not(.x)",
        ":scope > li",
        ":root",
        "html",
        "*",
    ];

    #[test]
    fn matches_what_scraper_matches_in_the_same_order() {
        let lua = Lua::new();
        let html = Html::parse_document(PAGE);
        let scopes = std::iter::once(None).chain(
            ["div", "ul", "html"].map(|css| html.select(&Selector::parse(css).unwrap()).next()),
        );
        for scope in scopes {
            for css in SELECTORS {
                let theirs = Selector::parse(css).unwrap();
                let expected: Vec<_> = match scope {
                    Some(el) => el.select(&theirs).map(|e| e.id()).collect(),
                    None => html.select(&theirs).map(|e| e.id()).collect(),
                };
                let ours: Vec<_> = Query::parse(css)
                    .unwrap()
                    .matches_in(&lua, &html, scope)
                    .map(|found| found.unwrap().id())
                    .collect();
                let under = scope.map(|e| e.value().name());
                assert_eq!(ours, expected, "{css} under {under:?}");
            }
        }
    }

    #[test]
    fn a_query_gives_up_past_the_deadline() {
        let lua = lua_past_deadline();
        let html = Html::parse_document(PAGE);
        let query = Query::parse("li").unwrap();
        let first = query.matches_in(&lua, &html, None).next();
        assert!(matches!(first, Some(Err(_))));
    }

    #[test]
    fn rejects_a_bad_selector_with_scrapers_message() {
        for css in ["", "a >", "li:nth-child(", "::before"] {
            let theirs = Selector::parse(css).unwrap_err().to_string();
            let ours = Query::parse(css).err().expect("rejected").to_string();
            assert!(ours.ends_with(&theirs), "{ours} / {theirs}");
        }
    }
}
