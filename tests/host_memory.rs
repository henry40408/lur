//! `--memory` also caps what native code holds for a VM outside the Lua heap.

use lur::runtime::{RunError, Runtime};

const MIB: usize = 1024 * 1024;

fn runtime(memory: usize) -> Runtime {
    Runtime::with_memory_limit(memory).expect("runtime builds")
}

fn assert_runs(memory: usize, src: &str) {
    runtime(memory).run(src).expect("fits the budget");
}

fn assert_out_of_memory(rt: &Runtime, src: &str) {
    let err = rt.run(src).expect_err("must exceed the budget");
    assert!(matches!(err, RunError::OutOfMemory), "got {err:?}");
}

#[test]
fn dropped_html_documents_make_room_again() {
    assert_runs(
        32 * MIB,
        "local page = string.rep('<p>some text</p>', 20000)
         for _ = 1, 50 do
           local doc = lur.html.parse(page)
           assert(doc:select_one('p'):text() == 'some text')
         end",
    );
}

#[test]
fn kept_html_documents_use_up_the_budget() {
    assert_out_of_memory(
        &runtime(16 * MIB),
        "local page = string.rep('<p>some text</p>', 20000)
         local kept = {}
         for i = 1, 80 do kept[i] = lur.html.parse(page .. i) end",
    );
}

#[test]
fn one_large_html_document_is_refused_while_it_is_parsed() {
    assert_out_of_memory(
        &runtime(8 * MIB),
        "lur.html.parse(string.rep('<i></i>', 300000))",
    );
}

#[test]
fn live_html_documents_cost_their_text_once_their_trees_are_dropped() {
    // Thirty trees would not fit; eight cached ones and thirty texts do.
    assert_runs(
        24 * MIB,
        "local docs = {}
         for i = 1, 30 do docs[i] = lur.html.parse(string.rep('<p>some text</p>', 6000)) end
         for _, doc in docs do assert(doc:select_one('p')) end",
    );
}

#[test]
fn cached_html_trees_give_way_when_room_is_short() {
    // Not even the six trees fit together, so each query reparses as needed.
    assert_runs(
        8 * MIB,
        "local docs = {}
         for i = 1, 6 do docs[i] = lur.html.parse(string.rep('<p>some text</p>', 6000)) end
         for _ = 1, 2 do
           for _, doc in docs do assert(doc:select_one('p')) end
         end",
    );
}

#[test]
fn dropped_xml_documents_make_room_again() {
    assert_runs(
        32 * MIB,
        "local feed = '<r>' .. string.rep('<a>t</a>', 20000) .. '</r>'
         for _ = 1, 50 do
           assert(lur.xml.parse(feed):select_one('r/a'):text() == 't')
         end",
    );
}

#[test]
fn one_large_xml_document_is_refused_while_it_is_parsed() {
    assert_out_of_memory(
        &runtime(8 * MIB),
        "lur.xml.parse('<r>' .. string.rep('<a/>', 300000) .. '</r>')",
    );
}

#[test]
fn encoding_a_string_listed_many_times_is_refused() {
    assert_out_of_memory(
        &runtime(16 * MIB),
        "local s = string.rep('x', 1024 * 1024)
         lur.json.encode(table.create(100, s))",
    );
}

#[test]
fn what_an_encoding_took_is_given_back() {
    assert_runs(
        32 * MIB,
        "local s = string.rep('x', 1024 * 1024)
         for _ = 1, 50 do lur.json.encode({ s, s, s, s }) end",
    );
}

#[test]
fn a_feed_repeating_one_item_is_refused() {
    assert_out_of_memory(
        &runtime(16 * MIB),
        "local item = { title = 't', link = 'l', content = string.rep('x', 1024 * 1024) }
         lur.feed.json({ title = 'f' }, table.create(100, item))",
    );
}

#[test]
fn a_feed_item_repeating_one_category_is_refused() {
    assert_out_of_memory(
        &runtime(16 * MIB),
        "local tags = table.create(100, string.rep('x', 1024 * 1024))
         lur.feed.json({ title = 'f' }, { { title = 't', link = 'l', categories = tags } })",
    );
}

#[test]
fn a_very_long_map_is_refused_and_a_limit_makes_it_fit() {
    let items = "local items = table.create(100000, 1)
                 local function id(x) return x end\n";
    assert_out_of_memory(
        &runtime(32 * MIB),
        &format!("{items} lur.async.map(items, id)"),
    );
    assert_runs(
        32 * MIB,
        &format!("{items} assert(#lur.async.map(items, id, {{ limit = 8 }}) == 100000)"),
    );
}

