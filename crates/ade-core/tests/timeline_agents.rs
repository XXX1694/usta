#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use ade_core::timeline::event_label;
use ade_core::{
    EventId, RowKind, SessionId, Stage, Timeline, TimelineChange, TimelineItem, ToolStatus,
    TraceEvent, TraceKind, TracePayload,
};
use serde_json::json;

fn event(session: SessionId, kind: TraceKind, summary: &str) -> TraceEvent {
    TraceEvent::new(session, Stage::Direct, "claude", kind, summary).finished()
}

fn read(session: SessionId, target: &str) -> TraceEvent {
    event(session, TraceKind::ToolCall, "Read").with_payload(TracePayload::Tool {
        tool: "Read".to_owned(),
        input: json!({ "file_path": target }),
        output: Some("…".to_owned()),
        status: ToolStatus::Completed,
    })
}

fn row(item: &TimelineItem) -> &ade_core::ToolRow {
    match item {
        TimelineItem::Row(row) => row,
        other => panic!("expected a tool row, got {other:?}"),
    }
}

fn push(timeline: &mut Timeline, event: TraceEvent) -> Option<TimelineChange> {
    timeline.apply(Arc::new(event))
}

#[test]
fn rows_of_different_agents_do_not_mix() {
    let session = SessionId::new();
    let (first, second) = (EventId::new(), EventId::new());
    let by = |agent: EventId, event: TraceEvent| {
        let mut event = event.with_parent(agent);
        event.agent = "general-purpose".to_owned();
        event
    };
    let mut timeline = Timeline::default();
    push(&mut timeline, read(session, "lib/a.dart"));
    push(&mut timeline, by(first, read(session, "lib/b.dart")));
    push(&mut timeline, by(second, read(session, "lib/c.dart")));
    assert_eq!(
        push(&mut timeline, by(first, read(session, "lib/d.dart"))),
        Some(TimelineChange::Changed { at: 1 })
    );
    assert_eq!(
        push(&mut timeline, read(session, "lib/e.dart")),
        Some(TimelineChange::Changed { at: 0 })
    );
    let rows: Vec<(usize, Option<&str>)> = timeline
        .items()
        .iter()
        .map(|item| (row(item).events().len(), row(item).subagent()))
        .collect();
    assert_eq!(
        rows,
        [
            (2, None),
            (2, Some("general-purpose")),
            (1, Some("general-purpose")),
        ]
    );

    push(
        &mut timeline,
        event(session, TraceKind::Message, "Both are on it."),
    );
    assert_eq!(
        push(&mut timeline, by(second, read(session, "lib/f.dart"))),
        Some(TimelineChange::Added { at: 4 })
    );
}

#[test]
fn a_row_names_the_subagent_it_belongs_to() {
    let session = SessionId::new();
    let ran =
        event(session, TraceKind::Command, "cargo test").with_payload(TracePayload::Command {
            command: "cargo test".to_owned(),
            exit_code: Some(1),
            output: "2 failed".to_owned(),
        });
    let label = |event: &TraceEvent| {
        event_label(RowKind::Command, event)
            .signed(event.subagent())
            .note
    };
    assert_eq!(label(&ran).as_deref(), Some("2 failed"));
    let mut theirs = ran.with_parent(EventId::new());
    theirs.agent = "Explore".to_owned();
    assert_eq!(label(&theirs).as_deref(), Some("Explore · 2 failed"));
    let silent = read(session, "lib/a.dart").with_parent(EventId::new());
    let label = event_label(RowKind::Read, &silent).signed(silent.subagent());
    assert_eq!(label.note.as_deref(), Some("claude"));
}
