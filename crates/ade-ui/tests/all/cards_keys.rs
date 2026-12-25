use std::sync::Arc;

use crate::support::agent::written;
use crate::support::keys::{bind, has_focus, press};
use crate::support::pointer::bounds;
use crate::support::wakeups::{let_cards_rest, pass};
use crate::support::{feed, frame, next_reply, open, open_session, project, session, trace};
use ade_core::{
    AgentStatus, BusEvent, BusSubscription, EventBus, EventId, PermissionDecision, QuestionAnswer,
    TaskSession, TraceEvent, TraceKind, TracePayload, UserReply,
};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, ScrollDelta, TestAppContext, VisualTestContext, point, px, size};

const ARRIVED: usize = 40;

struct Desk {
    shell: Entity<Shell>,
    replies: BusSubscription,
    waiting: TaskSession,
}

fn desk(
    before: usize,
    cards: impl FnOnce(&TaskSession) -> Vec<TraceEvent>,
    cx: &mut TestAppContext,
) -> (Desk, &mut VisualTestContext) {
    let bus = EventBus::new(256);
    let replies = bus.subscribe();
    let (shell, cx) = open(cx, Some(bus));
    bind(&shell, cx);
    let harbor = project("harbor_app");
    let mut waiting = session(&harbor, "Biometric unlock", AgentStatus::NeedsYou);
    waiting.attention = Some("Asks something".to_owned());
    let mut events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(waiting.clone())),
    ];
    let notes =
        (0..before).map(|at| trace(&waiting, TraceKind::Message, &format!("note {at}")).finished());
    events.extend(
        notes
            .chain(cards(&waiting))
            .map(|event| BusEvent::Trace(Arc::new(event))),
    );
    feed(&shell, cx, events);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let desk = Desk {
        shell,
        replies,
        waiting,
    };
    (desk, cx)
}

fn permission(of: &TaskSession, request: &str) -> TraceEvent {
    trace(of, TraceKind::Permission, "Bash").with_payload(TracePayload::Permission {
        request_id: request.to_owned(),
        tool: "Bash".to_owned(),
        detail: "rm -r build".to_owned(),
        asked: None,
        decision: None,
    })
}

fn question(of: &TaskSession, options: &[&str]) -> TraceEvent {
    trace(of, TraceKind::Question, "Which one?").with_payload(TracePayload::Question {
        request_id: "question-1".to_owned(),
        question: "Which one?".to_owned(),
        options: options.iter().map(|&option| option.to_owned()).collect(),
        answer: None,
        about: Vec::new(),
    })
}

fn asked(cx: &mut TestAppContext) -> (Desk, EventId, &mut VisualTestContext) {
    let mut id = None;
    let (desk, cx) = desk(
        0,
        |of| {
            let card = question(of, &["One", "Two", "Three"]);
            id = Some(card.id);
            vec![card]
        },
        cx,
    );
    (desk, id.unwrap(), cx)
}

fn choice(desk: &Desk, card: EventId, cx: &mut VisualTestContext) -> Option<usize> {
    desk.shell
        .read_with(cx, |shell, cx| shell.session().read(cx).choice(card))
}

fn scroll_up(by: f32, cx: &mut VisualTestContext) {
    cx.update(|window, cx| {
        let delta = ScrollDelta::Pixels(point(px(0.), px(by)));
        window.scroll(ids::SESSION_TIMELINE, delta, cx);
    });
    frame(cx);
    frame(cx);
}

#[gpui_kit::test]
fn the_key_for_what_waits_brings_the_card_into_view(cx: &mut TestAppContext) {
    let mut id = None;
    let (_, cx) = desk(
        80,
        |of| {
            let card = permission(of, "permission-1");
            id = Some(card.id);
            vec![card]
        },
        cx,
    );
    let id = id.unwrap();
    press(cx, "cmd-shift-a");
    assert!(bounds(cx, ids::permission_card(id)).is_some());
    scroll_up(1_500., cx);
    assert!(bounds(cx, ids::permission_card(id)).is_none());

    press(cx, "cmd-shift-a");
    frame(cx);

    let card = bounds(cx, ids::permission_card(id)).expect("the card is in view again");
    let feed = bounds(cx, ids::SESSION_TIMELINE).unwrap();
    assert!(card.top() >= feed.top() && card.bottom() <= feed.bottom());
    press(cx, "tab");
    assert!(has_focus(cx, ids::permission_card(id)));
}

