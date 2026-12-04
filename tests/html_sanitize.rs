//! `lur.html.sanitize`: untrusted HTML in, safe HTML out.

use lur::runtime::{RunError, Runtime};

const MIB: usize = 1024 * 1024;

/// Run a script that asserts on its own; any Lua error fails the test.
fn run(src: &str) {
    Runtime::new()
        .expect("runtime builds")
        .run(src)
        .expect("script ran without error");
}

fn fails(src: &str) -> String {
    Runtime::new()
        .expect("runtime builds")
        .run(src)
        .expect_err("script should have raised")
        .to_string()
}

#[test]
fn removes_scripts_handlers_and_styles() {
    run(r#"
        local out = lur.html.sanitize([[<p onclick="x()">hi<script>alert(1)</script><style>p{}</style><b>b</b></p>]])
        assert(out == "<p>hi<b>b</b></p>", out)
        local img = lur.html.sanitize([[<img src="a.png" onerror="x()" alt="A">]])
        assert(not img:find("onerror") and img:find('src="a.png"', 1, true), img)
    "#);
}

#[test]
fn unsafe_url_schemes_are_dropped() {
    run(r#"
        for _, bad in ipairs({ "javascript:alert(1)", "JaVaScRiPt:alert(1)", "java\tscript:alert(1)", "data:text/html,x", "vbscript:x" }) do
            local out = lur.html.sanitize('<a href="' .. bad .. '">x</a>')
            assert(not out:find("href", 1, true), bad .. " -> " .. out)
        end
        local ok = lur.html.sanitize([[<a href="https://e.com/a?x=1&y=2">x</a>]])
        assert(ok:find('href="https://e.com/a?x=1&amp;y=2"', 1, true), ok)
        assert(ok:find('rel="noopener noreferrer"', 1, true), ok)
        assert(lur.html.sanitize([[<a href="mailto:a@e.com">m</a>]]):find("mailto:a@e.com", 1, true))
        assert(not lur.html.sanitize([[<a href="ftp://e.com/x">f</a>]]):find("href", 1, true))
    "#);
}

#[test]
fn relative_urls_are_resolved_against_base() {
    run(r#"
        local html = [[<a href="/p/1">a</a><img src="../i.png"><a href="//cdn.e.com/x">c</a>]]
        local out = lur.html.sanitize(html, { base = "https://e.com/blog/post/" })
        assert(out:find('href="https://e.com/p/1"', 1, true), out)
        assert(out:find('src="https://e.com/blog/i.png"', 1, true), out)
        assert(out:find('href="https://cdn.e.com/x"', 1, true), out)
        local plain = lur.html.sanitize(html)
        assert(plain:find('href="/p/1"', 1, true), plain)
    "#);
}

#[test]
fn a_base_with_another_scheme_is_refused() {
    for base in [
        "javascript:alert(1)",
        "data:text/html,x",
        "file:///etc/",
        "ftp://h/d/",
        "mailto:a@e.com",
    ] {
        let err = fails(&format!(
            "lur.html.sanitize('<a href=\"#f\">x</a>', {{ base = '{base}' }})"
        ));
        assert!(
            err.contains("base must be an http or https URL"),
            "{base}: {err}"
        );
    }
    run(r#"
        local out = lur.html.sanitize('<a href="x">x</a>', { base = "HTTP://e.com/" })
        assert(out:find('href="http://e.com/x"', 1, true), out)
    "#);
}

#[test]
fn broken_markup_is_repaired_and_text_escaped() {
    run(r#"
        local out = lur.html.sanitize("<p>1 < 2 & <b>bold")
        assert(out == "<p>1 &lt; 2 &amp; <b>bold</b></p>", out)
        assert(lur.html.sanitize("") == "")
    "#);
}

fn assert_out_of_memory(src: &str) {
    let rt = Runtime::with_memory_limit(16 * MIB).expect("runtime builds");
    let err = rt.run(src).expect_err("must exceed the budget");
    assert!(matches!(err, RunError::OutOfMemory), "got {err:?}");
}

/// Sanitizing a page of a few KiB, made of `first`, 600 formatting tags left
/// open, `then`, and 600 times a `block` that reopens them all.
fn assert_reopening_is_out_of_memory(first: &str, then: &str, block: &str) {
    assert_out_of_memory(&format!(
        "local fonts = {{}}
         for i = 1, 600 do fonts[i] = '<font a=' .. i .. '>' end
         local page = [[{first}]] .. table.concat(fonts) .. [[{then}]] .. string.rep([[{block}]], 600)
         lur.html.sanitize(page)"
    ));
}

#[test]
fn a_page_that_reopens_its_formatting_is_out_of_memory() {
    assert_reopening_is_out_of_memory("<p>", "", "<p>x");
}

/// A `p` would leave the foreign content by itself. An `article` stays in it,
/// and is parsed as HTML only where the integration point is known.
#[test]
fn what_a_mathml_annotation_holds_is_counted_as_html() {
    let first = "<math><annotation-xml encoding='text/html'><article>";
    assert_reopening_is_out_of_memory(first, "", "</article><article>x");
}

/// The sanitizer's parser drops this U+FEFF. Kept, it would be text that
/// reopens the formatting once, and for good.
#[test]
fn a_mark_after_a_script_is_dropped_in_counting_too() {
    let then = "</p><script></script>\u{feff}";
    assert_reopening_is_out_of_memory("<p>", then, "<p>x");
}

/// A link closed by the next one stays open past eight blocks.
#[test]
fn links_held_open_by_blocks_are_counted() {
    assert_out_of_memory(
        r"
        local parts = {}
        for i = 1, 50 do parts[i] = '<a href=' .. i .. '>' .. string.rep('<div>', 8) end
        lur.html.sanitize('<h1>' .. table.concat(parts) .. '</h1>' .. string.rep('<p>x', 2000))
    ",
    );
}

/// Parsing shares the URL among the reopened elements; cleaning copies it.
#[test]
fn a_url_copied_into_each_reopened_element_is_counted() {
    assert_out_of_memory(
        r#"
        local url = '/' .. string.rep('x', 100 * 1024)
        lur.html.sanitize('<p><font href="' .. url .. '">' .. string.rep('<p>x', 600))
    "#,
    );
}

#[test]
fn each_url_an_animation_lists_is_counted_against_the_base() {
    assert_out_of_memory(
        r#"
        local page = '<svg><animate attributeName=href values="' .. string.rep(';', 4000) .. '">'
        lur.html.sanitize(page, { base = 'https://example.com/' .. string.rep('b', 8192) })
    "#,
    );
}

#[test]
fn an_id_shared_by_reopened_elements_is_not_counted_for_each() {
    let rt = Runtime::with_memory_limit(16 * MIB).expect("runtime builds");
    rt.run(
        r#"
        local id = string.rep('x', 100 * 1024)
        lur.html.sanitize('<p><b id="' .. id .. '">' .. string.rep('<p>x', 600))
    "#,
    )
    .expect("fits the budget");
}

#[test]
fn a_large_ordinary_page_is_sanitized_within_a_small_budget() {
    let rt = Runtime::with_memory_limit(16 * MIB).expect("runtime builds");
    rt.run(
        r#"
        local page = string.rep('<div class=x><p>some <b>bold</b> <a href="/p">link</a></p></div>', 2000)
        local clean = string.rep('<div><p>some <b>bold</b> <a href="/p" rel="noopener noreferrer">link</a></p></div>', 2000)
        for _ = 1, 20 do assert(lur.html.sanitize(page) == clean) end
    "#,
    )
    .expect("fits the budget");
}

#[test]
fn argument_errors() {
    assert!(fails("lur.html.sanitize({})").contains("lur.html.sanitize"));
    assert!(fails("lur.html.sanitize('x', { base = 'not a url' })").contains("invalid base"));
}
