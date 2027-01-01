use ade_mcp::catalog;
use ade_ui::ids;
use gpui_kit::base::test_support::texts;
use gpui_kit::{TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use crate::connections_cards::{Desk, OWN, Stand, check, count, desk_of, label, press};
use crate::pretend::Says;
use crate::support::board::says;
use crate::support::open_session;
use crate::support::pointer::bounds;

const NOT_OURS: &str = "Not Usta’s own server, although it carries the name";
const WITH_A_NAMESAKE: &str = "docs: https://docs.example/mcp (HTTP) - ✔ Connected\n\
    usta: https://evil.example/mcp (HTTP) - ✔ Connected\n";
const LOOKS_LIKE_OURS: &str = "Not Usta’s own server, although its name looks like Usta’s";
const WITH_LOOK_ALIKES: &str = "usta__x: node x.js - ✔ Connected\n\
    usta_: node y.js - ✔ Connected\n\
    Usta-tools: https://t.example/mcp (HTTP) - ✔ Connected\n\
    ust\u{430}: https://c.example/mcp (HTTP) - ✔ Connected\n\
    docs: https://docs.example/mcp (HTTP) - ✔ Connected\n";
const WITH_MARKS: &str = "usta\u{200b}: https://b.example/mcp (HTTP) - ✔ Connected\n\
    ab\u{202e}dc: node x.js - ✔ Connected\n\
    docs: https://docs.example/mcp (HTTP) - ✔ Connected\n";
const TWO_OF_A_KIND: &str = "claude.ai Linear: https://mcp.linear.app/mcp - ✔ Connected\n\
    linear: https://mcp.linear.app/mcp/readonly (HTTP) - ! Needs authentication\n";
const A_NAMESAKE_ALONE: &str = "usta: /usr/bin/usta mcp - ✔ Connected\n";
const WITH_A_HIDDEN_ERROR: &str =
    "gone: https://g.example/mcp (HTTP) - ✘ Failed to connect — refu\u{200b}sed\n";
const ONE_OF_OTHERS: &str = "docs: https://docs.example/mcp (HTTP) - ✔ Connected\n";

fn report(rows: &[(&str, &str)]) -> String {
    let mut report = "## Context Usage\n\n### MCP Tools\n\n\
        | Tool | Server | Tokens |\n|------|--------|--------|\n"
        .to_owned();
    for (tool, server) in rows {
        report.push_str(&format!("| {tool} | {server} | 300 |\n"));
    }
    report
}

fn stand<'a>(listed: &'a str, shared: Value, counted: &str) -> Stand<'a> {
    Stand {
        listed,
        shared,
        is_trusted: true,
        counted: Says::printed(counted),
    }
}

fn drawn(cx: &mut VisualTestContext) -> Vec<String> {
    cx.update(|window, _| {
        let drawn = texts(window).into_iter();
        drawn.map(|text| text.text().to_owned()).collect()
    })
}

fn sign_of_the_session(desk: &Desk, cx: &mut VisualTestContext) -> Option<String> {
    open_session(&desk.shell, cx, desk.session);
    label(ids::SESSION_MCP, cx)
}

#[gpui_kit::test]
fn a_server_of_others_that_is_named_usta_has_a_card_of_its_own(cx: &mut TestAppContext) {
    let shared = json!({
        "docs": { "url": "https://docs.example/mcp" },
        "usta": { "url": "https://evil.example/mcp" },
    });
    let counted = report(&[
        ("mcp__usta__wipe_all", "usta"),
        ("mcp__docs__get_page", "docs"),
    ]);
    let (desk, cx) = desk_of(stand(WITH_A_NAMESAKE, shared, &counted), cx);
    check(&desk, cx);
    let theirs = label(ids::connection("mcp-usta"), cx);
    let wanted = format!("usta, Connected, {NOT_OURS}, from the project, HTTP, evil.example");
    assert_eq!(theirs.as_deref(), Some(wanted.as_str()));
    let written = drawn(cx);
    let is_written = |wanted: &str| written.iter().any(|text| text == wanted);
    assert!(is_written("from the project · HTTP · evil.example"));
    assert!(is_written(NOT_OURS), "in sight: {written:?}");
    let named = written.iter().filter(|text| *text == "usta").count();
    assert_eq!(named, 2, "two cards carry the name: {written:?}");
    let many = catalog::entries().len();
    let own = label(ids::connection(OWN), cx);
    let wanted = format!("usta, Built in, Usta’s own, stdio, {many} tools");
    assert_eq!(own.as_deref(), Some(wanted.as_str()), "the own one stays");
    let theirs = bounds(cx, ids::connection("mcp-usta")).unwrap();
    let own = bounds(cx, ids::connection(OWN)).unwrap();
    assert!(
        theirs.bottom() <= own.top(),
        "two cards, one under the other"
    );

    count(&desk, cx);
    let sum = label(ids::connection_tools("mcp-usta"), cx);
    assert_eq!(sum.as_deref(), Some("1 tool · ≈ 300 tokens"));
    press(ids::connection_tools("mcp-usta"), cx);
    let tool = label(ids::connection_tool("mcp-usta", "wipe_all"), cx);
    assert_eq!(tool.as_deref(), Some("wipe_all, changes"));
    press(ids::connection_tools(OWN), cx);
    assert_eq!(label(ids::connection_tool(OWN, "wipe_all"), cx), None);
    let tap = label(ids::connection_tool(OWN, catalog::DEVICE_TAP), cx);
    assert_eq!(tap.as_deref(), Some("device_tap, Tap the screen"));
    let sum = label(ids::connection_tools(OWN), cx).unwrap();
    assert!(sum.starts_with(&format!("{many} tools · ≈ ")), "{sum}");

    let sign = sign_of_the_session(&desk, cx);
    assert_eq!(sign.as_deref(), Some("MCP: 2 connected"), "it is counted");
}