#[gpui_kit::test]
fn whoever_goes_to_another_card_while_one_folds_stays_there(cx: &mut TestAppContext) {
    let mut both = Vec::new();
    let (desk, cx) = desk(
        0,
        |of| {
            both.extend(["permission-1", "permission-2"].map(|id| permission(of, id)));
            let between = (0..80).map(|_| trace(of, TraceKind::Message, "note").finished());
            let first = [both[0].clone()].into_iter();
            first.chain(between).chain([both[1].clone()]).collect()
        },
        cx,
    );
    open_session(&desk.shell, cx, desk.waiting.id);
    let_cards_rest(cx);
    let far = ids::permission_card(both[0].id);
    assert!(bounds(cx, far.clone()).is_none());
    let mut last = both[1].clone();
    if let TracePayload::Permission { decision, .. } = &mut last.payload {
        *decision = Some(PermissionDecision::AllowOnce);
    }
    let answered = BusEvent::Trace(Arc::new(last.finished()));
    feed(&desk.shell, cx, vec![answered]);
    pass(4, cx);
    press(cx, "cmd-shift-a");
    pass(4, cx);
    assert!(bounds(cx, far.clone()).is_some(), "the key leads there");
    pass(ARRIVED * 4, cx);
    assert!(bounds(cx, far).is_some(), "and nobody is brought back");
}

#[gpui_kit::test]
fn the_counter_goes_to_the_card_as_its_key_does(cx: &mut TestAppContext) {
    let (_, id, cx) = asked(cx);
    cx.update(|window, cx| window.click(ids::SIDEBAR_SETTINGS, cx));
    frame(cx);
    cx.update(|window, cx| window.click(ids::TITLE_WAITING, cx));
    frame(cx);
    frame(cx);
    assert!(has_focus(cx, ids::question_option(id, 0)));
}

#[gpui_kit::test]
fn a_question_is_answered_by_the_number_of_an_option(cx: &mut TestAppContext) {
    let (mut desk, id, cx) = asked(cx);
    press(cx, "cmd-shift-a");
    let_cards_rest(cx);
    press(cx, "2");
    assert_eq!(choice(&desk, id, cx), Some(1));
    assert!(has_focus(cx, ids::question_option(id, 1)));
    press(cx, "9");
    assert_eq!(choice(&desk, id, cx), Some(1), "there is no ninth option");
    assert!(desk.replies.try_recv().is_none());

    press(cx, "enter");

    assert_eq!(
        next_reply(&mut desk.replies),
        UserReply::Question {
            session_id: desk.waiting.id,
            request_id: "question-1".to_owned(),
            answer: QuestionAnswer::Chosen { index: 1 },
        }
    );
    assert!(desk.replies.try_recv().is_none());
}

#[gpui_kit::test]
fn arrows_walk_the_options_and_tab_leaves_them_as_one_stop(cx: &mut TestAppContext) {
    let (desk, id, cx) = asked(cx);
    press(cx, "cmd-shift-a");
    assert!(has_focus(cx, ids::question_option(id, 0)));
    assert_eq!(
        choice(&desk, id, cx),
        None,
        "reaching the card chooses nothing"
    );
    press(cx, "down");
    assert_eq!(choice(&desk, id, cx), Some(1));
    press(cx, "down");
    press(cx, "down");
    assert_eq!(choice(&desk, id, cx), Some(0), "the list goes round");
    press(cx, "up");
    assert_eq!(choice(&desk, id, cx), Some(2));
    assert!(has_focus(cx, ids::question_option(id, 2)));

    press(cx, "tab");
    assert!(has_focus(cx, ids::question_action(id, "skip")));
    press(cx, "shift-tab");
    assert!(has_focus(cx, ids::question_option(id, 2)));
}

