use ade_core::{SessionId, Stage, ToolStatus, TraceEvent, TraceKind, TracePayload};
use serde_json::{Value, json};

use super::*;
use crate::detail::{event_detail, has_detail};

fn call(tool: &str, input: Value, output: Option<&str>, status: ToolStatus) -> TraceEvent {
    let session = SessionId::new();
    let event = TraceEvent::new(
        session,
        Stage::Direct,
        "claude",
        TraceKind::ToolCall,
        "Said",
    );
    event.with_payload(TracePayload::Tool {
        tool: tool.to_owned(),
        input,
        output: output.map(str::to_owned),
        status,
    })
}

fn told(event: &TraceEvent, limit: usize) -> Vec<String> {
    let lines = event_detail(event, limit);
    lines.into_iter().map(|line| line.text).collect()
}

#[test]
fn a_call_says_who_called_what_went_in_and_what_came_back() {
    let input = json!({ "labels": ["bug", "ui"], "page": { "size": 5 }, "query": "is:open" });
    let output = r#"[{"number":7,"title":"Splits"}]"#;
    let event = call(
        "github: search_issues",
        input,
        Some(output),
        ToolStatus::Completed,
    );
    assert_eq!(
        told(&event, DETAIL_LINES),
        [
            "github: search_issues · called by the main agent",
            "Input",
            "labels: bug, ui",
            "page:",
            "  size: 5",
            "query: is:open",
            "Answer",
            "1:",
            "  number: 7",
            "  title: Splits",
        ]
    );
}

#[test]
fn a_failed_call_shows_its_error_and_a_subagent_its_name() {
    let failed = call(
        "usta: device_start",
        json!({ "device": "ios:1" }),
        Some("It does not start."),
        ToolStatus::Failed,
    );
    let mut of_a_subagent = failed.with_parent(ade_core::EventId::new());
    of_a_subagent.agent = "Explore".to_owned();
    assert_eq!(
        told(&of_a_subagent, DETAIL_LINES),
        [
            "usta: device_start · called by Explore",
            "Input",
            "device: ios:1",
            "Error",
            "It does not start.",
        ]
    );
}

#[test]
fn a_call_opens_before_it_has_an_answer() {
    let running = call("docs: list", Value::Null, None, ToolStatus::Running);
    assert!(has_detail(&running));
    assert_eq!(told(&running, DETAIL_LINES).len(), 1);
}

#[test]
fn keys_and_passwords_of_a_call_are_not_shown() {
    let key = format!("sk-ant-api03-{}", "aB3dE5fG7h".repeat(4));
    let input = json!({ "note": format!("use {key}"), "auth": { "password": "harbor-7" } });
    let output = format!(r#"{{"api_key":"plain words","said":"{key}"}}"#);
    let event = call("mail: send", input, Some(&output), ToolStatus::Completed);
    let text = told(&event, 200).join("\n");
    for hidden in [key.as_str(), "harbor-7", "plain words"] {
        assert!(!text.contains(hidden), "{hidden}: {text}");
    }
    assert!(
        text.contains("note: use") && text.contains("said:"),
        "{text}"
    );
}

#[test]
fn a_long_call_is_cut_part_by_part_and_whole_when_asked() {
    let long: Vec<String> = (0..60).map(|at| format!("line {at}")).collect();
    let input = json!({ "text": long.join("\n") });
    let event = call(
        "docs: write",
        input,
        Some(&long.join("\n")),
        ToolStatus::Completed,
    );
    let shown = ServerCall::of(&event).unwrap();
    assert!(is_cut(&shown));
    let short = told(&event, DETAIL_LINES);
    assert_eq!(short.len(), 3 + 2 * DETAIL_LINES);
    assert!(short.contains(&"Answer".to_owned()));
    let whole = told(&event, 2_000);
    assert_eq!(whole.len(), 3 + 61 + 60);
    let brief = call("docs: read", json!({}), Some("ok"), ToolStatus::Completed);
    assert!(!is_cut(&ServerCall::of(&brief).unwrap()));
}

#[test]
fn a_value_whose_neighbour_names_a_secret_is_not_shown() {
    let calls = [
        json!({ "name": "DB_PASSWORD", "value": "harbor-7" }),
        json!({ "element": "Password field", "text": "harbor-7" }),
        json!({ "fields": [{ "Label": "Код доступа к сайту", "values": ["harbor-7"] }] }),
        json!({ "target": "e4 userPassword", "Text": "harbor-7\nmore" }),
        json!({ "type": "password", "value": "harbor-7" }),
        json!({ "variables": { "one": { "key": "STRIPE_SECRET", "value": { "is": "harbor-7" } } } }),
    ];
    for input in calls {
        let event = call("web: type", input.clone(), None, ToolStatus::Running);
        let text = told(&event, 200).join("\n");
        assert!(!text.contains("harbor-7"), "{input}: {text}");
        let answer = input.to_string();
        let event = call("web: type", json!({}), Some(&answer), ToolStatus::Completed);
        let text = told(&event, 200).join("\n");
        assert!(!text.contains("harbor-7"), "{input}: {text}");
    }
}

#[test]
fn a_value_whose_neighbour_names_something_else_is_shown() {
    let input = json!({ "element": "Search box", "text": "harbor", "name": "PORT", "value": 7 });
    let event = call("web: type", input, None, ToolStatus::Running);
    let text = told(&event, 200).join("\n");
    assert!(
        text.contains("text: harbor") && text.contains("value: 7"),
        "{text}"
    );
}
