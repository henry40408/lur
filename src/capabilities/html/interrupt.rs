//! HTML parsing and serializing that watch the deadline. Both can take
//! quadratic time on hostile input, in one native call each: parsing deeply
//! nested markup, and writing out text with many characters to escape. The
//! parser pulls its input through a reader and the serializer pushes its
//! output through a writer, so the check goes there, between one piece and
//! the next.

use std::io::{self, BufWriter, Read, Write};

use html5ever::driver::ParseOpts;
use html5ever::serialize::{Serialize, SerializeOpts, TraversalScope};
use html5ever::tendril::TendrilSink;
use mlua::Lua;
use scraper::{Html, HtmlTreeSink};

use crate::runtime::{check_deadline, deadline_error};

/// [`Html::parse_document`], a few KiB at a time.
pub(super) fn parse_document(lua: &Lua, text: &str) -> mlua::Result<Html> {
    html5ever::driver::parse_document(
        HtmlTreeSink::new(Html::new_document()),
        ParseOpts::default(),
    )
    .from_utf8()
    .read_from(&mut DeadlineReader::new(lua, text.as_bytes()))
    .map_err(|_expired| deadline_error())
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

/// The text `write` produces, unless the deadline passes first.
pub(super) fn collect(
    lua: &Lua,
    write: impl FnOnce(&mut Output<'_>) -> io::Result<()>,
) -> mlua::Result<String> {
    let sink = DeadlineWriter {
        lua,
        written: Vec::new(),
    };
    let mut out = BufWriter::with_capacity(OUTPUT_PER_CHECK, sink);
    write(&mut out).map_err(|_expired| deadline_error())?;
    let sink = out.into_inner().map_err(|_expired| deadline_error())?;
    String::from_utf8(sink.written).map_err(|e| mlua::Error::runtime(format!("lur.html: {e}")))
}

/// Input for a parser that reads until the end, and fails past the deadline.
pub(super) struct DeadlineReader<'a> {
    lua: &'a Lua,
    rest: &'a [u8],
}

impl<'a> DeadlineReader<'a> {
    pub(super) fn new(lua: &'a Lua, input: &'a [u8]) -> Self {
        Self { lua, rest: input }
    }
}

impl Read for DeadlineReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        check_deadline(self.lua).map_err(|_passed| expired())?;
        self.rest.read(buf)
    }
}

pub(super) struct DeadlineWriter<'a> {
    lua: &'a Lua,
    written: Vec<u8>,
}

impl Write for DeadlineWriter<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        check_deadline(self.lua).map_err(|_passed| expired())?;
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
            let ours = parse_document(&lua, &page).unwrap();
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