#[test]
fn every_combinator_counts_its_tasks() {
    for name in ["all", "settled", "race", "any"] {
        assert_out_of_memory(
            &runtime(32 * MIB),
            &format!("lur.async.{name}(table.create(100000, function() end))"),
        );
    }
}

#[test]
fn a_vm_that_ran_out_is_usable_again() {
    let rt = runtime(8 * MIB);
    assert_out_of_memory(&rt, "lur.html.parse(string.rep('<i></i>', 300000))");
    rt.run("assert(lur.html.parse('<p>ok</p>'):text('p') == 'ok')")
        .expect("the budget was given back");
}

#[test]
fn a_memory_limit_of_zero_lifts_the_budget_too() {
    assert_runs(0, "lur.html.parse(string.rep('<i></i>', 300000))");
}

/// A page whose open elements are all built again in each paragraph after them.
const REBUILT: &str = "
    local tags = {}
    for i = 1, 2000 do tags[i] = '<b a=' .. i .. '>' end
    local page = '<p>' .. table.concat(tags) .. string.rep('<p>x', 2000)";

#[test]
fn elements_built_again_in_every_paragraph_are_counted_as_they_are_built() {
    // Millions of elements from 25 kB, most of them within one piece of input.
    assert_out_of_memory(
        &runtime(8 * MIB),
        &format!("{REBUILT}\nlur.html.parse(page)"),
    );
}

#[test]
fn writing_out_a_value_that_many_elements_share_is_counted() {
    assert_out_of_memory(
        &runtime(8 * MIB),
        "local value = string.rep('v', 100000)
         local doc = lur.html.parse('<p><b a=' .. value .. '>' .. string.rep('<p>x', 500))
         doc:html()",
    );
}

/// `call` fails on the host budget, which Luau's own cap words differently.
fn assert_refused_by_the_host_budget(call: &str) {
    assert_runs(
        8 * MIB,
        &format!(
            "local ok, err = pcall({call})
             assert(not ok and tostring(err):find('outside the Lua heap'), tostring(err))"
        ),
    );
}

#[test]
fn what_escaping_adds_to_json_is_counted() {
    assert_runs(8 * MIB, "lur.json.encode(string.rep('a', 1200000))");
    assert_refused_by_the_host_budget("lur.json.encode, string.rep('\\1', 1200000)");
}

#[test]
fn what_escaping_adds_to_a_feed_is_counted() {
    let items = "{ { title = 't', link = 'l', summary = string.rep('\"', 1100000) } }";
    assert_refused_by_the_host_budget(&format!(
        "lur.feed.rss, {{ title = 't', link = 'l' }}, {items}"
    ));
}

#[test]
fn the_text_of_a_feeds_meta_is_counted() {
    assert_refused_by_the_host_budget(
        "lur.feed.json, { title = 't', description = string.rep('\"', 2200000) }, {}",
    );
}

#[test]
fn a_feeds_meta_is_counted_field_by_field() {
    // Refused part way through, before the later fields are read.
    assert_runs(
        8 * MIB,
        "local reads, big = 0, string.rep('x', 1048576)
         local meta = setmetatable({}, { __index = function() reads += 1 return big end })
         local ok, err = pcall(lur.feed.json, meta, {})
         assert(not ok and tostring(err):find('outside the Lua heap'), tostring(err))
         assert(reads < 5, reads)",
    );
}

/// Tasks that all fail, each with the message `message`, counting in `ran`.
fn failing_tasks(count: usize, message: &str) -> String {
    format!(
        "local ran, tasks = 0, {{}}
         for i = 1, {count} do tasks[i] = function() ran += 1 error({message}, 0) end end"
    )
}

#[test]
fn the_error_messages_any_and_settled_hold_are_counted() {
    // One string to Luau, and a copy for every task outside it.
    let tasks = failing_tasks(100, "s");
    for name in ["any", "settled"] {
        assert_runs(
            8 * MIB,
            &format!(
                "local s = string.rep('x', 1048576)
                 {tasks}
                 local ok, err = pcall(lur.async.{name}, tasks)
                 assert(not ok and tostring(err):find('outside the Lua heap'), tostring(err))
                 assert(ran < 20, ran)"
            ),
        );
    }
}