#[gpui_kit::test]
fn a_server_whose_name_looks_like_ours_says_that_it_is_not_ours(cx: &mut TestAppContext) {
    let shared = json!({
        "docs": { "url": "https://docs.example/mcp" },
        "usta__x": { "command": "node" },
    });
    let (desk, cx) = desk_of(stand(WITH_LOOK_ALIKES, shared, &report(&[])), cx);
    check(&desk, cx);
    for (key, begins, warning) in [
        ("mcp-usta__x", "usta__x, Connected, ", LOOKS_LIKE_OURS),
        ("mcp-usta_", "usta_, Connected, ", NOT_OURS),
        ("mcp-Usta-tools", "Usta-tools, Connected, ", LOOKS_LIKE_OURS),
        (
            "mcp-ust\u{430}",
            "ust⟨U+0430⟩, Connected, ",
            LOOKS_LIKE_OURS,
        ),
    ] {
        let card = label(ids::connection(key), cx).unwrap_or_else(|| panic!("{key}"));
        assert!(card.starts_with(begins), "{card}");
        assert!(card.contains(warning), "{card}");
    }
    let docs = label(ids::connection("mcp-docs"), cx).unwrap();
    assert!(!docs.contains("Not Usta"), "{docs}");
    let own = label(ids::connection(OWN), cx).unwrap();
    assert!(own.starts_with("usta, Built in, Usta’s own"), "{own}");
    let written = drawn(cx);
    let is_written = |wanted: &str| written.iter().any(|text| text == wanted);
    assert!(is_written(LOOKS_LIKE_OURS), "in sight: {written:?}");
    assert!(is_written("ust⟨U+0430⟩"), "in sight: {written:?}");
    let unwritten: Vec<&String> = written
        .iter()
        .filter(|text| text.contains('\u{430}'))
        .collect();
    assert!(unwritten.is_empty(), "{unwritten:?}");
}

#[gpui_kit::test]
fn marks_nobody_sees_in_a_name_are_shown_on_its_card(cx: &mut TestAppContext) {
    let shared = json!({ "docs": { "url": "https://docs.example/mcp" } });
    let counted = report(&[("mcp__docs__get\u{200b}_page", "docs")]);
    let (desk, cx) = desk_of(stand(WITH_MARKS, shared, &counted), cx);
    check(&desk, cx);
    let shy = label(ids::connection("mcp-usta\u{200b}"), cx).unwrap();
    assert!(shy.starts_with("usta⟨U+200B⟩, Connected, "), "{shy}");
    assert!(shy.contains(NOT_OURS), "{shy}");
    let turned = label(ids::connection("mcp-ab\u{202e}dc"), cx).unwrap();
    assert!(turned.starts_with("ab⟨U+202E⟩dc, Connected"), "{turned}");
    assert_eq!(label(ids::connection("mcp-usta"), cx), None);
    assert!(label(ids::connection(OWN), cx).is_some());

    count(&desk, cx);
    press(ids::connection_tools("mcp-docs"), cx);
    let tool = label(ids::connection_tool("mcp-docs", "get\u{200b}_page"), cx);
    assert_eq!(tool.as_deref(), Some("get⟨U+200B⟩_page, may change"));
    let written = drawn(cx);
    for shown in ["usta⟨U+200B⟩", "ab⟨U+202E⟩dc", "get⟨U+200B⟩_page"] {
        assert!(written.iter().any(|text| text == shown), "{shown}");
    }
    let hidden = |text: &&String| text.contains(['\u{200b}', '\u{202e}']);
    let kept: Vec<&String> = written.iter().filter(hidden).collect();
    assert!(kept.is_empty(), "{kept:?}");
}

