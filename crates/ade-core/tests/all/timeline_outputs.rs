use std::sync::Arc;

use ade_core::{SessionId, Stage, Timeline, TraceEvent, TraceKind, TracePayload};

fn event(session: SessionId, kind: TraceKind, summary: &str) -> TraceEvent {
    TraceEvent::new(session, Stage::Implementer, "claude", kind, summary).finished()
}

fn edit(session: SessionId, path: &str) -> TraceEvent {
    event(session, TraceKind::FileEdit, path).with_payload(TracePayload::FileEdit {
        path: path.to_owned(),
        added: 1,
        removed: 0,
        diff: format!("@@ {path} @@"),
    })
}

fn device(session: SessionId, action: &str) -> TraceEvent {
    event(session, TraceKind::DeviceAction, action).with_payload(TracePayload::Device {
        platform: "ios".to_owned(),
        action: action.to_owned(),
        detail: String::new(),
        capture: None,
    })
}

#[test]
fn the_outputs_revision_moves_only_when_edits_or_device_steps_change() {
    let session = SessionId::new();
    let mut timeline = Timeline::default();
    assert_eq!(timeline.outputs_revision(), 0);

    timeline.apply(Arc::new(event(session, TraceKind::Prompt, "Add a picker")));
    timeline.apply(Arc::new(event(session, TraceKind::Message, "On it.")));
    assert_eq!(timeline.outputs_revision(), 0);

    let first = edit(session, "lib/picker.dart");
    timeline.apply(Arc::new(first.clone()));
    let after_edit = timeline.outputs_revision();
    assert!(after_edit > 0);

    timeline.apply(Arc::new(event(session, TraceKind::Message, "Half way.")));
    assert_eq!(timeline.outputs_revision(), after_edit);

    timeline.apply(Arc::new(first));
    let after_update = timeline.outputs_revision();
    assert!(after_update > after_edit);

    timeline.apply(Arc::new(device(session, "tap")));
    assert!(timeline.outputs_revision() > after_update);
    assert_eq!(timeline.file_changes().len(), 1);
}

#[test]
fn trimming_counts_what_it_dropped_and_refreshes_the_outputs() {
    let session = SessionId::new();
    let mut timeline = Timeline::default();
    timeline.apply(Arc::new(edit(session, "lib/old.dart")));
    for index in 0..9 {
        let text = format!("Note {index}");
        timeline.apply(Arc::new(event(session, TraceKind::Message, &text)));
    }
    let before = timeline.outputs_revision();
    assert_eq!(timeline.trimmed(), 0);

    assert!(timeline.keep_last(4));
    assert_eq!(timeline.len(), 4);
    assert_eq!(timeline.trimmed(), 6);
    assert!(timeline.outputs_revision() > before);
    let files = timeline.file_changes();
    assert_eq!(files.len(), 1, "what was changed is not forgotten");
    assert_eq!(files[0].path, "lib/old.dart");

    assert!(!timeline.keep_last(4));
    assert_eq!(timeline.trimmed(), 6);

    assert!(timeline.keep_last(1));
    assert_eq!(timeline.trimmed(), 9);
}
