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

#[test]
fn the_feed_holds_every_call_by_time_and_sums_what_was_chosen() {
    let mut turn = Turn::new();
    let agent = {
        let launch = turn.launch("Look", ToolStatus::Completed, Some("Seen."));
        let agent = launch.id;
        turn.push(launch);
        agent
    };
    let begun = chrono::DateTime::from_timestamp(1_790_000_000, 0).unwrap();
    let timed = |turn: &mut Turn, tool: &str, status, second: i64, lasted: i64| {
        let began = begun + chrono::TimeDelta::seconds(second);
        let ended = began + chrono::TimeDelta::milliseconds(lasted);
        let is_over = status != ToolStatus::Running;
        call(turn, tool, json!({}), status).with_timestamps(began, is_over.then_some(ended))
    };
    let late = timed(
        &mut turn,
        "github: close_issue",
        ToolStatus::Failed,
        40,
        300,
    );
    let first = timed(
        &mut turn,
        "github: search_issues",
        ToolStatus::Completed,
        10,
        1_200,
    );
    let own = timed(
        &mut turn,
        "usta: device_tap",
        ToolStatus::Completed,
        20,
        200,
    );
    let inner = by(
        agent,
        timed(&mut turn, "docs: list", ToolStatus::Failed, 30, 500),
    );
    let runs = timed(&mut turn, "docs: get", ToolStatus::Running, 50, 0);
    let read = turn.read("a.rs");
    let wanted = [first.id, own.id, inner.id, late.id, runs.id];
    for event in [late, first, own, inner, runs, read] {
        turn.push(event);
    }
    let feed = ade_core::CallFeed::of(turn.timeline.told_events());
    assert_eq!(feed.len(), 5, "a file that was read is no call");
    assert_eq!(feed.servers(), ["github", "usta", "docs"]);
    let ids = |shown: &ade_core::Shown| shown.calls.iter().map(|it| it.id).collect::<Vec<_>>();
    let all = feed.shown(&ade_core::Chosen::default());
    assert_eq!(ids(&all), wanted, "by the time they began");
    assert_eq!(all.failed, 2);
    assert_eq!(all.lasted.num_milliseconds(), 2_200);

    let of_docs = ade_core::Chosen {
        server: Some("docs".to_owned()),
        only_failed: false,
    };
    assert_eq!(ids(&feed.shown(&of_docs)), [wanted[2], wanted[4]]);
    let failed = ade_core::Chosen {
        server: None,
        only_failed: true,
    };
    let shown = feed.shown(&failed);
    assert_eq!(ids(&shown), [wanted[2], wanted[3]]);
    assert_eq!(shown.lasted.num_milliseconds(), 800);
    let none = ade_core::Chosen {
        server: Some("usta".to_owned()),
        only_failed: true,
    };
    assert!(feed.shown(&none).calls.is_empty());
}
