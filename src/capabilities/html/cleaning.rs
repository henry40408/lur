//! What cleaning a tree with `ammonia` takes, on top of what is counted for the
//! tree itself.
//!
//! ## Design notes
//!
//! - Elements reopened from one tag share its values while parsing. Cleaning gives
//!   each its own copy of every URL, also in elements it goes on to remove.
//! - Follows `ammonia` 4.2's `clean_dom` and `adjust_node_attributes`. The
//!   absolute URLs they leave alone are counted all the same.

use html5ever::ns;
use scraper::Node;
use scraper::node::Element;

use super::sink::ATTR_BYTES;

/// What an element takes in `ammonia`'s tree over one in `scraper`'s: a list of
/// its own for its children, and its turn in cleaning.
const ELEMENT_BYTES: usize = 40;
/// Of an entry in the map `ammonia` makes of the ids, besides its copy of one.
/// The copies are counted with the input: one for each distinct id.
const ID_BYTES: usize = 160;
/// Of the `String` made for each entry of an animation's list of values, in a
/// list that doubles as it grows.
const ENTRY_BYTES: usize = 48;
/// Percent-encoding makes up to three bytes of one.
const ASCII_GROWTH: usize = 3;
/// Mapping a host name outside ASCII may make more of it.
const OTHER_GROWTH: usize = 8;

#[derive(Clone, Copy)]
pub(super) struct Cleaning {
    /// Of the URL that relative ones are resolved against.
    pub(super) base_len: Option<usize>,
}

impl Cleaning {
    pub(super) fn bytes(self, node: &Node) -> usize {
        let Node::Element(element) = node else {
            return 0;
        };
        // Links get a `rel`.
        let rel = if element.name() == "a" { ATTR_BYTES } else { 0 };
        ELEMENT_BYTES
            + rel
            + id_bytes(element)
            + self.url_bytes(element)
            + self.animation_bytes(element)
    }

    fn url_bytes(self, element: &Element) -> usize {
        element
            .attrs()
            .filter(|(attribute, _)| is_url_attribute(element.name(), attribute))
            .map(|(_, url)| self.copy_bytes(url))
            .sum()
    }

    /// An SVG animation lists URLs in one value, each resolved by itself.
    fn animation_bytes(self, element: &Element) -> usize {
        if element.name.ns != ns!(svg) || !is_animation(element.name()) {
            return 0;
        }
        element
            .attrs()
            .map(|(attribute, value)| match attribute {
                "values" => value.split(';').map(|url| self.listed_bytes(url)).sum(),
                "from" | "to" => self.copy_bytes(value),
                _ => 0,
            })
            .sum()
    }

    /// The list and the string joined from it are held at once.
    fn listed_bytes(self, url: &str) -> usize {
        ENTRY_BYTES + 2 * self.copy_bytes(url)
    }

    fn copy_bytes(self, url: &str) -> usize {
        let Some(base_len) = self.base_len else {
            return url.len();
        };
        let growth = if url.is_ascii() {
            ASCII_GROWTH
        } else {
            OTHER_GROWTH
        };
        base_len + growth * url.len()
    }
}

fn id_bytes(element: &Element) -> usize {
    let has_id = element.attrs().any(|(attribute, _)| attribute == "id");
    if has_id { ID_BYTES } else { 0 }
}

fn is_url_attribute(element: &str, attribute: &str) -> bool {
    match attribute {
        // Attributes are matched by local name. On an HTML element `xlink:href`
        // is the whole of it; elsewhere it is `href`.
        "href" | "xlink:href" | "src" => true,
        "action" => element == "form",
        "data" => element == "object",
        "formaction" => element == "button" || element == "input",
        "ping" => element == "a",
        "poster" => element == "video",
        _ => false,
    }
}

fn is_animation(element: &str) -> bool {
    matches!(
        element,
        "animate" | "animateMotion" | "animateTransform" | "set" | "animateColor"
    )
}
