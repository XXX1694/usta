#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use ade_core::{
    GateStatus, PermissionDecision, QuestionAnswer, RowKind, SessionId, Stage, Timeline,
    TimelineChange, TimelineItem, ToolStatus, TraceEvent, TraceKind, TracePayload,
};
use serde_json::json;

fn event(session: SessionId, kind: TraceKind, summary: &str) -> TraceEvent {
    TraceEvent::new(session, Stage::Implementer, "claude", kind, summary).finished()
}

fn tool(session: SessionId, tool: &str, target: &str) -> TraceEvent {
    event(session, TraceKind::ToolCall, tool).with_payload(TracePayload::Tool {
        tool: tool.to_owned(),
        input: json!({ "file_path": target }),
        output: Some("…".to_owned()),
        status: ToolStatus::Completed,
    })
}

fn edit(session: SessionId, path: &str, added: u32, removed: u32) -> TraceEvent {
    event(session, TraceKind::FileEdit, path).with_payload(TracePayload::FileEdit {
        path: path.to_owned(),
        added,
        removed,
        diff: format!("@@ {path} @@"),
    })
}

fn command(session: SessionId, command: &str, exit_code: Option<i32>, output: &str) -> TraceEvent {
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
fn a_session_reads_as_prompt_text_and_one_line_rows() {
    let session = SessionId::new();
    let mut timeline = Timeline::default();
    let prompt = event(session, TraceKind::Prompt, "Move settings into a modal").with_payload(
        TracePayload::Text {
            text: "Move Settings into a modal.".to_owned(),
        },
    );
    assert_eq!(
        push(&mut timeline, prompt),
        Some(TimelineChange::Added { at: 0 })
    );
    push(
        &mut timeline,
        event(session, TraceKind::Message, "Plan: extract SettingsPage"),
    );
    assert_eq!(
        push(&mut timeline, event(session, TraceKind::Thought, "hmm")),
        None
    );
    assert_eq!(
        push(&mut timeline, event(session, TraceKind::Usage, "tokens")),
        None
    );
    push(
        &mut timeline,
        tool(session, "Read", "src/settings/SettingsPage.tsx"),
    );
    push(
        &mut timeline,
        edit(session, "src/settings/SettingsDialog.tsx", 86, 0),
    );
    push(
        &mut timeline,
        command(
            session,
            "bun test settings",
            Some(1),
            "running 15 tests\n\n14 passed · 1 failed\n",
        ),
    );

    let kinds: Vec<&str> = timeline
        .items()
        .iter()
        .map(|item| match item {
            TimelineItem::Prompt(_) => "prompt",
            TimelineItem::Text(_) => "text",
            TimelineItem::Row(row) => match row.kind() {
                RowKind::Read => "read",
                RowKind::Edit => "edit",
                RowKind::Command => "command",
                _ => "row",
            },
            _ => "other",
        })
        .collect();
    assert_eq!(kinds, ["prompt", "text", "read", "edit", "command"]);

    let read = row(&timeline.items()[2]).label();
    assert_eq!(
        (read.text.as_str(), read.code.as_deref()),
        ("Read", Some("SettingsPage.tsx"))
    );
    let edited = row(&timeline.items()[3]);
    assert_eq!(edited.label().text, "Edited");
    assert_eq!(edited.label().code.as_deref(), Some("SettingsDialog.tsx"));
    assert_eq!(edited.diff_stat(), (86, 0));
    let ran = row(&timeline.items()[4]);
    assert_eq!(ran.label().text, "Ran");
    assert_eq!(ran.label().code.as_deref(), Some("bun test settings"));
    assert_eq!(ran.label().note.as_deref(), Some("14 passed · 1 failed"));
    assert!(ran.failed());
    assert!(timeline.items()[0].is_prompt());
}

#[test]
fn consecutive_similar_actions_merge_into_one_row() {
    let session = SessionId::new();
    let mut timeline = Timeline::default();
    push(
        &mut timeline,
        tool(session, "Read", "lib/auth/auth_bloc.dart"),
    );
    assert_eq!(
        push(
            &mut timeline,
            tool(session, "Read", "lib/auth/auth_state.dart")
        ),
        Some(TimelineChange::Changed { at: 0 })
    );
    push(
        &mut timeline,
        tool(session, "Read", "lib/auth/auth_event.dart"),
    );
    push(
        &mut timeline,
        edit(session, "lib/auth/auth_bloc.dart", 12, 4),
    );
    push(
        &mut timeline,
        edit(session, "lib/auth/auth_event.dart", 7, 0),
    );
    push(
        &mut timeline,
        edit(session, "lib/auth/auth_bloc.dart", 3, 1),
    );
    push(
        &mut timeline,
        tool(session, "Grep", "BiometricUnlockRequested"),
    );
    push(&mut timeline, tool(session, "Glob", "lib/**/*.dart"));
    push(&mut timeline, tool(session, "Read", "pubspec.yaml"));

    assert_eq!(timeline.len(), 4);
    let reads = row(&timeline.items()[0]);
    assert_eq!(reads.label().text, "Read 3 files");
    assert_eq!(reads.events().len(), 3);
    assert!(reads.is_merged());
    let edits = row(&timeline.items()[1]);
    assert_eq!(edits.label().text, "Edited 2 files");
    assert_eq!(edits.diff_stat(), (22, 5));
    assert_eq!(row(&timeline.items()[2]).label().text, "Ran 2 searches");
    assert_eq!(
        row(&timeline.items()[3]).label().code.as_deref(),
        Some("pubspec.yaml")
    );
}

#[test]
fn commands_stay_separate_and_git_gets_its_own_kind() {
    let session = SessionId::new();
    let mut timeline = Timeline::default();
    push(
        &mut timeline,
        command(session, "flutter analyze", Some(0), "No issues found!"),
    );
    push(
        &mut timeline,
        command(session, "flutter test", Some(0), "All tests passed!"),
    );
    push(
        &mut timeline,
        command(session, "git commit -m \"unlock\"", Some(0), ""),
    );
    push(
        &mut timeline,
        event(session, TraceKind::Subagent, "Reviewer started"),
    );
    push(
        &mut timeline,
        event(session, TraceKind::Subagent, "QA started"),
    );

    let kinds: Vec<RowKind> = timeline
        .items()
        .iter()
        .map(|item| row(item).kind())
        .collect();
    assert_eq!(
        kinds,
        [
            RowKind::Command,
            RowKind::Command,
            RowKind::Git,
            RowKind::Subagent,
            RowKind::Subagent
        ]
    );
    assert_eq!(
        row(&timeline.items()[0]).label().note.as_deref(),
        Some("No issues found!")
    );
    assert_eq!(row(&timeline.items()[2]).label().note, None);
    assert_eq!(row(&timeline.items()[3]).label().text, "Reviewer started");
}

#[test]
fn a_running_step_is_updated_in_place_when_it_finishes() {
    let session = SessionId::new();
    let mut timeline = Timeline::default();
    let running = command(session, "npm test -- --run", None, "");
    push(&mut timeline, running.clone());
    assert!(row(&timeline.items()[0]).is_running());
    assert_eq!(row(&timeline.items()[0]).label().text, "Running");

    let done = running
        .with_payload(TracePayload::Command {
            command: "npm test -- --run".to_owned(),
            exit_code: Some(0),
            output: "Tests  38 passed (38)".to_owned(),
        })
        .finished();
    assert_eq!(
        push(&mut timeline, done),
        Some(TimelineChange::Changed { at: 0 })
    );
    let finished = row(&timeline.items()[0]);
    assert!(!finished.is_running());
    assert!(!finished.failed());
    assert_eq!(
        finished.label().note.as_deref(),
        Some("Tests  38 passed (38)")
    );
    assert_eq!(timeline.len(), 1);
}

#[test]
fn cards_wait_for_the_user_until_they_are_answered() {
    let session = SessionId::new();
    let mut timeline = Timeline::default();
    let permission = |decision| TracePayload::Permission {
        request_id: "Bash:npm install".to_owned(),
        tool: "Bash".to_owned(),
        detail: "npm install".to_owned(),
        decision,
    };
    let asked = TraceEvent::new(
        session,
        Stage::Implementer,
        "claude",
        TraceKind::Permission,
        "Bash",
    )
    .with_payload(permission(None));
    push(&mut timeline, asked.clone());
    assert!(matches!(
        timeline.awaiting_user(),
        Some(TimelineItem::Permission(_))
    ));

    push(
        &mut timeline,
        asked
            .with_payload(permission(Some(PermissionDecision::AllowOnce)))
            .finished(),
    );
    assert!(timeline.awaiting_user().is_none());

    let question = |answer| TracePayload::Question {
        request_id: "question:trigger".to_owned(),
        question: "How should it be triggered?".to_owned(),
        options: vec!["Gesture".to_owned(), "Keyboard shortcut".to_owned()],
        answer,
    };
    let posed = TraceEvent::new(
        session,
        Stage::Planner,
        "claude",
        TraceKind::Question,
        "trigger",
    )
    .with_payload(question(None));
    push(&mut timeline, posed.clone());
    assert!(matches!(
        timeline.awaiting_user(),
        Some(TimelineItem::Question(_))
    ));
    push(
        &mut timeline,
        posed
            .with_payload(question(Some(QuestionAnswer::Skipped)))
            .finished(),
    );
    assert!(timeline.awaiting_user().is_none());
    assert_eq!(timeline.len(), 2);

    let gate =
        event(session, TraceKind::GateCheck, "flutter analyze").with_payload(TracePayload::Gate {
            check: "analyze".to_owned(),
            command: "flutter analyze".to_owned(),
            status: GateStatus::Passed,
            output: String::new(),
        });
    push(&mut timeline, gate);
    assert!(matches!(timeline.items()[2], TimelineItem::Gate(_)));
}

#[test]
fn edits_are_summed_per_file_for_the_changes_panel() {
    let session = SessionId::new();
    let timeline = Timeline::from_events(
        [
            edit(session, "lib/auth/auth_bloc.dart", 12, 4),
            edit(session, "lib/auth/auth_event.dart", 7, 0),
            command(session, "flutter test", Some(0), "All tests passed!"),
            edit(session, "lib/auth/auth_bloc.dart", 3, 1),
        ]
        .map(Arc::new),
    );

    let changes = timeline.file_changes();
    assert_eq!(changes.len(), 2);
    assert_eq!(changes[0].path, "lib/auth/auth_bloc.dart");
    assert_eq!((changes[0].added, changes[0].removed), (15, 5));
    assert_eq!(changes[0].hunks.len(), 2);
    assert_eq!((changes[1].added, changes[1].removed), (7, 0));
}

#[test]
fn old_items_can_be_dropped_without_losing_later_updates() {
    let session = SessionId::new();
    let mut timeline = Timeline::default();
    for index in 0..10 {
        push(
            &mut timeline,
            command(session, &format!("step {index}"), Some(0), "ok"),
        );
    }
    let running = command(session, "cargo test", None, "");
    push(&mut timeline, running.clone());

    assert!(timeline.keep_last(4));
    assert!(!timeline.keep_last(4));
    assert_eq!(timeline.len(), 4);
    assert_eq!(
        row(&timeline.items()[0]).label().code.as_deref(),
        Some("step 7")
    );
    assert_eq!(
        push(&mut timeline, running.finished()),
        Some(TimelineChange::Changed { at: 3 })
    );
    assert_eq!(
        push(&mut timeline, command(session, "cargo fmt", Some(0), "")),
        Some(TimelineChange::Added { at: 4 })
    );
}
