#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc;

use ade_core::timeline::event_label;
use ade_core::{
    EventId, PermissionDecision, RowKind, SUBAGENT_WROTE, SessionId, Stage, Subagent,
    SubagentState, Timeline, TimelineChange, TimelineItem, ToolStatus, TraceEvent, TraceKind,
    TracePayload, refused_by_claude,
};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::json;

const APART: &str = r#"{"isAsync":true,"status":"async_launched","agentId":"a1"}"#;

struct Turn {
    session: SessionId,
    clock: DateTime<Utc>,
    timeline: Timeline,
}

impl Turn {
    fn new() -> Self {
        Self {
            session: SessionId::new(),
            clock: DateTime::from_timestamp(1_800_000_000, 0).unwrap(),
            timeline: Timeline::default(),
        }
    }

    fn event(&mut self, kind: TraceKind, summary: &str) -> TraceEvent {
        self.clock += TimeDelta::seconds(1);
        TraceEvent::new(self.session, Stage::Direct, "claude", kind, summary)
            .with_timestamps(self.clock, Some(self.clock))
    }

    fn read(&mut self, target: &str) -> TraceEvent {
        self.event(TraceKind::ToolCall, "Read")
            .with_payload(TracePayload::Tool {
                tool: "Read".to_owned(),
                input: json!({ "file_path": target }),
                output: Some("…".to_owned()),
                status: ToolStatus::Completed,
            })
    }

    fn launch(&mut self, task: &str, status: ToolStatus, output: Option<&str>) -> TraceEvent {
        let mut launch = self
            .event(TraceKind::Subagent, task)
            .with_payload(TracePayload::Tool {
                tool: "Agent".to_owned(),
                input: json!({ "description": task, "subagent_type": "Explore" }),
                output: output.map(str::to_owned),
                status,
            });
        if status == ToolStatus::Running {
            launch.finished_at = None;
        }
        launch
    }

    fn apart(&mut self, task: &str) -> TraceEvent {
        self.launch(task, ToolStatus::Completed, Some(APART))
    }

    fn report(&mut self, of: EventId, summary: &str, text: &str) -> TraceEvent {
        by(
            of,
            self.event(TraceKind::Subagent, summary)
                .with_payload(TracePayload::Text {
                    text: text.to_owned(),
                }),
        )
    }

    fn push(&mut self, event: TraceEvent) -> Option<TimelineChange> {
        self.timeline.apply(Arc::new(event))
    }

    fn subagent(&self, at: usize) -> &Subagent {
        match &self.timeline.items()[at] {
            TimelineItem::Subagent(subagent) => subagent,
            other => panic!("expected a subagent, got {other:?}"),
        }
    }
}

fn by(agent: EventId, event: TraceEvent) -> TraceEvent {
    let mut event = event.with_parent(agent);
    event.agent = "Explore".to_owned();
    event
}

fn permission(event: TraceEvent, id: &str, decision: Option<PermissionDecision>) -> TraceEvent {
    let mut event = event.with_payload(TracePayload::Permission {
        request_id: id.to_owned(),
        tool: "Bash".to_owned(),
        detail: "make".to_owned(),
        asked: None,
        decision,
    });
    if decision.is_none() {
        event.finished_at = None;
    }
    event
}

#[test]
fn every_subagent_gathers_its_own_steps_in_one_place() {
    let mut turn = Turn::new();
    let (first, second) = (turn.apart("Add sub"), turn.apart("Add tests"));
    let (one, two) = (first.id, second.id);
    let step = turn.read("lib/a.dart");
    turn.push(step);
    turn.push(first);
    turn.push(second);
    for (agent, at) in [(one, 1), (two, 2), (one, 1)] {
        let step = by(agent, turn.read("lib/b.dart"));
        assert_eq!(turn.push(step), Some(TimelineChange::Changed { at }));
    }
    let own = turn.read("lib/c.dart");
    assert_eq!(turn.push(own), Some(TimelineChange::Changed { at: 0 }));
    let said = turn.event(TraceKind::Message, "Both are on it.");
    turn.push(said);
    let late = by(two, turn.read("lib/d.dart"));
    let id = late.id;
    assert_eq!(turn.push(late), Some(TimelineChange::Changed { at: 2 }));

    assert_eq!(turn.timeline.len(), 4);
    assert_eq!(turn.subagent(1).task(), Some("Add sub"));
    assert_eq!(turn.subagent(1).kind(), "Explore");
    assert_eq!(turn.subagent(1).steps(), 2);
    assert_eq!(turn.subagent(2).steps(), 2);
    assert_eq!(turn.subagent(2).items().len(), 1);
    let doing = turn.subagent(2).doing().unwrap();
    assert_eq!(doing.code.as_deref(), Some("d.dart"));
    assert_eq!(turn.timeline.event(id).unwrap().id, id);
}

