use ade_core::{
    AgentStatus, BusEvent, Cause, DiffStat, GateStatus, Limit, SessionId, TaskSession, TraceKind,
    TracePayload, Trouble, time,
};
use chrono::TimeDelta;
use gpui_kit::TestAppContext;
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt;

use super::super::{PLACE, entries};
use super::{Desk, RESTED, asks, desk, told};
use crate::cockpit::HomeKey;
use crate::ids;

fn asked_for(session: &TaskSession, words: &str) -> BusEvent {
    let text = TracePayload::Text {
        text: words.to_owned(),
    };
    asks(session, TraceKind::Prompt, text)
}

fn did(session: &TaskSession, kind: TraceKind) -> BusEvent {
    let payload = match kind {
        TraceKind::FileEdit => TracePayload::FileEdit {
            path: "lib/total.dart".to_owned(),
            diff: String::new(),
            added: 99,
            removed: 10,
        },
        _ => TracePayload::Command {
            command: "git commit -m total".to_owned(),
            exit_code: Some(0),
            output: String::new(),
        },
    };
    asks(session, kind, payload)
}

impl Desk<'_> {
    fn sections(&mut self) -> Vec<(HomeKey, String, bool)> {
        let cockpit = self
            .shell
            .read_with(self.cx, |shell, _| shell.cockpit().clone());
        self.cx.update(|_, cx| {
            let entries = entries(&cockpit, cx).into_iter();
            let told = entries.map(|entry| {
                let title = entry.session.title.clone();
                (entry.section, title, entry.has_its_change)
            });
            told.collect()
        })
    }

    fn sentence(&mut self) -> String {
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
    let committed = desk.session("Count the total", AgentStatus::Idle);
    desk.hears(vec![
        told(&committed),
        asked_for(&committed, "Count the total and commit it"),
        did(&committed, TraceKind::FileEdit),
        did(&committed, TraceKind::Command),
    ]);
    desk.pass(RESTED);
    let title = committed.title.clone();
    assert_eq!(desk.sections(), [(HomeKey::Review, title, false)]);
    assert_eq!(desk.sentence(), "Nothing needs you. One ready.");
    assert!(!desk.sees(ids::home_review(committed.id)));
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
    events.push(did(&sessions[0], TraceKind::FileEdit));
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
        did(&works, TraceKind::FileEdit),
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
        did(&other, TraceKind::FileEdit),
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
