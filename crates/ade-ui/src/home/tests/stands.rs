use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, Cause, DiffStat, Ended, GateStatus, Limit, SessionId, SessionTask,
    TaskSession, TaskState, ToolStatus, TraceKind, TracePayload, Trouble, time,
};
use chrono::TimeDelta;
use gpui_kit::TestAppContext;
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt;

use super::super::away::Away;
use super::super::{PLACE, entries};
use super::{Desk, RESTED, asks, desk, edited, told};
use crate::cockpit::HomeKey;
use crate::evidence::tests::proof;
use crate::ids;

fn asked_for(session: &TaskSession, words: &str) -> BusEvent {
    let text = TracePayload::Text {
        text: words.to_owned(),
    };
    asks(session, TraceKind::Prompt, text)
}

fn committed(session: &TaskSession) -> BusEvent {
    let payload = TracePayload::Command {
        command: "git commit -m total".to_owned(),
        exit_code: Some(0),
        output: String::new(),
    };
    asks(session, TraceKind::Command, payload)
}

impl Desk<'_> {
    fn sections(&mut self) -> Vec<(HomeKey, String, bool)> {
        let cockpit = self
            .shell
            .read_with(self.cx, |shell, _| shell.cockpit().clone());
        self.cx.update(|_, cx| {
            let entries = entries(&cockpit, &Away::default(), cx).into_iter();
            let told = entries.map(|entry| {
                let title = entry.session.title.clone();
                (entry.section, title, entry.has_its_change)
            });
            told.collect()
        })
    }

    pub(super) fn sentence(&mut self) -> String {
        self.cx.update(|window, _| {
            let words = window.find(ids::HOME_HEADLINE);
            words.label().unwrap_or_default().to_owned()
        })
    }

    fn row_words(&mut self, id: SessionId) -> String {
        let row = ids::session_words(PLACE, id);
        self.cx.update(|window, _| {
            let drawn = texts(window);
            let own = drawn.iter().filter(|text| text.path().contains(&row));
            let own: Vec<&str> = own.map(|text| text.text()).collect();
            own.join("|")
        })
    }
}

#[gpui_kit::test]
fn home_puts_what_needs_you_first(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let of = |desk: &Desk<'_>, title: &str, status| told(&desk.session(title, status));
    let failed = desk
        .session("Failed checks", AgentStatus::ReadyForReview)
        .with_gate_status(GateStatus::Failed);
    let events = vec![
        of(&desk, "Idle tidy-up", AgentStatus::Idle),
        of(&desk, "Ready unlock", AgentStatus::ReadyForReview),
        of(&desk, "Busy picker", AgentStatus::Working),
        told(&failed),
        of(&desk, "Asking header", AgentStatus::NeedsYou),
    ];
    desk.hears(events);
    let stands: Vec<(HomeKey, String)> = desk
        .sections()
        .into_iter()
        .map(|(key, title, _)| (key, title))
        .collect();
    let told = |key, title: &str| (key, title.to_owned());
    assert_eq!(
        stands,
        [
            told(HomeKey::NeedsYou, "Failed checks"),
            told(HomeKey::NeedsYou, "Asking header"),
            told(HomeKey::Working, "Busy picker"),
            told(HomeKey::Review, "Ready unlock"),
            told(HomeKey::Idle, "Idle tidy-up"),
        ]
    );
}

#[gpui_kit::test]
fn work_that_claude_committed_itself_is_ready_and_has_nothing_to_look_at(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let done = desk.session("Count the total", AgentStatus::Idle);
    desk.hears(vec![
        told(&done),
        asked_for(&done, "Count the total and commit it"),
        edited(&done),
        committed(&done),
    ]);
    desk.pass(RESTED);
    let title = done.title.clone();
    assert_eq!(desk.sections(), [(HomeKey::Review, title, false)]);
    assert_eq!(desk.sentence(), "Nothing needs you. One ready.");
    assert!(!desk.sees(ids::home_review(done.id)));
}

