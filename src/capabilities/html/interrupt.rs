//! HTML parsing and serializing that watch the deadline. Both can take
//! quadratic time on hostile input, in one native call each: parsing deeply
//! nested markup, and writing out text with many characters to escape. The
//! parser is fed a piece at a time and the serializer pushes its output through
//! a writer, so the check goes there, between one piece and the next, and what
//! is built is counted against the VM's host budget.

use std::io::{self, BufWriter, Read, Write};

use html5ever::driver::ParseOpts;
use html5ever::serialize::{Serialize, SerializeOpts, TraversalScope};
use html5ever::tendril::{StrTendril, TendrilSink};
use html5ever::tokenizer::TokenizerOpts;
use html5ever::{QualName, local_name, ns};
use mlua::Lua;
use scraper::Html;

use super::cleaning::Cleaning;
use super::sink::{self, CountedSink};
use crate::host_memory::{Charge, Meter};
use crate::runtime::{check_deadline, deadline_error};

const INPUT_PER_CHECK: usize = 4096;

const BYTE_ORDER_MARK: char = '\u{feff}';

/// [`Html::parse_document`], a few KiB at a time, unless the deadline passes or
/// the tree outgrows the VM's host budget. The charge for the tree is the
/// caller's to keep with it.
pub(super) fn parse_document(lua: &Lua, text: &str) -> mlua::Result<(Html, Charge)> {
    sink::unless_stopped(|| parse_pieces(lua, text))
}

/// The charge for the tree `ammonia` builds from `text`, found by building it
/// here and dropping it. `ammonia` does not share its parser, so this one is made
/// and read the same way: any difference can make another tree. With these
/// default options, for one, a U+FEFF right after a `</script>` is dropped.
pub(super) fn count_sanitizer_tree(
    lua: &Lua,
    text: &str,
    cleaning: Cleaning,
) -> mlua::Result<Charge> {
    sink::unless_stopped(|| {
        let sink = CountedSink::like_sanitizer(lua, cleaning);
        // Twice: cleaning copies each distinct id, and the length of the input
        // is about the most those can add up to.
        sink.count_input(2 * text.len());
        let context = QualName::new(None, ns!(html), local_name!("div"));
        let opts = ParseOpts::default();
        let parser = html5ever::driver::parse_fragment(sink, opts, context, vec![], false);
        let read = parser
            .from_utf8()
            .read_from(&mut DeadlineReader::new(lua, text));
        let (_tree, charge) = read.map_err(|_expired| deadline_error())??;
        Ok(charge)
    })
}

fn parse_pieces(lua: &Lua, text: &str) -> mlua::Result<(Html, Charge)> {
    // The tokenizer would drop a U+FEFF at the start of any piece, so the byte
    // order mark is taken off here instead.
    let text = text.strip_prefix(BYTE_ORDER_MARK).unwrap_or(text);
    let opts = ParseOpts {
        tokenizer: TokenizerOpts {
            discard_bom: false,
            ..TokenizerOpts::default()
        },
        ..ParseOpts::default()
    };
    let mut parser = html5ever::driver::parse_document(CountedSink::new(lua), opts);
    for piece in pieces(text) {
        check_deadline(lua)?;
        parser.tokenizer.sink.sink.count_input(piece.len());
        parser.process(StrTendril::from_slice(piece));
    }
    parser.finish()
}

/// `text` in pieces of about [`INPUT_PER_CHECK`] bytes, cut between characters.
fn pieces(mut text: &str) -> impl Iterator<Item = &str> {
    std::iter::from_fn(move || {
        if text.is_empty() {
            return None;
        }
        let (piece, rest) = text.split_at(text.floor_char_boundary(INPUT_PER_CHECK));
        text = rest;
        Some(piece)
    })
}

/// `node` as markup, as `scraper`'s own `html()` and `inner_html()` write it.
pub(super) fn serialize(
    lua: &Lua,
    node: &impl Serialize,
    traversal_scope: TraversalScope,
) -> mlua::Result<String> {
    let opts = SerializeOpts {
        scripting_enabled: false,
        traversal_scope,
        create_missing_parent: false,
    };
    collect(lua, |out| html5ever::serialize::serialize(out, node, opts))
}

/// Where [`collect`] takes text. The serializer writes many tiny pieces; the
/// buffer gathers them so that the time is looked at once for every few KiB.
pub(super) type Output<'a> = BufWriter<DeadlineWriter<'a>>;

const OUTPUT_PER_CHECK: usize = 4096;

/// The text `write` produces, unless the deadline passes first or the text
/// outgrows the VM's host budget.
pub(super) fn collect(
    lua: &Lua,
    write: impl FnOnce(&mut Output<'_>) -> io::Result<()>,
) -> mlua::Result<String> {
    let sink = DeadlineWriter {
        lua,
        written: Vec::new(),
        meter: Meter::new(lua),
        stopped: None,
    };
    let mut out = BufWriter::with_capacity(OUTPUT_PER_CHECK, sink);
    let wrote = write(&mut out).and_then(|()| out.flush());
    let (sink, _unwritten) = out.into_parts();
    if let Some(why) = sink.stopped {
        return Err(why);
    }
    wrote.map_err(|e| mlua::Error::runtime(format!("lur.html: {e}")))?;
    String::from_utf8(sink.written).map_err(|e| mlua::Error::runtime(format!("lur.html: {e}")))
}

/// Input for a parser that reads until the end, and fails past the deadline.
pub(super) struct DeadlineReader<'a> {
    lua: &'a Lua,
    text: &'a str,
    read: usize,
}