#[test]
fn a_launch_that_returns_at_once_is_not_a_finished_subagent() {
    let mut turn = Turn::new();
    let running = turn.launch("Add sub", ToolStatus::Running, None);
    let launch = running.id;
    turn.push(running);
    assert_eq!(turn.subagent(0).state(), SubagentState::Working);
    let launched = turn.apart("Add sub").with_id(launch);
    assert_eq!(turn.push(launched), Some(TimelineChange::Changed { at: 0 }));
    assert_eq!(turn.subagent(0).state(), SubagentState::Working);
    assert_eq!(turn.subagent(0).report(), None);

    let step = by(launch, turn.read("a.rs"));
    turn.push(step);
    let back = turn.report(launch, "Subagent reported back", "## Done\n\nAll good.");
    turn.push(back);
    let done = turn.subagent(0);
    assert_eq!(done.state(), SubagentState::Done);
    assert_eq!(done.steps(), 1);
    assert_eq!(done.report().unwrap().1, "## Done\n\nAll good.");
    assert_eq!(done.ended_at(), Some(turn.clock));

    let bare = r#"Agent "Add sub" finished"#;
    let notified = turn.report(launch, bare, bare);
    turn.push(notified);
    assert_eq!(
        turn.subagent(0).report().unwrap().1,
        "## Done\n\nAll good.",
        "a note without a report does not take its place"
    );
}

#[test]
fn a_subagent_the_turn_waits_for_ends_with_its_launch() {
    let mut turn = Turn::new();
    let running = turn.launch("Look around", ToolStatus::Running, None);
    let id = running.id;
    turn.push(running);
    let step = by(id, turn.read("a.rs"));
    turn.push(step);
    assert!(!turn.timeline.subagents_left(), "its turn still runs");
    let done = turn
        .launch("Look around", ToolStatus::Completed, Some("Nothing odd."))
        .with_id(id);
    turn.push(done);
    assert_eq!(turn.subagent(0).state(), SubagentState::Done);
    assert_eq!(turn.subagent(0).report().unwrap().1, "Nothing odd.");

    let refused = turn.launch("Go on", ToolStatus::Failed, Some("Not allowed"));
    turn.push(refused);
    assert_eq!(turn.subagent(1).state(), SubagentState::Failed);
    assert_eq!(turn.subagent(1).report().unwrap().1, "Not allowed");
}

