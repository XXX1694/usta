use ade_core::timeline::event_label;
use ade_core::{
    Checkpoint, EventId, Moment, RowKind, TimelineItem, ToolStatus, TraceEvent, TraceKind,
    TracePayload,
};
use chrono::{Local, TimeZone as _};
use serde_json::json;

use crate::common::turn::{Turn, by};

#[test]
fn a_row_names_the_subagent_it_belongs_to() {
    let mut turn = Turn::new();
    let ran = turn
        .event(TraceKind::Command, "cargo test")
        .with_payload(TracePayload::Command {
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
    let theirs = by(EventId::new(), ran);
    assert_eq!(label(&theirs).as_deref(), Some("Explore · 2 failed"));
    let silent = turn.read("lib/a.dart").with_parent(EventId::new());
    let label = event_label(RowKind::Read, &silent).signed(silent.subagent());
    assert_eq!(label.note.as_deref(), Some("claude"));
}

#[test]
fn a_refused_edit_never_reads_as_a_done_one() {
    let mut turn = Turn::new();
    let refused = |turn: &mut Turn| {
        turn.event(TraceKind::ToolCall, "Edit calc.py")
            .with_payload(TracePayload::Tool {
                tool: "Edit".to_owned(),
                input: json!({ "file_path": "/work/calc.py" }),
                output: Some("Not allowed".to_owned()),
                status: ToolStatus::Failed,
            })
    };
    let edit = refused(&mut turn);
    turn.push(edit);
    let label = |turn: &Turn| match &turn.timeline.items()[0] {
        TimelineItem::Row(row) => row.label(),
        other => panic!("expected a row, got {other:?}"),
    };
    let alone = label(&turn);
    assert_eq!(alone.text, "Edit");
    assert_eq!(alone.code.as_deref(), Some("calc.py"));
    assert_eq!(alone.note.as_deref(), Some("Not allowed"));

    let read = turn.read("calc.py");
    turn.push(read);
    assert_eq!(label(&turn).text, "Tried to edit 1 file, read 1 file");
}

#[test]
fn a_return_of_the_files_is_a_row_of_its_own() {
    let mut turn = Turn::new();
    let read = turn.read("lib/a.dart");
    turn.push(read);
    let to = Local.with_ymd_and_hms(2026, 12, 25, 14, 41, 0).unwrap();
    let before = Checkpoint {
        id: "6f1d".to_owned(),
        note: String::new(),
        taken_at: to.to_utc(),
        left_out: Vec::new(),
        late: false,
        moment: Moment::Saved,
    };
    let to = to.to_utc();
    let back = turn
        .event(TraceKind::ToolCall, "Return")
        .with_payload(TracePayload::WentBack { to, before })
        .finished();
    turn.push(back);
    let rows: Vec<_> = turn.timeline.items().iter().collect();
    let [TimelineItem::Row(_), TimelineItem::Row(row)] = rows[..] else {
        panic!("expected two rows, got {rows:?}");
    };
    assert_eq!(row.kind(), RowKind::Return);
    assert_eq!(row.label().text, "Went back to 14:41");
}