#[gpui_kit::test]
fn enter_chooses_first_and_sends_only_what_is_chosen(cx: &mut TestAppContext) {
    let (mut desk, id, cx) = asked(cx);
    press(cx, "cmd-shift-a");
    let_cards_rest(cx);
    press(cx, "enter");
    assert_eq!(choice(&desk, id, cx), Some(0));
    assert!(desk.replies.try_recv().is_none());
    press(cx, "enter");
    assert!(matches!(
        next_reply(&mut desk.replies),
        UserReply::Question {
            answer: QuestionAnswer::Chosen { index: 0 },
            ..
        }
    ));
}

#[gpui_kit::test]
fn a_note_can_be_written_while_a_question_waits_and_one_click_answers_it(cx: &mut TestAppContext) {
    let (mut desk, id, cx) = asked(cx);
    press(cx, "cmd-shift-a");
    press(cx, "cmd-l");
    cx.update(|window, cx| window.input("a note ", cx));
    pass(ARRIVED, cx);
    assert!(desk.replies.try_recv().is_none());

    cx.update(|window, cx| window.click(ids::question_option(id, 1), cx));
    assert!(matches!(
        next_reply(&mut desk.replies),
        UserReply::Question {
            answer: QuestionAnswer::Chosen { index: 1 },
            ..
        }
    ));
    cx.update(|window, cx| {
        window.click(ids::question_option(id, 2), cx);
        window.input("for later", cx);
    });
    assert!(
        desk.replies.try_recv().is_none(),
        "a question is answered once"
    );
    assert_eq!(choice(&desk, id, cx), Some(1));
    assert_eq!(written(&desk.shell, cx), "a note for later");
}

#[gpui_kit::test]
fn typing_after_an_answer_from_the_keyboard_lands_in_the_message_box(cx: &mut TestAppContext) {
    let mut card = None;
    let (mut desk, cx) = desk(
        0,
        |of| {
            let request = permission(of, "permission-1");
            card = Some(request.clone());
            vec![request]
        },
        cx,
    );
    let mut card = card.unwrap();
    press(cx, "cmd-shift-a");
    let_cards_rest(cx);
    for _ in 0..8 {
        if has_focus(cx, ids::permission_action(card.id, "allow")) {
            break;
        }
        press(cx, "tab");
    }
    press(cx, "enter");
    assert!(matches!(
        next_reply(&mut desk.replies),
        UserReply::Permission {
            decision: PermissionDecision::AllowOnce,
            ..
        }
    ));
    cx.update(|window, cx| window.input("next ", cx));
    if let TracePayload::Permission { decision, .. } = &mut card.payload {
        *decision = Some(PermissionDecision::AllowOnce);
    }
    feed(&desk.shell, cx, vec![BusEvent::Trace(Arc::new(card))]);
    cx.update(|window, cx| window.input("thing", cx));
    assert_eq!(written(&desk.shell, cx), "next thing");
}

#[gpui_kit::test]
fn a_card_answered_elsewhere_gives_the_keyboard_back(cx: &mut TestAppContext) {
    let mut card = None;
    let (desk, cx) = desk(
        0,
        |of| {
            let request = permission(of, "permission-1");
            card = Some(request.clone());
            vec![request]
        },
        cx,
    );
    let mut card = card.unwrap();
    press(cx, "cmd-shift-a");
    if let TracePayload::Permission { decision, .. } = &mut card.payload {
        *decision = Some(PermissionDecision::Cancelled);
    }
    feed(&desk.shell, cx, vec![BusEvent::Trace(Arc::new(card))]);
    frame(cx);
    cx.update(|window, cx| window.input("go on", cx));
    assert_eq!(written(&desk.shell, cx), "go on");
}

#[gpui_kit::test]
fn the_key_walks_through_the_cards_that_wait_in_one_session(cx: &mut TestAppContext) {
    let mut found = Vec::new();
    let (_, cx) = desk(
        0,
        |of| {
            let cards: Vec<_> = (0..2)
                .map(|at| permission(of, &format!("permission-{at}")))
                .collect();
            found.extend(cards.iter().map(|card| card.id));
            cards
        },
        cx,
    );
    let on = |cx: &mut VisualTestContext| {
        frame(cx);
        [0, 1].map(|at| has_focus(cx, ids::permission_card(found[at])))
    };
    press(cx, "cmd-shift-a");
    assert_eq!(on(cx), [false, true]);
    press(cx, "cmd-shift-a");
    assert_eq!(on(cx), [true, false]);
}