impl<'a> DeadlineReader<'a> {
    pub(super) fn new(lua: &'a Lua, text: &'a str) -> Self {
        Self { lua, text, read: 0 }
    }
}

impl Read for DeadlineReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        check_deadline(self.lua).map_err(|_passed| expired())?;
        let end = read_end(self.text, self.read, buf.len());
        let count = end - self.read;
        buf[..count].copy_from_slice(&self.text.as_bytes()[self.read..end]);
        self.read = end;
        Ok(count)
    }
}

/// Where a read that starts `from` bytes into `text` and holds `room` bytes
/// ends: between characters, and not before a U+FEFF, which the tokenizer takes
/// for a byte order mark and drops wherever a piece begins with one. A run of
/// them longer than a read loses some all the same.
fn read_end(text: &str, from: usize, room: usize) -> usize {
    let fits = from.saturating_add(room).min(text.len());
    let whole = text.floor_char_boundary(fits);
    // No room for even one character.
    if whole <= from {
        return fits;
    }
    let mut end = whole;
    while end > from && text.as_bytes()[end..].starts_with("\u{feff}".as_bytes()) {
        end = text.floor_char_boundary(end - 1);
    }
    if end > from { end } else { whole }
}

pub(super) struct DeadlineWriter<'a> {
    lua: &'a Lua,
    written: Vec<u8>,
    /// Counts `written`: a tree may share one long value among many elements.
    meter: Meter<'a>,
    stopped: Option<mlua::Error>,
}

impl DeadlineWriter<'_> {
    fn admit(&mut self, more: usize) -> mlua::Result<()> {
        check_deadline(self.lua)?;
        self.meter.grow_to(self.written.len() + more)
    }
}

impl Write for DeadlineWriter<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if let Err(why) = self.admit(buf.len()) {
            self.stopped = Some(why);
            return Err(io::Error::other("writing stopped"));
        }
        self.written.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Not `ErrorKind::Interrupted`, which callers retry forever.
fn expired() -> io::Error {
    io::Error::other("deadline passed")
}

#[cfg(test)]
mod tests {
    use scraper::Selector;

    use super::*;
    use crate::runtime::lua_past_deadline;

    const PIECE: &str = "é漢🦀&amp;&notin;\r\n<!DOCTYPE x><!--c--><p a='&lt;'>\u{a0}\
        <script>1<2</script><table>t<tr><td></table><textarea></p></textarea>";

    /// Constructs a parser must carry from one read to the next, each shifted
    /// across a read boundary.
    fn pages() -> impl Iterator<Item = String> {
        (0..PIECE.len())
            .filter(|at| PIECE.is_char_boundary(*at))
            .step_by(3)
            .map(|at| format!("{}{PIECE}", "x".repeat(4096 - at)))
    }

    /// A U+FEFF where a read of 4 KiB would begin, or would cut it in two.
    fn marked() -> impl Iterator<Item = String> {
        (4093..=4096).map(|at| format!("{}\u{feff}b", "a".repeat(at)))
    }

    #[test]
    fn a_u_feff_inside_the_text_survives_reading_in_pieces() {
        let lua = Lua::new();
        for page in marked() {
            let (ours, _charge) = parse_document(&lua, &page).unwrap();
            assert_eq!(ours.tree, Html::parse_document(&page).tree);
            let sanitizer = ammonia::Builder::default();
            let reader = DeadlineReader::new(&lua, &page);
            let ours = sanitizer.clean_from_reader(reader).unwrap();
            assert_eq!(ours.to_string(), sanitizer.clean(&page).to_string());
        }
    }

    #[test]
    fn parsing_and_writing_give_up_past_the_deadline() {
        let lua = lua_past_deadline();
        assert!(parse_document(&lua, "<p>x</p>").is_err());
        let html = Html::parse_document("<p>x</p>");
        assert!(serialize(&lua, &html, TraversalScope::IncludeNode).is_err());
    }

    #[test]
    fn reading_in_pieces_parses_and_writes_as_scraper_does() {
        let lua = Lua::new();
        let long = format!("\u{feff}<p>{}</p>", "é&<".repeat(5000));
        for page in pages().chain([long]) {
            let theirs = Html::parse_document(&page);
            let (ours, _charge) = parse_document(&lua, &page).unwrap();
            assert_eq!(ours.tree, theirs.tree);
            let written = serialize(&lua, &ours, TraversalScope::IncludeNode).unwrap();
            assert_eq!(written, theirs.html());
            let body = Selector::parse("body").unwrap();
            let body = ours.select(&body).next().unwrap();
            let inner = serialize(&lua, &body, TraversalScope::ChildrenOnly(None)).unwrap();
            assert_eq!(inner, body.inner_html());
        }
    }
}
