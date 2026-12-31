use ade_core::{
    CallState, PermissionDecision, ServerCall, TimelineItem, ToolStatus, TraceEvent, TraceKind,
    TracePayload,
};
use serde_json::{Value, json};

use crate::common::turn::{Turn, by};

fn call(turn: &mut Turn, tool: &str, input: Value, status: ToolStatus) -> TraceEvent {
    let event = turn.event(TraceKind::ToolCall, tool);
    let mut event = event.with_payload(TracePayload::Tool {
        tool: tool.to_owned(),
        input,
        output: None,
        status,
    });
    if status == ToolStatus::Running {
        event.finished_at = None;
    }
    event
}

fn asks(turn: &mut Turn, tool: &str, detail: &str) -> TraceEvent {
    let event = turn.event(TraceKind::Permission, "Asks");
    event.with_payload(TracePayload::Permission {
        request_id: "p1".to_owned(),
        tool: tool.to_owned(),
        detail: detail.to_owned(),
        asked: None,
        decision: None,
        settled: None,
    })
}

fn state(turn: &Turn, event: &TraceEvent) -> CallState {
    let waits = turn.timeline.waits_for_you(event);
    ServerCall::of(event).unwrap().state(waits)
}

#[test]
fn only_a_tool_of_a_server_is_its_call() {
    let mut turn = Turn::new();
    let mut named = |tool: &str| {
        let event = call(&mut turn, tool, json!({}), ToolStatus::Completed);
        ServerCall::of(&event).map(|call| (call.name(), call.is_ours()))
    };
    let own = Some(("usta: device_tap".to_owned(), true));
    let foreign = Some(("github: search_issues".to_owned(), false));
    assert_eq!(named("usta: device_tap"), own);
    assert_eq!(named("github: search_issues"), foreign);
    assert_eq!(named("Read"), None);
    assert_eq!(named("gemini: Delete notes.md"), None, "a title is no tool");
}

#[test]
fn a_call_waits_only_while_its_own_question_is_open() {
    let mut turn = Turn::new();
    let input = |text: &str| json!({ "body": text, "number": 7 });
    let first = call(
        &mut turn,
        "github: add_comment",
        input("one"),
        ToolStatus::Running,
    );
    let other = call(
        &mut turn,
        "github: add_comment",
        input("two"),
        ToolStatus::Running,
    );
    turn.push(first.clone());
    turn.push(other.clone());
    assert_eq!(state(&turn, &first), CallState::Running);

    let card = asks(&mut turn, "GitHub: add comment", &input("one").to_string());
    turn.push(card.clone());
    assert_eq!(state(&turn, &first), CallState::Waits);
    assert_eq!(state(&turn, &other), CallState::Running);

    let mut answered = card;
    if let TracePayload::Permission { decision, .. } = &mut answered.payload {
        *decision = Some(PermissionDecision::AllowOnce);
    }
    turn.push(answered);
    assert_eq!(state(&turn, &first), CallState::Running);
}

#[test]
fn the_question_of_a_subagent_holds_its_own_call() {
    let mut turn = Turn::new();
    let launch = turn.launch("Look", ToolStatus::Running, None);
    let agent = launch.id;
    turn.push(launch);
    let input = json!({ "path": "src/a.rs" });
    let inner = by(
        agent,
        call(&mut turn, "disk: read", input.clone(), ToolStatus::Running),
    );
    let outer = call(&mut turn, "disk: read", input, ToolStatus::Running);
    turn.push(inner.clone());
    turn.push(outer.clone());
    let card = by(agent, asks(&mut turn, "Disk: read", "src/a.rs"));
    turn.push(card);
    assert_eq!(state(&turn, &inner), CallState::Waits);
    assert_eq!(state(&turn, &outer), CallState::Running);
}

#[test]
fn a_folded_step_counts_the_errors_of_servers() {
    let mut turn = Turn::new();
    for (tool, status) in [
        ("github: search_issues", ToolStatus::Completed),
        ("github: close_issue", ToolStatus::Failed),
        ("github: close_issue", ToolStatus::Failed),
    ] {
        let event = call(&mut turn, tool, json!({}), status);
        turn.push(event);
    }
    let label = |turn: &Turn| match &turn.timeline.items()[0] {
        TimelineItem::Row(row) => row.label().text,
        other => panic!("expected a row, got {other:?}"),
    };
    assert_eq!(label(&turn), "Used GitHub 3 times, 2 MCP errors");
    let read = turn.read("a.rs");
    turn.push(read);
    assert_eq!(
        label(&turn),
        "Read 1 file, used GitHub, 2 MCP errors",
        "mixed work says it too"
    );
}