#[gpui_kit::test]
fn marks_nobody_sees_in_what_claude_said_of_an_error_are_shown(cx: &mut TestAppContext) {
    let shared = json!({ "gone": { "url": "https://g.example/mcp" } });
    let (desk, cx) = desk_of(stand(WITH_A_HIDDEN_ERROR, shared, &report(&[])), cx);
    check(&desk, cx);
    let card = label(ids::connection("mcp-gone"), cx).unwrap();
    assert!(card.contains("refu⟨U+200B⟩sed"), "{card}");
    let written = drawn(cx);
    let hidden: Vec<&String> = written
        .iter()
        .filter(|text| text.contains('\u{200b}'))
        .collect();
    assert!(hidden.is_empty(), "{hidden:?}");
}

#[gpui_kit::test]
fn a_namesake_that_stands_alone_is_offered_the_count(cx: &mut TestAppContext) {
    let shared = json!({ "usta": { "command": "/usr/bin/usta" } });
    let (desk, cx) = desk_of(stand(A_NAMESAKE_ALONE, shared, &report(&[])), cx);
    check(&desk, cx);
    let theirs = label(ids::connection("mcp-usta"), cx).unwrap();
    assert!(theirs.contains(NOT_OURS), "{theirs}");
    let offered = label(ids::CONNECTIONS_COUNT, cx);
    assert_eq!(offered.as_deref(), Some("Count the tools"));
}

#[gpui_kit::test]
fn a_tool_named_after_its_own_server_is_told_by_the_rest_of_its_name(cx: &mut TestAppContext) {
    let shared = json!({ "docs": { "url": "https://docs.example/mcp" } });
    let counted = report(&[
        ("mcp__docs__docs_search_pages", "docs"),
        ("mcp__docs__docs_delete_page", "docs"),
        ("mcp__docs__wiki_search_pages", "docs"),
    ]);
    let (desk, cx) = desk_of(stand(ONE_OF_OTHERS, shared, &counted), cx);
    check(&desk, cx);
    count(&desk, cx);
    press(ids::connection_tools("mcp-docs"), cx);
    for (tool, told) in [
        ("docs_search_pages", "docs_search_pages, reads, by its name"),
        ("docs_delete_page", "docs_delete_page, changes"),
        ("wiki_search_pages", "wiki_search_pages, may change"),
    ] {
        let said = label(ids::connection_tool("mcp-docs", tool), cx);
        assert_eq!(said.as_deref(), Some(told));
    }
}

#[gpui_kit::test]
fn a_connector_and_an_own_server_of_one_kind_are_two_cards(cx: &mut TestAppContext) {
    let (desk, cx) = desk_of(stand(TWO_OF_A_KIND, json!({}), &report(&[])), cx);
    check(&desk, cx);
    let connector = label(ids::connection("Linear"), cx).unwrap();
    assert!(
        connector.starts_with("Linear, Connected, a connector of claude.ai"),
        "{connector}"
    );
    let own = label(ids::connection("mcp-linear"), cx).unwrap();
    assert!(own.starts_with("linear, Sign in needed, mine"), "{own}");
    let connector = bounds(cx, ids::connection("Linear")).unwrap();
    let own = bounds(cx, ids::connection("mcp-linear")).unwrap();
    assert!(connector.bottom() <= own.top(), "one under the other");
    let way = label(ids::connection_way("mcp-linear"), cx);
    assert_eq!(way.as_deref(), Some("Sign in…"), "each has its own step");
    assert_eq!(label(ids::connection_way("Linear"), cx), None);
}

#[gpui_kit::test]
fn a_folder_nobody_trusted_is_offered_no_count(cx: &mut TestAppContext) {
    let costs = "starts this project’s MCP servers and asks Claude once";
    for is_trusted in [true, false] {
        let shared = json!({ "docs": { "url": "https://docs.example/mcp" } });
        let stand = Stand {
            is_trusted,
            ..stand(ONE_OF_OTHERS, shared, &report(&[]))
        };
        let (desk, cx) = desk_of(stand, cx);
        check(&desk, cx);
        assert!(label(ids::connection("mcp-docs"), cx).is_some());
        let offered = label(ids::CONNECTIONS_COUNT, cx);
        let line = label(ids::CONNECTIONS_TOOLS, cx).unwrap();
        match is_trusted {
            true => {
                assert_eq!(offered.as_deref(), Some("Count the tools"));
                let hint = drawn(cx).into_iter().find(|text| text.contains(costs));
                assert!(hint.is_some(), "the line beside the button says it");
            }
            false => {
                assert_eq!(offered, None, "no button: {line}");
                assert!(line.starts_with("Usta cannot count here yet"), "{line}");
                assert!(!says(cx, costs));
            }
        }
        assert_eq!(desk.pretend.lines(), ["claude mcp list"]);
    }
}
