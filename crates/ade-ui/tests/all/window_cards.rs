use std::sync::Arc;

use ade_core::{
    BusEvent, EventBus, PermissionDecision, QuestionAnswer, TraceEvent, TraceKind, TracePayload,
    UserReply,
};
use ade_ui::ids;
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt;

use crate::support::wakeups::let_cards_rest;
use crate::support::{
    asked_with_a_rule, feed, frame, next_reply, open, open_session, trace, world,
};

const REQUEST: &str = "Bash:flutter pub add local_auth";

fn permission(request: TraceEvent, decision: Option<PermissionDecision>) -> TraceEvent {
    request.with_payload(TracePayload::Permission {
        request_id: REQUEST.to_owned(),
        tool: "Bash".to_owned(),
        detail: "flutter pub add local_auth".to_owned(),
        asked: Some(asked_with_a_rule("flutter pub add local_auth")),
        decision,
        settled: None,
    })
}

#[gpui_kit::test]
fn a_permission_card_sends_the_decision_the_user_clicked(cx: &mut TestAppContext) {
    let bus = EventBus::new(64);
    let mut subscription = bus.subscribe();
    let (shell, cx) = open(cx, Some(bus));
    let (_, running, _, mut events) = world();
    let request = permission(trace(&running, TraceKind::Permission, "Bash"), None);
    let card = request.id;
    events.push(BusEvent::Trace(Arc::new(request.clone())));
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let_cards_rest(cx);

    cx.update(|window, cx| {
        assert!(window.find(ids::permission_card(card)).visible());
        window.click(ids::permission_action(card, "deny"), cx);
    });
    assert_eq!(
        next_reply(&mut subscription),
        UserReply::Permission {
            session_id: running.id,
            request_id: REQUEST.to_owned(),
            decision: PermissionDecision::Deny,
            reason: None,
        }
    );

    let decided = permission(request, Some(PermissionDecision::Deny)).finished();
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(decided))]);
    cx.update(|window, _| {
        assert!(window.find(ids::permission_card(card)).visible());
        assert!(
            window
                .try_find(ids::permission_action(card, "deny"))
                .is_none()
        );
    });
}

#[gpui_kit::test]
fn a_permission_card_takes_one_decision_only(cx: &mut TestAppContext) {
    let bus = EventBus::new(64);
    let mut subscription = bus.subscribe();
    let (shell, cx) = open(cx, Some(bus));
    let (_, running, _, mut events) = world();
    let request = permission(trace(&running, TraceKind::Permission, "Bash"), None);
    let card = request.id;
    events.push(BusEvent::Trace(Arc::new(request)));
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let_cards_rest(cx);

    cx.update(|window, cx| window.click(ids::permission_action(card, "deny"), cx));
    frame(cx);
    assert!(matches!(
        next_reply(&mut subscription),
        UserReply::Permission {
            decision: PermissionDecision::Deny,
            ..
        }
    ));
    shell.read_with(cx, |shell, cx| {
        assert!(shell.session().read(cx).has_replied(card));
    });

    cx.update(|window, cx| {
        for action in ["allow", "always", "deny"] {
            let button = window.find(ids::permission_action(card, action));
            assert_eq!(button.disabled(), Some(true));
            window.click(ids::permission_action(card, action), cx);
        }
    });
    assert!(subscription.try_recv().is_none());
}

#[gpui_kit::test]
fn a_card_without_a_bus_stays_answerable(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, _, mut events) = world();
    let request = permission(trace(&running, TraceKind::Permission, "Bash"), None);
    let card = request.id;
    events.push(BusEvent::Trace(Arc::new(request)));
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let_cards_rest(cx);

    cx.update(|window, cx| window.click(ids::permission_action(card, "allow"), cx));
    frame(cx);
    shell.read_with(cx, |shell, cx| {
        assert!(!shell.session().read(cx).has_replied(card));
    });
    cx.update(|window, _| {
        let allow = window.find(ids::permission_action(card, "allow"));
        assert_ne!(allow.disabled(), Some(true));
    });
}

