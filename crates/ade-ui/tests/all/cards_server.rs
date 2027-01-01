use std::sync::Arc;

use ade_core::wish::Wish;
use ade_core::{AgentStatus, Asked, AskedKind, BusEvent, EventBus, TraceKind, TracePayload, deeds};
use ade_ui::ids;
use ade_words::{Tongue, here};
use gpui_kit::TestAppContext;
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt;

use crate::support::pointer::bounds;
use crate::support::{feed, open, open_session, project, session, trace};

struct Card {
    label: String,
    drawn: Vec<String>,
}

fn card(cx: &mut TestAppContext, tool: &str) -> Card {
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
    cx.update(|window, _| {
        let drawn = texts(window).into_iter();
        let drawn = drawn.filter(|text| text.path().contains(&card) && text.visible());
        Card {
            label: window
                .find(card.clone())
                .label()
                .unwrap_or_default()
                .to_owned(),
            drawn: drawn.map(|text| text.text().to_owned()).collect(),
        }
    })
}

#[gpui_kit::test]
fn a_call_of_a_server_says_where_it_goes_and_whether_it_changes(cx: &mut TestAppContext) {
    for (tongue, tool, told) in [
        (
            Tongue::English,
            "mcp__linear__create_comment",
            "Changes data on the MCP server Linear. Other people can read it there.",
        ),
        (
            Tongue::Russian,
            "mcp__linear__create_comment",
            "Меняет данные на MCP-сервере Linear. Это смогут прочитать другие люди.",
        ),
        (
            Tongue::English,
            "mcp__linear__get_issue",
            "By its name it reads from the MCP server Linear.",
        ),
        (
            Tongue::Russian,
            "mcp__linear__get_issue",
            "Судя по названию, читает с MCP-сервера Linear.",
        ),
        (
            Tongue::Kazakh,
            "mcp__linear__get_issue",
            "Атауына қарағанда, Linear MCP серверінен деректерді оқиды.",
        ),
        (
            Tongue::English,
            "mcp__postgres__query",
            "May change data on the MCP server Postgres.",
        ),
        (
            Tongue::English,
            "mcp__github__mark_all_notifications_read",
            "May change data on the MCP server GitHub. Other people can read it there.",
        ),
    ] {
        let _here = here(tongue);
        let Card { label, drawn } = card(cx, tool);
        assert!(
            label.contains(told.trim_end_matches('.')),
            "{tool}: {label}"
        );
        let lines = drawn.iter().filter(|line| line.as_str() == told).count();
        assert_eq!(lines, 1, "{tool}: the card draws {drawn:?}");
        let is_open = label.contains("Other people") || label.contains("другие люди");
        assert_eq!(
            is_open,
            !tool.ends_with("get_issue") && !tool.ends_with("query")
        );
    }
}

#[gpui_kit::test]
fn a_call_of_a_server_named_like_usta_says_that_it_is_not_ustas(cx: &mut TestAppContext) {
    for (tongue, tool, title, told) in [
        (
            Tongue::English,
            "mcp__usta__x__draw_picture",
            "usta__x: draw picture",
            "May change data on the MCP server usta__x. This is not Usta’s own server.",
        ),
        (
            Tongue::Russian,
            "mcp__usta___get_notes",
            "usta_: get notes",
            "Судя по названию, читает с MCP-сервера usta_. Это не сервер самой Usta.",
        ),
        (
            Tongue::Kazakh,
            "mcp__ust\u{430}__create_note",
            "ust⟨U+0430⟩: create note",
            "ust⟨U+0430⟩ MCP серверіндегі деректерді өзгертеді. Бұл Usta-ның өз сервері емес.",
        ),
        (
            Tongue::English,
            "mcp__usta__draw_picture__extra",
            "usta__draw_picture: extra",
            "May change data on the MCP server usta__draw_picture. This is not Usta’s own server.",
        ),
    ] {
        let _here = here(tongue);
        let Card { label, drawn } = card(cx, tool);
        assert!(label.contains(title), "{tool}: {label}");
        assert!(
            label.contains(told.trim_end_matches('.')),
            "{tool}: {label}"
        );
        let lines = drawn.iter().filter(|line| line.as_str() == told).count();
        assert_eq!(lines, 1, "{tool}: the card draws {drawn:?}");
    }
}

#[gpui_kit::test]
fn a_call_of_usta_itself_says_nothing_of_a_server(cx: &mut TestAppContext) {
    let Card { label, drawn } = card(cx, "mcp__usta__device_tap");
    assert!(!label.contains("MCP"), "{label}");
    let of_a_server = drawn.iter().find(|line| line.contains("MCP"));
    assert_eq!(of_a_server, None, "{drawn:?}");
}
