use std::sync::Arc;

use ade_core::wish::Wish;
use ade_core::{AgentStatus, Asked, AskedKind, BusEvent, EventBus, TraceKind, TracePayload, deeds};
use ade_ui::ids;
use ade_words::{Tongue, here};
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt;

use crate::support::pointer::bounds;
use crate::support::{feed, open, open_session, project, session, trace};

fn card(cx: &mut TestAppContext, tool: &str) -> String {
    let (shell, cx) = open(cx, Some(EventBus::new(64)));
    let harbor = project("harbor_app");
    let waiting = session(&harbor, "Receipts", AgentStatus::NeedsYou);
    let input = "{ \"id\": \"HAR-214\" }";
    let mut asked = Asked::new(AskedKind::Input, input).wishing(Wish::of_request(tool, ""));
    asked.always = vec![tool.to_owned()];
    let request = trace(&waiting, TraceKind::Permission, tool);
    let request = request.with_payload(TracePayload::Permission {
        request_id: "permission-1".to_owned(),
        tool: deeds::label(tool),
        detail: "HAR-214".to_owned(),
        asked: Some(asked),
        decision: None,
        settled: None,
    });
    let id = request.id;
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(waiting.clone())),
        BusEvent::Trace(Arc::new(request)),
    ];
    feed(&shell, cx, events);
    open_session(&shell, cx, waiting.id);
    for answer in ["allow", "deny", "always"] {
        let button = ids::permission_action(id, answer);
        assert!(bounds(cx, button).is_some(), "{tool}: {answer}");
    }
    let card = ids::permission_card(id);
    cx.update(|window, _| window.find(card).label().unwrap_or_default().to_owned())
}

#[gpui_kit::test]
fn a_call_of_a_server_says_where_it_goes_and_whether_it_changes(cx: &mut TestAppContext) {
    for (tongue, tool, told) in [
        (
            Tongue::English,
            "mcp__linear__create_comment",
            "Linear: create comment. Changes data on the MCP server Linear. Other people can read it there",
        ),
        (
            Tongue::Russian,
            "mcp__linear__create_comment",
            "Меняет данные на MCP-сервере Linear. Это смогут прочитать другие люди",
        ),
        (
            Tongue::English,
            "mcp__linear__get_issue",
            "Linear: get issue. Only reads from the MCP server Linear",
        ),
        (
            Tongue::English,
            "mcp__postgres__query",
            "May change data on the MCP server Postgres",
        ),
    ] {
        let _here = here(tongue);
        let label = card(cx, tool);
        assert!(label.contains(told), "{tool}: {label}");
        let is_open = label.contains("Other people") || label.contains("другие люди");
        assert_eq!(is_open, tool.ends_with("create_comment"), "{label}");
    }
}

#[gpui_kit::test]
fn a_call_of_usta_itself_says_nothing_of_a_server(cx: &mut TestAppContext) {
    let label = card(cx, "mcp__usta__device_tap");
    assert!(!label.contains("MCP"), "{label}");
}