#[gpui_kit::test]
fn one_click_on_an_option_answers_a_question_and_only_once(cx: &mut TestAppContext) {
    let bus = EventBus::new(64);
    let mut subscription = bus.subscribe();
    let (shell, cx) = open(cx, Some(bus));
    let (_, running, _, mut events) = world();
    let question = trace(&running, TraceKind::Question, "No biometrics enrolled").with_payload(
        TracePayload::Question {
            request_id: "question:enrolment".to_owned(),
            question: "What should happen with no biometrics enrolled?".to_owned(),
            options: vec![
                "Hide the button".to_owned(),
                "Explain how to enrol".to_owned(),
            ],
            several: None,
            answer: None,
            about: Vec::new(),
            settled: None,
        },
    );
    let card = question.id;
    events.push(BusEvent::Trace(Arc::new(question)));
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let_cards_rest(cx);

    assert!(subscription.try_recv().is_none());
    cx.update(|window, cx| {
        assert!(
            window
                .try_find(ids::question_action(card, "continue"))
                .is_none()
        );
        window.click(ids::question_option(card, 1), cx);
    });
    frame(cx);
    shell.read_with(cx, |shell, cx| {
        assert_eq!(shell.session().read(cx).choice(card), Some(1));
    });
    assert_eq!(
        next_reply(&mut subscription),
        UserReply::Question {
            session_id: running.id,
            request_id: "question:enrolment".to_owned(),
            answer: QuestionAnswer::Chosen { index: 1 },
        }
    );

    cx.update(|window, cx| {
        let skip = window.find(ids::question_action(card, "skip"));
        assert_eq!(skip.disabled(), Some(true));
        window.click(ids::question_action(card, "skip"), cx);
        window.click(ids::question_option(card, 0), cx);
    });
    assert!(subscription.try_recv().is_none());
}

#[gpui_kit::test]
fn skipping_a_question_sends_a_skip(cx: &mut TestAppContext) {
    let bus = EventBus::new(64);
    let mut subscription = bus.subscribe();
    let (shell, cx) = open(cx, Some(bus));
    let (_, running, _, mut events) = world();
    let question =
        trace(&running, TraceKind::Question, "Pick a store").with_payload(TracePayload::Question {
            request_id: "question:store".to_owned(),
            question: "Which store should hold the token?".to_owned(),
            options: vec!["Keychain".to_owned(), "Encrypted file".to_owned()],
            several: None,
            answer: None,
            about: Vec::new(),
            settled: None,
        });
    let card = question.id;
    events.push(BusEvent::Trace(Arc::new(question)));
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let_cards_rest(cx);

    cx.update(|window, cx| window.click(ids::question_action(card, "skip"), cx));
    assert_eq!(
        next_reply(&mut subscription),
        UserReply::Question {
            session_id: running.id,
            request_id: "question:store".to_owned(),
            answer: QuestionAnswer::Skipped,
        }
    );
}

#[gpui_kit::test]
fn a_card_of_a_subagent_shows_what_it_was_sent_to_do(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, _, mut events) = world();
    let launch = trace(&running, TraceKind::Subagent, "Add the sub function");
    let mut theirs =
        permission(trace(&running, TraceKind::Permission, "Bash"), None).with_parent(launch.id);
    theirs.agent = "general-purpose".to_owned();
    let own = permission(trace(&running, TraceKind::Permission, "Bash"), None);
    let (card, main) = (theirs.id, own.id);
    for event in [launch, own, theirs] {
        events.push(BusEvent::Trace(Arc::new(event)));
    }
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let_cards_rest(cx);
    cx.update(|window, _| {
        assert!(window.find(ids::permission_action(card, "task")).visible());
        let of_main = ids::permission_action(main, "task");
        assert!(window.try_find(of_main).is_none());
    });
}