#[gpui_kit::test]
fn a_word_of_thanks_does_not_dim_what_was_not_committed(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let changed = DiffStat {
        added: 46,
        removed: 9,
        files: 2,
    };
    let mut done = desk.session("Widget timeline", AgentStatus::Idle);
    done.diff = changed;
    desk.hears(vec![
        told(&done),
        asked_for(&done, "Refresh it"),
        edited(&done),
        asked_for(&done, "Thanks"),
    ]);
    desk.pass(RESTED);
    let title = done.title.clone();
    assert_eq!(desk.sections(), [(HomeKey::Review, title.clone(), true)]);
    assert_eq!(desk.row_words(done.id), "Widget timeline|Not checked");
    done.diff = DiffStat::default();
    done.updated_at += TimeDelta::milliseconds(1);
    desk.hears(vec![told(&done)]);
    desk.pass(RESTED);
    assert_eq!(desk.sections(), [(HomeKey::Idle, title, false)]);
}

fn proven(session: &TaskSession, has_passed: bool) -> BusEvent {
    let mut proof = proof("src/total.rs", true, false);
    proof.session_id = session.id;
    if !has_passed {
        proof.checks[0].passed = false;
        proof.checks[0].ended = Some(Ended::Failed);
    }
    BusEvent::Proof(Arc::new(proof))
}

fn read(session: &TaskSession) -> BusEvent {
    let payload = TracePayload::Tool {
        tool: "Read".to_owned(),
        input: serde_json::json!({ "file_path": "README.md" }),
        output: Some(String::new()),
        status: ToolStatus::Completed,
    };
    asks(session, TraceKind::ToolCall, payload)
}

#[gpui_kit::test]
fn a_row_the_headline_and_the_sidebar_say_what_the_checks_said(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let mut done = desk.session("Widget timeline", AgentStatus::ReadyForReview);
    done.diff = DiffStat {
        added: 46,
        removed: 9,
        files: 2,
    };
    let title = done.title.clone();
    desk.hears(vec![
        told(&done),
        asked_for(&done, "Refresh it"),
        edited(&done),
        proven(&done, true),
    ]);
    desk.pass(RESTED);
    assert_eq!(desk.row_words(done.id), "Widget timeline|Tests passed");
    assert_eq!(desk.sentence(), "Nothing needs you. One ready.");

    desk.hears(vec![asked_for(&done, "What is in it?"), read(&done)]);
    desk.pass(RESTED);
    assert_eq!(
        desk.row_words(done.id),
        "Widget timeline|Tests passed",
        "a question changes nothing"
    );

    desk.hears(vec![asked_for(&done, "Round it"), edited(&done)]);
    desk.pass(RESTED);
    assert_eq!(desk.row_words(done.id), "Widget timeline|Not checked");

    desk.hears(vec![proven(&done, false)]);
    desk.pass(RESTED);
    assert_eq!(desk.sections(), [(HomeKey::NeedsYou, title, true)]);
    assert_eq!(desk.sentence(), "One needs you.");
    let cockpit = desk
        .shell
        .read_with(desk.cx, |shell, _| shell.cockpit().clone());
    cockpit.read_with(desk.cx, |cockpit, _| {
        assert_eq!(cockpit.state().section_of(&done), HomeKey::NeedsYou);
    });
}

#[gpui_kit::test]
fn of_three_talks_in_one_folder_only_the_one_that_edited_is_ready(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let changed = DiffStat {
        added: 99,
        removed: 10,
        files: 1,
    };
    let sessions = ["Count the total", "What is a trip", "Where is the form"].map(|title| {
        desk.session(title, AgentStatus::ReadyForReview)
            .with_diff(changed)
    });
    let mut events = Vec::new();
    for session in &sessions {
        events.push(told(session));
        events.push(asked_for(session, "Tell me"));
    }
    events.push(edited(&sessions[0]));
    desk.hears(events);
    desk.pass(RESTED);
    let stands = |key, at: usize, change| (key, sessions[at].title.clone(), change);
    assert_eq!(
        desk.sections(),
        [
            stands(HomeKey::Review, 0, true),
            stands(HomeKey::Idle, 1, false),
            stands(HomeKey::Idle, 2, false),
        ]
    );
    assert_eq!(desk.sentence(), "Nothing needs you. One ready.");
    let can_look = sessions
        .each_ref()
        .map(|it| desk.sees(ids::home_review(it.id)));
    assert_eq!(can_look, [true, false, false]);
}

