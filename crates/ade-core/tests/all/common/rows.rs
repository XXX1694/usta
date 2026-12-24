use std::sync::Arc;

use ade_core::{
    SessionId, Stage, Timeline, TimelineChange, TimelineItem, ToolStatus, TraceEvent, TraceKind,
    TracePayload,
};
use serde_json::json;

pub fn event(session: SessionId, kind: TraceKind, summary: &str) -> TraceEvent {
    TraceEvent::new(session, Stage::Implementer, "claude", kind, summary).finished()
}

pub fn tool(session: SessionId, tool: &str, target: &str) -> TraceEvent {
    event(session, TraceKind::ToolCall, tool).with_payload(TracePayload::Tool {
        tool: tool.to_owned(),
        input: json!({ "file_path": target }),
        output: Some("…".to_owned()),
        status: ToolStatus::Completed,
    })
}

pub fn edit(session: SessionId, path: &str, added: u32, removed: u32) -> TraceEvent {
    event(session, TraceKind::FileEdit, path).with_payload(TracePayload::FileEdit {
        path: path.to_owned(),
        added,
        removed,
        diff: format!("@@ {path} @@"),
    })
}

pub fn command(
    session: SessionId,
    command: &str,
    exit_code: Option<i32>,
    output: &str,
) -> TraceEvent {
    let event = TraceEvent::new(
        session,
        Stage::Implementer,
        "claude",
        TraceKind::Command,
        command,
    )
    .with_payload(TracePayload::Command {
        command: command.to_owned(),
        exit_code,
        output: output.to_owned(),
    });
    if exit_code.is_some() {
        event.finished()
    } else {
        event
    }
}

pub fn row(item: &TimelineItem) -> &ade_core::ToolRow {
    match item {
        TimelineItem::Row(row) => row,
        other => panic!("expected a tool row, got {other:?}"),
    }
}

pub fn push(timeline: &mut Timeline, event: TraceEvent) -> Option<TimelineChange> {
    timeline.apply(Arc::new(event))
}
