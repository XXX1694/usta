use std::collections::BTreeSet;

use crate::common::{sessions, traces};
use ade_core::{
    BusEvent, PermissionDecision, QuestionAnswer, Scene, SessionId, Staged, TraceKind, TracePayload,
    UserReply,
};
use ade_words::{Tongue, here};

const LEFT_IN_ENGLISH: [&str; 12] = [
    "a", "an", "the", "of", "on", "for", "with", "to", "it", "answer", "message", "agent",
];

const ENOUGH: usize = 400;

fn is_cyrillic(text: &str) -> bool {
    text.chars().any(|letter| ('а'..='я').contains(&letter))
}

fn is_said_in_russian(text: &str) -> bool {
    let mut words = text.split(|letter: char| !letter.is_alphanumeric() && letter != '_');
    let mixed = words.any(|word| LEFT_IN_ENGLISH.contains(&word.to_lowercase().as_str()));
    is_cyrillic(text) && !mixed
}

fn asked(events: &[BusEvent]) -> Vec<(SessionId, String, bool)> {
    traces(events)
        .into_iter()
        .filter_map(|event| match &event.payload {
            TracePayload::Permission {
                request_id,
                decision: None,
                ..
            } => Some((event.session_id, request_id.clone(), false)),
            TracePayload::Question {
                request_id,
                answer: None,
                ..
            } => Some((event.session_id, request_id.clone(), true)),
            _ => None,
        })
        .collect()
}

fn reply(card: &(SessionId, String, bool), decision: PermissionDecision) -> UserReply {
    let (session_id, request_id, is_a_question) = card.clone();
    match is_a_question {
        true => UserReply::Question {
            session_id,
            request_id,
            answer: QuestionAnswer::Chosen { index: 0 },
        },
        false => UserReply::Permission {
            session_id,
            request_id,
            decision,
            reason: None,
        },
    }
}

fn played_out(scene: Scene, decision: PermissionDecision) -> Vec<BusEvent> {
    let mut staged: Staged = scene.set();
    let mut events = std::mem::take(&mut staged.events);
    let mut answered = BTreeSet::new();
    if let Some(shown) = staged.shown {
        events.extend(staged.player.prompt(shown, "Go on."));
    }
    for _ in 0..ENOUGH {
        let open = asked(&events)
            .into_iter()
            .find(|card| !answered.contains(&card.1));
        if let Some(played) = staged.player.pause().and_then(|_| staged.player.play()) {
            events.extend(played.events);
        } else if let Some(card) = open {
            answered.insert(card.1.clone());
            events.extend(staged.player.hear(&reply(&card, decision)));
        } else {
            break;
        }
    }
    events
}

fn every_telling() -> Vec<(Scene, Vec<BusEvent>)> {
    let both = [PermissionDecision::AllowOnce, PermissionDecision::Deny];
    Scene::ALL
        .into_iter()
        .flat_map(|scene| both.map(|decision| (scene, played_out(scene, decision))))
        .collect()
}

#[test]
fn every_line_a_scene_puts_on_a_sign_is_in_the_catalogue() {
    let _here = here(Tongue::Russian);
    let mut left = BTreeSet::new();
    for (scene, events) in every_telling() {
        for session in sessions(&events) {
            let said = [session.activity_said(), session.attention_said()];
            let english = said.into_iter().flatten();
            let english = english.filter(|line| !line.is_empty() && !is_said_in_russian(line));
            left.extend(english.map(|line| format!("{}: {line}", scene.name())));
        }
    }
    assert!(left.is_empty(), "{left:#?}");
}

#[test]
fn no_question_of_a_scene_is_told_in_two_tongues() {
    let _here = here(Tongue::Russian);
    for (scene, events) in every_telling() {
        for event in traces(&events) {
            let TracePayload::Question {
                question,
                options,
                about,
                ..
            } = &event.payload
            else {
                continue;
            };
            let all: Vec<&String> = [question].into_iter().chain(options).chain(about).collect();
            let told = all.iter().filter(|text| is_cyrillic(text)).count();
            assert!(
                told == 0 || told == all.len(),
                "{}: {all:#?}",
                scene.name()
            );
        }
    }
}

#[test]
fn what_the_demo_says_after_a_refusal_is_in_the_catalogue() {
    let _here = here(Tongue::Russian);
    let mut staged = Scene::PermissionEdit.set();
    let card = asked(&staged.events).remove(0);
    let events = staged
        .player
        .hear(&reply(&card, PermissionDecision::Deny));
    let said: Vec<String> = traces(&events)
        .into_iter()
        .filter_map(|event| match &event.payload {
            TracePayload::Text { text } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert!(!said.is_empty() && said.iter().all(|text| is_cyrillic(text)), "{said:?}");
}

#[test]
fn what_a_person_refused_is_not_done_afterwards() {
    let changes = [
        Scene::PermissionEdit,
        Scene::PermissionDelete,
        Scene::Guard,
        Scene::GuardServer,
        Scene::GuardText,
        Scene::Plan,
        Scene::Permission,
    ];
    for scene in changes {
        let mut staged = scene.set();
        let shown = staged.shown.unwrap();
        let mut card = asked(&staged.events);
        while card.is_empty() {
            let played = staged.player.play().expect("it asks");
            card = asked(&played.events);
        }
        let card = card.remove(0);
        let before = traces(&staged.events).len();
        let refused = staged.player.hear(&reply(&card, PermissionDecision::Deny));
        let mut after = traces(&refused);
        let mut rest = Vec::new();
        while let Some(played) = staged.player.play() {
            rest.extend(played.events);
        }
        after.extend(traces(&rest));
        let refused_launch = traces(&staged.events)
            .into_iter()
            .take(before)
            .chain(after.iter().cloned())
            .find_map(|event| match &event.payload {
                TracePayload::Permission { request_id, .. } if *request_id == card.1 => {
                    Some(event.parent_id)
                }
                _ => None,
            })
            .flatten();
        let done: Vec<&str> = after
            .iter()
            .filter(|event| event.session_id == shown && event.parent_id == refused_launch)
            .filter(|event| matches!(event.kind, TraceKind::FileEdit | TraceKind::Command))
            .map(|event| event.summary.as_str())
            .collect();
        assert!(done.is_empty(), "{}: {done:?}", scene.name());
    }
}