#[gpui_kit::test]
fn who_works_without_a_plan_is_told_by_the_last_request(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let works = desk.session("Count the total", AgentStatus::Working);
    desk.hears(vec![told(&works), asked_for(&works, "Count the total")]);
    desk.pass(RESTED);
    assert_eq!(
        desk.row_words(works.id),
        "Count the total|Thinking",
        "a name is not said twice"
    );
    desk.hears(vec![
        edited(&works),
        asked_for(&works, "\nNow round it up\nand test it"),
    ]);
    desk.pass(RESTED);
    assert_eq!(desk.row_words(works.id), "Count the total|Now round it up");
}

#[gpui_kit::test]
fn who_waits_for_the_limit_is_at_rest_and_is_not_counted_as_working(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let mut held = desk.session("Count the total", AgentStatus::NeedsYou);
    let mut trouble = Trouble::new(Cause::Limit(Limit::FiveHour));
    trouble.resets_at = Some(time::now() + TimeDelta::hours(2));
    held.trouble = Some(trouble);
    let works = desk.session("Write the test", AgentStatus::Working);
    desk.hears(vec![told(&held), told(&works)]);
    desk.pass(RESTED);
    let stands = |key, session: &TaskSession| (key, session.title.clone(), false);
    assert_eq!(
        desk.sections(),
        [
            stands(HomeKey::Working, &works),
            stands(HomeKey::Idle, &held)
        ]
    );
    assert_eq!(desk.sentence(), "Nothing needs you. One working.");
    let words = desk.row_words(held.id);
    let is_told = words.starts_with("Count the total|Waiting for the limit, until ");
    assert!(is_told, "{words}");
}

#[gpui_kit::test]
fn a_change_of_a_shared_folder_stands_only_beside_who_made_it(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let changed = DiffStat {
        added: 9,
        removed: 1,
        files: 1,
    };
    let works =
        |desk: &Desk<'_>, title| desk.session(title, AgentStatus::Working).with_diff(changed);
    let alone = works(&desk, "Count the total");
    desk.hears(vec![told(&alone), asked_for(&alone, "Tell me")]);
    let changes = |desk: &mut Desk<'_>| -> Vec<(String, bool)> {
        let sections = desk.sections().into_iter();
        let mut told: Vec<_> = sections.map(|(_, title, own)| (title, own)).collect();
        told.sort();
        told
    };
    let named = |title: &str, own| (title.to_owned(), own);
    assert_eq!(changes(&mut desk), [named("Count the total", true)]);

    let other = works(&desk, "Dark mode");
    desk.hears(vec![
        told(&other),
        asked_for(&other, "Paint it"),
        edited(&other),
    ]);
    assert_eq!(
        changes(&mut desk),
        [named("Count the total", false), named("Dark mode", true)]
    );

    let mut new = works(&desk, "New session");
    new.agent_status = AgentStatus::Idle;
    new.prompt = String::new();
    desk.hears(vec![told(&new)]);
    let of_the_new_one = changes(&mut desk).pop();
    assert_eq!(of_the_new_one, Some(named("New session", false)));
}

#[gpui_kit::test]
fn how_long_a_turn_goes_on_is_told_once(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let mut works = desk.session("Count the total", AgentStatus::Working);
    let began = time::now() - TimeDelta::minutes(3);
    works.turn_started_at = Some(began);
    let reads = ade_words::Told::Reading {
        file: "total.dart".to_owned(),
    };
    works.goes_back_to(reads, began);
    desk.hears(vec![told(&works)]);
    desk.pass(RESTED);
    assert_eq!(
        desk.row_words(works.id),
        "Count the total|Reading total.dart"
    );
}

