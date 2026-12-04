use lur::runtime::Runtime;

/// Run a script that asserts on its own; any Lua error fails the test.
fn run(src: &str) {
    Runtime::new()
        .expect("runtime builds")
        .run(src)
        .expect("script ran without error");
}

#[test]
fn html_select_text_attr() {
    run(r#"
local doc = lur.html.parse([[<ul><li class="a"><a href="/x">One</a></li><li><a href="/y">Two &amp; Co</a></li></ul>]])
local links = doc:select("li a")
assert(#links == 2, "two links")
assert(links[1]:text() == "One")
assert(links[2]:text() == "Two & Co", "entities decoded")
assert(links[1]:attr("href") == "/x")
assert(links[1]:attr("nope") == nil)
assert(links[1]:tag() == "a")
assert(doc:select_one("li.a"):attr("class") == "a")
assert(doc:select_one("table") == nil)
assert(#doc:select("table") == 0)
"#);
}

#[test]
fn html_text_trim_option() {
    run(r#"
local doc = lur.html.parse("<p> \n  hi <b>there</b> \t</p><i>  </i>")
local p = doc:select_one("p")
assert(p:text() == " \n  hi there \t", "default untrimmed")
assert(p:text({ trim = true }) == "hi there")
assert(p:text({ trim = false }) == " \n  hi there \t")
assert(p:text({}) == p:text())
assert(doc:select_one("i"):text({ trim = true }) == "")
local ok, err = pcall(function() return p:text({ trim = "yes" }) end)
assert(not ok and tostring(err):find("opts.trim must be boolean", 1, true), tostring(err))
ok, err = pcall(function() return p:text(5) end)
assert(not ok and tostring(err):find("must be string or table", 1, true), tostring(err))
"#);
}

#[test]
fn html_text_css_shorthand() {
    run(r#"
local doc = lur.html.parse("<h1> Title </h1><p>a<b>b</b></p><i></i><ul><li>x</li></ul>")
assert(doc:text("h1") == " Title ", "untrimmed, first match")
assert(doc:text("p") == "ab")
assert(doc:text("i") == "", "match without text is empty string")
assert(doc:text("table") == nil, "no match is nil")
assert(doc:select_one("ul"):text("li") == "x", "also on elements")
assert(doc:select_one("ul"):text("p") == nil, "no match under an element")
assert(doc:text(nil) == doc:text(), "nil still means the full text")
local ok2, err2 = pcall(function() return doc:text("p", { trim = true }) end)
assert(not ok2 and tostring(err2):find("at most 1 argument", 1, true), tostring(err2))
local ok, err = pcall(function() return doc:text("[") end)
assert(not ok and tostring(err):find("invalid selector", 1, true), tostring(err))
"#);
}

#[test]
fn html_nested_select_and_navigation() {
    run(r#"
local doc = lur.html.parse("<table><tr><td>1</td><td>2</td></tr><tr><td>3</td><td>4</td></tr></table>")
local rows = doc:select("tr")
assert(#rows == 2)
assert(rows[2]:select("td")[1]:text() == "3", "scoped to the row")
assert(#rows[1]:children() == 2)
assert(rows[1]:children()[2]:parent():tag() == "tr")
assert(rows[1]:select_one("td"):html() == "<td>1</td>")
assert(rows[1]:inner_html() == "<td>1</td><td>2</td>")
local attrs = lur.html.parse('<p id="i" data-x="y">z</p>'):select_one("p"):attrs()
assert(attrs.id == "i" and attrs["data-x"] == "y")
"#);
}

#[test]
fn html_survives_cache_eviction() {
    // More live documents than cache slots: nodes must re-parse transparently.
    run(r#"
local nodes = {}
for i = 1, 20 do
  nodes[i] = lur.html.parse("<div><b>" .. i .. "</b></div>"):select_one("b")
end
for i = 1, 20 do
  assert(nodes[i]:text() == tostring(i), "node " .. i)
end
"#);
}

#[test]
fn html_has_is_refused_on_deeply_nested_documents() {
    run(r#"
local doc = lur.html.parse(string.rep("<object>", 20000) .. "<span></span>")
local queries = {
  function() return doc:select(":has(span object)") end,
  function() return doc:select_one("object:not(:has(b))") end,
  function() return doc:text(":is(:has(b))") end,
  function() return doc:select(":HAS(b)") end,
  function() return doc:select(":h\\61s(b)") end,
  function() return doc:select_one("span"):select("object:has(b) i") end,
}
for i, query in ipairs(queries) do
  local ok, err = pcall(query)
  assert(not ok and tostring(err):find("':has' needs a document nested at most 1024", 1, true),
    i .. ": " .. tostring(err))
end
assert(#doc:select("span") == 1, "other selectors still work")
assert(#doc:select('[title=":has"]') == 0)
"#);
}

#[test]
fn html_has_depth_limit_is_inclusive() {
    run(r#"
-- html, body and span add three elements to the objects.
local function nested(objects)
  return lur.html.parse(string.rep("<object>", objects) .. "<span></span>")
end
assert(#nested(1021):select("body:has(span)") == 1)
local ok, err = pcall(function() return nested(1022):select("body:has(span)") end)
assert(not ok and tostring(err):find("this one is 1025", 1, true), tostring(err))
"#);
}

#[test]
fn html_rejects_bad_input() {
    run(r#"
local ok, err = pcall(function() return lur.html.parse("<p>x</p>"):select("p[") end)
assert(not ok and tostring(err):find("invalid selector"), tostring(err))
local ok2, err2 = pcall(lur.html.parse, {})
assert(not ok2 and tostring(err2):find("argument #1 must be string"), tostring(err2))
-- invalid UTF-8 is replaced, not rejected
assert(lur.html.parse("<p>\255</p>"):select_one("p"):text() == "\u{FFFD}")
"#);
}

#[test]
fn feed_rss_basic() {
    run(r#"
local xml = lur.feed.rss(
  { title = "T & U", link = "https://e.com", feed_url = "https://e.com/f.xml", language = "zh-TW" },
  { { title = "<One>", link = "https://e.com/1", date = 0, author = "me", categories = { "a", "b" },
      content = "<p>hi</p>", summary = "sum",
      enclosure = { url = "https://e.com/a.mp3", type = "audio/mpeg", length = 5 } } }
)
local function has(s) assert(xml:find(s, 1, true), "missing: " .. s .. "\n" .. xml) end
has('<?xml version="1.0" encoding="UTF-8"?>')
has("<title>T &amp; U</title>")
has("<title>&lt;One&gt;</title>")
has('<guid isPermaLink="true">https://e.com/1</guid>')
has("<pubDate>Thu, 1 Jan 1970 00:00:00 +0000</pubDate>")
has("<category>b</category>")
has("<description>sum</description>")
has("<content:encoded>&lt;p&gt;hi&lt;/p&gt;</content:encoded>")
has('<enclosure url="https://e.com/a.mp3" length="5" type="audio/mpeg"/>')
has('<atom:link href="https://e.com/f.xml" rel="self"')
"#);
}

#[test]
fn feed_atom_basic() {
    run(r#"
local xml = lur.feed.atom(
  { title = "T", link = "https://e.com" },
  { { title = "One", guid = "tag:e,1", date = 1700000000000, content = "<p>x</p>" } }
)
local function has(s) assert(xml:find(s, 1, true), "missing: " .. s .. "\n" .. xml) end
has('<feed xmlns="http://www.w3.org/2005/Atom">')
has("<id>https://e.com</id>")
has("<id>tag:e,1</id>")
has("<updated>2023-11-14T22:13:20Z</updated>")
has('<content type="html">&lt;p&gt;x&lt;/p&gt;</content>')
"#);
}

#[test]
fn feed_json_round_trips() {
    run(r#"
local s = lur.feed.json(
  { title = "T", link = "https://e.com" },
  { { title = "One", link = "https://e.com/1", date = 0, content = "<p>x</p>", author = "me", categories = { "t" } } }
)
local f = lur.json.decode(s)
assert(f.version == "https://jsonfeed.org/version/1.1")
assert(f.home_page_url == "https://e.com")
local it = f.items[1]
assert(it.id == "https://e.com/1" and it.url == it.id)
assert(it.date_published == "1970-01-01T00:00:00Z")
assert(it.content_html == "<p>x</p>" and it.authors[1].name == "me" and it.tags[1] == "t")
"#);
}

#[test]
fn feed_strips_illegal_xml_chars() {
    run(r#"
local xml = lur.feed.rss({ title = "T", link = "l" }, { { title = "a\1b\11c", link = "l" } })
assert(xml:find("<title>abc</title>", 1, true), xml)
"#);
}

#[test]
fn feed_validates_input() {
    run(r#"
local function fails(f, needle)
  local ok, err = pcall(f)
  assert(not ok and tostring(err):find(needle, 1, true), tostring(err))
end
fails(function() lur.feed.rss({ link = "l" }, {}) end, "meta.title is required")
fails(function() lur.feed.rss({ title = "t" }, {}) end, "meta.link is required")
fails(function() lur.feed.atom({ title = "t" }, {}) end, "meta.id or meta.link")
fails(function() lur.feed.rss({ title = "t", link = "l" }, { { link = "x" } }) end, "items[1].title is required")
fails(function() lur.feed.rss({ title = "t", link = "l" }, { { title = 1.5 } }) end, "")
fails(function() lur.feed.rss({ title = "t", link = "l" }, { { title = "x", date = 1.5 } }) end, "items[1].date")
fails(function() lur.feed.atom({ title = "t", link = "l" }, { { title = "x" } }) end, "needs guid or link")
fails(function() lur.feed.json({ title = "t" }, { { title = "x", categories = { 1 } } }) end, "categories")
"#);
}

#[test]
fn feed_skip_invalid_skips_untitled_items() {
    run(r#"
local meta = { title = "T", link = "https://e.com" }
local items = {
  { title = "A", link = "https://e.com/a" },
  { link = "https://e.com/no-title" },
  { title = "   ", link = "https://e.com/blank" },
  { title = "", link = "https://e.com/empty" },
  { title = "B", link = "https://e.com/b" },
}
local opts = { skip_invalid = true }
for _, fmt in ipairs({ "rss", "atom", "json" }) do
  local out = lur.feed[fmt](meta, items, opts)
  assert(out:find("no-title", 1, true) == nil, fmt)
  assert(out:find("blank", 1, true) == nil, fmt)
  assert(out:find("empty", 1, true) == nil, fmt)
  assert(out:find("/b", 1, true) ~= nil, fmt)
end
-- Unicode whitespace counts as blank
local u = lur.feed.rss(meta, { { title = "\u{3000}", link = "https://e.com/ideo" }, { title = "\u{00A0}", link = "https://e.com/nbsp" } }, opts)
assert(u:find("ideo", 1, true) == nil and u:find("nbsp", 1, true) == nil)
-- default still raises
local ok, err = pcall(lur.feed.rss, meta, items)
assert(not ok and tostring(err):find("items[2].title is required", 1, true), tostring(err))
-- other problems still raise, even with skip_invalid
ok, err = pcall(lur.feed.rss, meta, { { title = "x", date = 1.5 } }, opts)
assert(not ok and tostring(err):find("items[1].date", 1, true), tostring(err))
ok, err = pcall(lur.feed.rss, meta, { { title = 5 } }, opts)
assert(not ok, "non-string title is not skipped")
ok, err = pcall(lur.feed.rss, meta, { "x" }, opts)
assert(not ok and tostring(err):find("must be a table", 1, true), tostring(err))
-- bad opts
ok, err = pcall(lur.feed.rss, meta, items, { skip_invalid = "yes" })
assert(not ok and tostring(err):find("opts.skip_invalid must be boolean", 1, true), tostring(err))
ok, err = pcall(lur.feed.rss, meta, items, true)
assert(not ok and tostring(err):find("argument #3 must be table", 1, true), tostring(err))
"#);
}
