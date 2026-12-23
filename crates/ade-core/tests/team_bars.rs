#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use std::time::Duration;

use ade_core::team::{Member, SpanKind};
use ade_core::{Delivery, EventId, Picture, Reel, RowKind, TraceKind, TracePayload};
use chrono::TimeDelta;
use serde_json::json;

use common::crew::Crew;
use common::turn::by;

fn kinds(member: &Member) -> Vec<SpanKind> {
    member.spans().iter().map(|span| span.kind).collect()
}

fn child(crew: &mut Crew, task: &str) -> EventId {
    crew.launch(json!({ "description": task }))
}

fn signed(picture: &Picture) -> Vec<bool> {
    let marked = picture.marked();
    let keys = picture.members.iter().filter_map(Member::key);
    keys.map(|key| marked.contains(&key)).collect()
}

#[test]
fn the_time_of_a_team_runs_from_what_the_person_asked() {
    let mut crew = Crew::asked("Split the work");
    let asked = crew.now();
    crew.pass(12);
    child(&mut crew, "Add sub");
    crew.pass(30);
    let picture = crew.picture();
    assert_eq!(picture.began, asked);
    assert_eq!(picture.main.began(), asked);
    assert_eq!(picture.took(), TimeDelta::seconds(43));
}

#[test]
fn whoever_waits_for_its_own_has_a_quiet_stretch_and_a_bright_one() {
    let mut crew = Crew::asked("Split the work");
    let one = child(&mut crew, "Add sub");
    crew.pass(40);
    let waiting = crew.picture();
    assert_eq!(kinds(&waiting.main), [SpanKind::Work, SpanKind::Waits]);
    assert!(waiting.main.spans()[1].until.is_none(), "it goes on");
    assert_eq!(kinds(&waiting.members[0]), [SpanKind::Work]);

    crew.reports(one, "Added sub.", None);
    crew.pass(5);
    crew.reads(None, "a.rs");
    let back = crew.picture();
    assert_eq!(
        kinds(&back.main),
        [SpanKind::Work, SpanKind::Waits, SpanKind::Work]
    );
    let spans = back.main.spans();
    assert_eq!(spans[1].until, Some(spans[2].from), "no hole between them");
    assert_eq!(spans[1].until, back.members[0].ended());
}

#[test]
fn a_question_to_the_person_stays_in_the_bar_after_its_answer() {
    let mut crew = Crew::asked("Split the work");
    let one = child(&mut crew, "Add sub");
    crew.pass(5);
    let mut card = crew.asks(one, None);
    crew.pass(20);
    assert_eq!(
        kinds(&crew.picture().members[0]),
        [SpanKind::Work, SpanKind::Asks]
    );
    if let TracePayload::Permission { decision, .. } = &mut card.payload {
        *decision = Some(ade_core::PermissionDecision::AllowOnce);
    }
    card.finished_at = Some(crew.now());
    crew.tell(card);
    crew.pass(3);
    crew.reports(one, "Added sub.", None);
    assert_eq!(
        kinds(&crew.picture().members[0]),
        [SpanKind::Work, SpanKind::Asks, SpanKind::Work]
    );
}

#[test]
fn a_failure_is_remembered_after_the_agent_was_started_again() {
    let mut crew = Crew::asked("Split the work");
    let one = child(&mut crew, "Add sub");
    crew.pass(9);
    let fault = crew.turn.event(TraceKind::Error, "Claude is overloaded");
    let failed_at = fault.started_at;
    crew.tell(by(one, fault));
    assert_eq!(crew.picture().members[0].failures(), [failed_at]);
    crew.pass(4);
    crew.writes(None, ("a1", Some(one)), Delivery::Woke);
    crew.pass(6);
    crew.reports(one, "Added sub.", None);
    let picture = crew.picture();
    assert_eq!(picture.members[0].failures(), [failed_at]);
    assert_eq!(picture.members[0].fault(), None, "it is not failed now");
    assert_eq!(kinds(&picture.members[0]).len(), 2, "two rounds");
}

#[test]
fn a_sign_is_given_only_to_those_who_could_be_taken_for_one_another() {
    let mut crew = Crew::asked("Split the work");
    let one = child(&mut crew, "Add sub");
    let two = child(&mut crew, "Add mul");
    let three = child(&mut crew, "Write the docs");
    assert_eq!(signed(&crew.picture()), [false, false, false]);
    crew.edits(Some(one), "src/lib.rs");
    crew.edits(Some(three), "README.md");
    assert_eq!(signed(&crew.picture()), [false, false, false]);
    crew.edits(Some(two), "src/lib.rs");
    assert_eq!(signed(&crew.picture()), [true, true, false]);
}

#[test]
fn twins_by_name_and_two_on_a_device_have_signs_too() {
    let mut crew = Crew::asked("Split the work");
    child(&mut crew, "Check");
    child(&mut crew, "Check");
    let taps = child(&mut crew, "Tap through");
    let swipes = child(&mut crew, "Swipe through");
    assert_eq!(signed(&crew.picture()), [true, true, false, false]);
    let tap = |crew: &mut Crew, who| {
        let step = crew
            .turn
            .event(TraceKind::ToolCall, "tap")
            .with_payload(TracePayload::Tool {
                tool: "mcp__usta__device_tap".to_owned(),
                input: json!({ "x": 1, "y": 2 }),
                output: Some("ok".to_owned()),
                status: ade_core::ToolStatus::Completed,
            });
        assert_eq!(RowKind::of(&step), Some(RowKind::Device));
        crew.tell(by(who, step));
    };
    tap(&mut crew, taps);
    assert_eq!(signed(&crew.picture()), [true, true, false, false]);
    tap(&mut crew, swipes);
    assert_eq!(signed(&crew.picture()), [true; 4]);
}