#[test]
fn a_subagent_that_is_woken_works_again_until_its_next_report() {
    let mut turn = Turn::new();
    let launch = turn.apart("Add sub");
    let id = launch.id;
    turn.push(launch);
    let first = turn.report(id, "Subagent reported back", "First");
    turn.push(first);
    let step = by(id, turn.read("a.rs"));
    turn.push(step);
    assert_eq!(turn.subagent(0).state(), SubagentState::Working);
    let failed = turn.report(id, r#"Agent "Add sub" failed: no network"#, "Second");
    turn.push(failed);
    assert_eq!(turn.subagent(0).state(), SubagentState::Failed);
    assert_eq!(turn.subagent(0).report().unwrap().1, "Second");
}

#[test]
fn whoever_never_reported_has_left_when_the_session_rests() {
    let mut turn = Turn::new();
    let launch = turn.apart("Add sub");
    let id = launch.id;
    turn.push(launch);
    let other = turn.apart("Add tests");
    turn.push(other);
    let step = by(id, turn.read("a.rs"));
    turn.push(step);
    let heard = turn.clock;
    assert!(turn.timeline.subagents_left());
    assert!(!turn.timeline.subagents_left());
    assert_eq!(turn.subagent(1).state(), SubagentState::Left);
    assert_eq!(turn.subagent(0).state(), SubagentState::Left);
    assert_eq!(turn.subagent(0).ended_at(), Some(heard));
    let woken = by(id, turn.read("b.rs"));
    turn.push(woken);
    assert_eq!(turn.subagent(0).state(), SubagentState::Working);
}

#[test]
fn a_stored_turn_reads_the_same_as_a_live_one() {
    let mut turn = Turn::new();
    let mut running = turn.launch("Look around", ToolStatus::Running, None);
    let id = running.id;
    let step = by(id, turn.read("a.rs"));
    turn.clock += TimeDelta::seconds(5);
    running.finished_at = Some(turn.clock);
    let done = running.with_payload(TracePayload::Tool {
        tool: "Agent".to_owned(),
        input: json!({}),
        output: Some("Nothing odd.".to_owned()),
        status: ToolStatus::Completed,
    });
    turn.push(done);
    turn.push(step);
    assert_eq!(turn.subagent(0).state(), SubagentState::Done);
    assert_eq!(turn.subagent(0).kind(), "general-purpose");
}

#[test]
fn a_card_of_a_subagent_waits_in_the_main_flow_and_its_block_waits() {
    let mut turn = Turn::new();
    let launch = turn.apart("Add sub");
    let id = launch.id;
    turn.push(launch);
    let card = by(id, turn.event(TraceKind::Permission, "Bash"));
    let asked = permission(card.clone(), "r1", None);
    assert_eq!(turn.push(asked), Some(TimelineChange::Added { at: 1 }));
    assert!(turn.timeline.awaiting_user().is_some());
    assert_eq!(turn.subagent(0).state(), SubagentState::Waiting);

    let answered = permission(card, "r1", Some(PermissionDecision::AllowOnce));
    let moved = TimelineChange::Moved { from: 1, to: 0 };
    assert_eq!(turn.push(answered), Some(moved));
    assert_eq!(turn.subagent(0).state(), SubagentState::Working);

    let refused = by(id, turn.event(TraceKind::Permission, "Bash"));
    let refused = permission(
        refused,
        &refused_by_claude("t1"),
        Some(PermissionDecision::Deny),
    );
    assert_eq!(turn.push(refused), Some(TimelineChange::Changed { at: 0 }));
    assert_eq!(turn.subagent(0).items().len(), 2);
}

#[test]
fn steps_without_a_known_launch_still_belong_together() {
    let mut turn = Turn::new();
    let unknown = EventId::new();
    let first = by(unknown, turn.read("a.rs"));
    assert_eq!(turn.push(first), Some(TimelineChange::Added { at: 0 }));
    let wrote = turn.report(unknown, SUBAGENT_WROTE, "Half way there.");
    turn.push(wrote);
    let next = by(unknown, turn.read("b.rs"));
    turn.push(next);
    let subagent = turn.subagent(0);
    assert_eq!((subagent.task(), subagent.kind()), (None, "Explore"));
    assert_eq!(subagent.state(), SubagentState::Working);
    assert_eq!(subagent.steps(), 2);
    assert!(matches!(subagent.items()[1], TimelineItem::Text(_)));
}

#[test]
fn steps_nobody_could_tell_apart_end_with_the_last_launch_of_their_type() {
    let mut turn = Turn::new();
    let launches = [
        turn.launch("Look left", ToolStatus::Running, None),
        turn.launch("Look right", ToolStatus::Running, None),
    ];
    for launch in launches.clone() {
        turn.push(launch);
    }
    for _ in 0..2 {
        let step = by(EventId::new(), turn.read("a.rs"));
        turn.push(step);
    }
    let states = |turn: &Turn| [2, 3].map(|at| turn.subagent(at).state());
    for (launch, expected) in launches
        .into_iter()
        .zip([SubagentState::Working, SubagentState::Done])
    {
        let done = turn
            .launch("Looked", ToolStatus::Completed, Some("Nothing odd."))
            .with_id(launch.id);
        turn.push(done);
        assert_eq!(states(&turn), [expected, expected]);
    }
}

#[test]
fn a_subagent_may_launch_its_own_subagent() {
    let mut turn = Turn::new();
    let outer = turn.apart("Refactor");
    let outer_id = outer.id;
    turn.push(outer);
    let inner = by(outer_id, turn.apart("Check"));
    let inner_id = inner.id;
    assert_eq!(turn.push(inner), Some(TimelineChange::Added { at: 1 }));
    let step = by(inner_id, turn.read("a.rs"));
    assert_eq!(turn.push(step), Some(TimelineChange::Changed { at: 1 }));
    assert_eq!(turn.subagent(0).steps(), 1);
    assert_eq!(turn.subagent(1).steps(), 1);
}

#[test]
fn trimming_keeps_a_working_subagent_and_all_its_edits() {
    let mut turn = Turn::new();
    let (open, over) = (turn.apart("Open"), turn.apart("Over"));
    let (working, done) = (open.id, over.id);
    turn.push(over);
    turn.push(open);
    let back = turn.report(done, "Subagent reported back", "Done");
    turn.push(back);
    for index in 0..9 {
        let said = turn.event(TraceKind::Message, &format!("Note {index}"));
        turn.push(said);
    }
    assert!(turn.timeline.keep_last(4));
    assert_eq!(turn.timeline.len(), 5);
    assert_eq!(turn.timeline.pinned_at_front(), 1);
    assert_eq!(turn.subagent(0).key(), working);

    for (at, author) in [(3, None), (1, Some(working)), (2, None)] {
        let mut edit =
            turn.event(TraceKind::FileEdit, "Edit")
                .with_payload(TracePayload::FileEdit {
                    path: "a.rs".to_owned(),
                    added: 1,
                    removed: 0,
                    diff: at.to_string(),
                });
        edit.started_at += TimeDelta::minutes(at);
        edit.parent_id = author;
        turn.push(edit);
    }
    let changes = turn.timeline.file_changes();
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].hunks, ["1", "2", "3"], "in the order they came");
}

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