#[gpui_kit::test]
fn a_change_with_a_step_left_is_ready_and_says_what_is_left(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let mut left = desk.session("Count the total", AgentStatus::Idle);
    left.tasks = vec![SessionTask::new("Round it up")];
    left.diff.files = 1;
    let mut asked = desk.session("What is a trip", AgentStatus::Idle);
    asked.tasks.clone_from(&left.tasks);
    desk.hears(vec![
        told(&left),
        asked_for(&left, "Count the total"),
        edited(&left),
        told(&asked),
        asked_for(&asked, "What is a trip"),
    ]);
    desk.pass(RESTED);
    let stands = |key, session: &TaskSession, own| (key, session.title.clone(), own);
    assert_eq!(
        desk.sections(),
        [
            stands(HomeKey::Review, &left, true),
            stands(HomeKey::Idle, &asked, false),
        ]
    );
    assert_eq!(desk.sentence(), "Nothing needs you. One ready.");
    assert_eq!(desk.row_words(left.id), "Count the total|1 step left");
    let answered = "What is a trip|Answered, 1 step left";
    assert_eq!(desk.row_words(asked.id), answered, "it changed nothing");
    assert!(desk.sees(ids::home_review(left.id)));
}

#[gpui_kit::test]
fn who_changed_a_shared_folder_is_not_guessed_before_the_talk_is_read(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let changed = DiffStat {
        added: 9,
        removed: 1,
        files: 1,
    };
    let ready = |desk: &Desk<'_>, title| {
        desk.session(title, AgentStatus::ReadyForReview)
            .with_diff(changed)
    };
    let (one, other) = (ready(&desk, "Count the total"), ready(&desk, "Dark mode"));
    desk.hears(vec![told(&one)]);
    let owns = |desk: &mut Desk<'_>| -> Vec<bool> {
        let sections = desk.sections().into_iter();
        sections.map(|(_, _, own)| own).collect()
    };
    assert_eq!(owns(&mut desk), [true], "alone in its folder");
    desk.hears(vec![told(&other)]);
    assert_eq!(owns(&mut desk), [false, false]);
    desk.hears(vec![asked_for(&other, "Paint it"), edited(&other)]);
    assert_eq!(owns(&mut desk), [false, true]);
}

#[gpui_kit::test]
fn a_row_of_who_works_tells_the_step_and_what_is_left(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let mut works = desk.session("Uneven splits", AgentStatus::Working);
    works.tasks = ["Weights", "The form", "Tests"]
        .map(SessionTask::new)
        .to_vec();
    works.tasks[0].state = TaskState::Done;
    works.tasks[1].state = TaskState::InProgress;
    works.diff.added = 99;
    works.diff.removed = 10;
    works.diff.files = 2;
    let asks = desk.session("Rename it", AgentStatus::Working);
    desk.hears(vec![told(&works), edited(&works), told(&asks)]);
    desk.pass(RESTED);
    let row = ids::home_card(works.id);
    let words = |desk: &mut Desk<'_>| {
        let row = row.clone();
        desk.cx.update(move |window, _| {
            let drawn = texts(window);
            let own = drawn.iter().filter(|text| text.path().contains(&row));
            let own: Vec<&str> = own.map(|text| text.text()).collect();
            own.join("|")
        })
    };
    let said = words(&mut desk);
    assert!(said.starts_with("Uneven splits|The form"), "{said}");
    assert!(said.contains("1/3"), "a number stands by the lines: {said}");
    assert!(!said.contains("+99"), "{said}");
    assert!(said.contains("now"), "it began just now: {said}");
    let row = ids::session_menu("home", works.id);
    let name = desk.cx.update(|window, _| {
        let row = window.find(row);
        row.label().map(str::to_owned)
    });
    assert_eq!(
        name.as_deref(),
        Some("Uneven splits, working, step 2 of 3, The form, 99 added, 10 removed")
    );
    let many = (0..6).map(|at| SessionTask::new(format!("Round {at}")));
    works.tasks.extend(many);
    desk.hears(vec![told(&works)]);
    let said = words(&mut desk);
    assert!(said.contains("1/9"), "too many to draw: {said}");
}