#[test]
fn every_event_of_a_replay_has_its_time_and_a_silence_is_short() {
    let mut crew = Crew::asked("Split the work");
    let one = child(&mut crew, "Add sub");
    let two = child(&mut crew, "Add mul");
    crew.pass(600);
    crew.reports(one, "Added sub.", None);
    crew.reports(two, "Added mul.", None);
    let reel = Reel::of(&crew.team());
    let films: Vec<Duration> = reel.stops().iter().map(|stop| stop.film).collect();
    assert_eq!(films.len(), 4);
    for pair in films.windows(2) {
        let between = pair[1] - pair[0];
        assert!(between >= Duration::from_millis(400), "{between:?}");
        assert!(between <= Duration::from_millis(1_800), "{between:?}");
    }
}

#[test]
fn the_newest_act_wins_over_a_call_whose_end_nobody_told() {
    let mut crew = Crew::asked("Split the work");
    let one = child(&mut crew, "Add sub");
    let mut memory = crew
        .turn
        .event(TraceKind::ToolCall, "Memory: read")
        .with_payload(TracePayload::Tool {
            tool: "mcp__memory__memory_read".to_owned(),
            input: json!({ "path": "notes.md" }),
            output: None,
            status: ade_core::ToolStatus::Running,
        });
    memory.finished_at = None;
    crew.tell(by(one, memory));
    crew.pass(3);
    let mut command = crew.runs(Some(one), "git branch --show-current");
    let now = |crew: &Crew| {
        let picture = crew.picture();
        let (label, is_now) = picture.members[0].doing().unwrap();
        let mut timeline = ade_core::Timeline::default();
        for event in &crew.told {
            timeline.apply(std::sync::Arc::new(event.clone()));
        }
        let in_the_chat = timeline.items().iter().find_map(|item| match item {
            ade_core::TimelineItem::Subagent(subagent) => subagent.doing(),
            _ => None,
        });
        assert_eq!(Some(label), in_the_chat.as_ref(), "one act in both places");
        (label.text.clone(), is_now)
    };
    assert_eq!(now(&crew), ("Running".to_owned(), true));
    crew.pass(1);
    command.finished_at = Some(crew.now());
    crew.tell(command);
    crew.pass(4);
    assert_eq!(now(&crew), ("Ran".to_owned(), false));
}

#[test]
fn a_call_whose_end_nobody_told_does_not_keep_its_agent_from_waiting() {
    let mut crew = Crew::asked("Split the work");
    let mut memory = crew.turn.event(TraceKind::ToolCall, "Memory: read");
    memory = memory.with_payload(TracePayload::Tool {
        tool: "mcp__memory__memory_read".to_owned(),
        input: json!({}),
        output: None,
        status: ade_core::ToolStatus::Running,
    });
    memory.finished_at = None;
    child(&mut crew, "Add sub");
    crew.tell(memory);
    crew.pass(4);
    crew.reads(None, "a.rs");
    crew.pass(30);
    let picture = crew.picture();
    assert_eq!(picture.main.waits_for().len(), 1);
    assert_eq!(kinds(&picture.main).last(), Some(&SpanKind::Waits));
}

#[test]
fn whoever_went_on_to_speak_no_longer_does_its_last_step() {
    let mut crew = Crew::asked("Split the work");
    child(&mut crew, "Add mul");
    crew.reads(None, "a.rs");
    assert!(crew.picture().main.doing().is_some());
    crew.pass(2);
    let words = crew.turn.event(TraceKind::Message, "Three parts, at once.");
    crew.tell(words);
    child(&mut crew, "Add sub");
    let picture = crew.picture();
    assert_eq!(picture.main.doing(), None);
    assert_eq!(picture.main.said(), Some("Three parts, at once."));
    crew.pass(1);
    crew.reads(None, "b.rs");
    let (label, _) = crew
        .picture()
        .main
        .doing()
        .map(|(it, now)| (it.clone(), now))
        .unwrap();
    assert_eq!(label.code.as_deref(), Some("b.rs"));
}

#[test]
fn the_waiting_of_the_main_agent_is_still_seen_when_all_is_done() {
    let mut crew = Crew::asked("Split the work");
    crew.pass(10);
    let one = child(&mut crew, "Add sub");
    crew.pass(40);
    crew.reports(one, "Added.", None);
    crew.pass(1);
    crew.reads(None, "a.rs");
    let open = kinds(&crew.picture().main);
    let over = crew.picture().at_rest();
    assert!(over.is_over());
    assert_eq!(kinds(&over.main), open);
    let waits = |kind: &&SpanKind| **kind == SpanKind::Waits;
    assert_eq!(open.iter().filter(waits).count(), 1);
    crew.prompt("And now the docs");
    let left = crew.picture();
    assert!(!left.main.is_open());
    assert_eq!(kinds(&left.main), open, "the next task changes nothing");
}
