#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use ade_core::timeline::event_label;
use ade_core::{
    RowKind, SessionId, Timeline, TimelineChange, TimelineItem, TraceKind, TracePayload,
};

use common::rows::{command, edit, event, push, row, tool};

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
                RowKind::Work => "work",
                _ => "row",
            },
            _ => "other",
        })
        .collect();
    assert_eq!(kinds, ["prompt", "text", "work"]);

    let work = row(&timeline.items()[2]);
    assert_eq!(
        work.label().text,
        "Edited 1 file, ran 1 command, read 1 file"
    );
    assert_eq!(work.diff_stat(), (86, 0));
    assert!(work.failed());
    let [read, edited, ran] = work.events() else {
        panic!("expected three events");
    };
    let read = event_label(RowKind::Work, read);
    assert_eq!(
        (read.text.as_str(), read.code.as_deref()),
        ("Read", Some("SettingsPage.tsx"))
    );
    let edited = event_label(RowKind::Work, edited);
    assert_eq!(edited.text, "Edited");
    assert_eq!(edited.code.as_deref(), Some("SettingsDialog.tsx"));
    let ran = event_label(RowKind::Work, ran);
    assert_eq!(ran.text, "Ran");
    assert_eq!(ran.code.as_deref(), Some("bun test settings"));
    assert_eq!(ran.note.as_deref(), Some("14 passed · 1 failed"));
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

    assert_eq!(timeline.len(), 1);
    let work = row(&timeline.items()[0]);
    assert_eq!(work.kind(), RowKind::Work);
    assert_eq!(work.events().len(), 9);
    assert_eq!(
        work.label().text,
        "Edited 2 files, read 4 files, ran 2 searches"
    );
    assert_eq!(work.diff_stat(), (22, 5));
    assert_eq!(timeline.events_of(RowKind::Read).count(), 4);
}

#[test]
fn a_message_from_the_agent_closes_the_group_and_one_kind_keeps_its_own_label() {
    let session = SessionId::new();
    let mut timeline = Timeline::default();
    push(&mut timeline, tool(session, "Read", "lib/a.dart"));
    push(&mut timeline, tool(session, "Read", "lib/b.dart"));
    push(&mut timeline, tool(session, "Read", "lib/c.dart"));
    push(
        &mut timeline,
        event(session, TraceKind::Message, "The bloc owns the state."),
    );
    assert_eq!(
        push(&mut timeline, tool(session, "Read", "pubspec.yaml")),
        Some(TimelineChange::Added { at: 2 })
    );

    assert_eq!(timeline.len(), 3);
    let reads = row(&timeline.items()[0]);
    assert_eq!(reads.kind(), RowKind::Read);
    assert_eq!(reads.label().text, "Read 3 files");
    assert!(reads.is_merged());
    assert_eq!(
        row(&timeline.items()[2]).label().code.as_deref(),
        Some("pubspec.yaml")
    );
}

#[test]
fn a_long_run_without_messages_is_cut_into_groups_of_fifty() {
    let session = SessionId::new();
    let mut timeline = Timeline::default();
    for index in 0..120 {
        push(
            &mut timeline,
            command(session, &format!("step {index}"), Some(0), "ok"),
        );
    }

    let sizes: Vec<usize> = timeline
        .items()
        .iter()
        .map(|item| row(item).events().len())
        .collect();
    assert_eq!(sizes, [50, 50, 20]);
}

#[test]
fn a_running_step_inside_a_group_is_named_in_its_note() {
    let session = SessionId::new();
    let mut timeline = Timeline::default();
    push(&mut timeline, tool(session, "Read", "Cargo.toml"));
    push(&mut timeline, command(session, "cargo test", None, ""));

    let work = row(&timeline.items()[0]);
    assert!(work.is_running());
    assert_eq!(work.label().text, "Ran 1 command, read 1 file");
    assert_eq!(work.label().note.as_deref(), Some("Running cargo test"));
}

#[test]
fn commands_join_one_row_and_subagents_stay_apart() {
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
    assert_eq!(kinds, [RowKind::Work, RowKind::Subagent, RowKind::Subagent]);
    let work = row(&timeline.items()[0]);
    assert_eq!(work.label().text, "Ran 3 commands");
    assert_eq!(work.events_of(RowKind::Git).count(), 1);
    assert_eq!(
        event_label(RowKind::Work, &work.events()[0])
            .note
            .as_deref(),
        Some("No issues found!")
    );
    assert_eq!(event_label(RowKind::Work, &work.events()[2]).note, None);
    assert_eq!(row(&timeline.items()[1]).label().text, "Reviewer started");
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
