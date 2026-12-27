use std::sync::Arc;

use crate::support::keys::{bind, has_focus, press};
use crate::support::wakeups::let_cards_rest;
use crate::support::{feed, frame, next_reply, open, project, session, trace};
use ade_core::{
    AgentStatus, BusEvent, BusSubscription, EventBus, EventId, Picks, QuestionAnswer, TaskSession,
    TraceEvent, TraceKind, TracePayload, UserReply,
};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

const CHECKS: [&str; 3] = ["Lint", "Tests", "Docs"];

struct Desk {
    shell: Entity<Shell>,
    replies: BusSubscription,
    waiting: TaskSession,
    card: EventId,
}

fn question(of: &TaskSession, answer: Option<QuestionAnswer>) -> TraceEvent {
    trace(of, TraceKind::Question, "Which checks?").with_payload(TracePayload::Question {
        request_id: "question-1".to_owned(),
        question: "Which checks?".to_owned(),
        options: CHECKS.map(str::to_owned).to_vec(),
        about: Vec::new(),
        many: true,
        answer,
        settled: None,
    })
}

fn asked(cx: &mut TestAppContext) -> (Desk, &mut VisualTestContext) {
    let bus = EventBus::new(256);
    let replies = bus.subscribe();
    let (shell, cx) = open(cx, Some(bus));
    bind(&shell, cx);
    let harbor = project("harbor_app");
    let mut waiting = session(&harbor, "Biometric unlock", AgentStatus::NeedsYou);
    waiting.attention = Some("Asks something".to_owned());
    let card = question(&waiting, None);
    let desk = Desk {
        shell,
        replies,
        waiting: waiting.clone(),
        card: card.id,
    };
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(waiting)),
        BusEvent::Trace(Arc::new(card)),
    ];
    feed(&desk.shell, cx, events);
    cx.simulate_resize(size(px(1440.), px(900.)));
    press(cx, "cmd-shift-a");
    let_cards_rest(cx);
    (desk, cx)
}

fn picked(desk: &Desk, cx: &mut VisualTestContext) -> Vec<usize> {
    let picks = desk
        .shell
        .read_with(cx, |shell, cx| shell.session().read(cx).picks(desk.card));
    picks.expect("the card takes several").indices().collect()
}

fn is_marked(desk: &Desk, option: usize, cx: &mut VisualTestContext) -> bool {
    let id = ids::question_option(desk.card, option);
    cx.update(|window, _| window.find(id).selected() == Some(true))
}

fn may_be_sent(desk: &Desk, cx: &mut VisualTestContext) -> bool {
    let id = ids::question_action(desk.card, "reply");
    cx.update(|window, _| window.find(id).disabled() != Some(true))
}

fn several(places: &[usize]) -> QuestionAnswer {
    let picks: Picks = places.iter().copied().collect();
    QuestionAnswer::Several { picks }
}

#[gpui_kit::test]
fn several_answers_are_chosen_one_by_one_and_sent_together(cx: &mut TestAppContext) {
    let (mut desk, cx) = asked(cx);
    assert!(!may_be_sent(&desk, cx), "nothing is chosen yet");

    cx.update(|window, cx| window.click(ids::question_option(desk.card, 0), cx));
    frame(cx);
    assert_eq!(picked(&desk, cx), [0]);
    assert!(is_marked(&desk, 0, cx) && !is_marked(&desk, 2, cx));
    assert!(desk.replies.try_recv().is_none(), "one click sends nothing");

    cx.update(|window, cx| window.click(ids::question_option(desk.card, 2), cx));
    cx.update(|window, cx| window.click(ids::question_option(desk.card, 1), cx));
    cx.update(|window, cx| window.click(ids::question_option(desk.card, 1), cx));
    frame(cx);
    assert_eq!(picked(&desk, cx), [0, 2], "a second click takes it back");
    assert!(desk.replies.try_recv().is_none());

    assert!(may_be_sent(&desk, cx));
    cx.update(|window, cx| window.click(ids::question_action(desk.card, "reply"), cx));
    assert_eq!(
        next_reply(&mut desk.replies),
        UserReply::Question {
            session_id: desk.waiting.id,
            request_id: "question-1".to_owned(),
            answer: several(&[0, 2]),
        }
    );

    cx.update(|window, cx| window.click(ids::question_option(desk.card, 1), cx));
    cx.update(|window, cx| window.click(ids::question_action(desk.card, "reply"), cx));
    assert!(desk.replies.try_recv().is_none(), "it is answered once");
}

#[gpui_kit::test]
fn a_reply_with_nothing_chosen_sends_nothing(cx: &mut TestAppContext) {
    let (mut desk, cx) = asked(cx);

    cx.update(|window, cx| window.click(ids::question_action(desk.card, "reply"), cx));

    assert!(desk.replies.try_recv().is_none());
    assert_eq!(picked(&desk, cx), [0usize; 0]);
}

#[gpui_kit::test]
fn the_keyboard_alone_chooses_several_and_sends_them(cx: &mut TestAppContext) {
    let (mut desk, cx) = asked(cx);
    assert!(has_focus(cx, ids::question_option(desk.card, 0)));

    press(cx, "2");
    assert_eq!(picked(&desk, cx), [1]);
    assert!(desk.replies.try_recv().is_none(), "a number only chooses");
    press(cx, "enter");
    assert_eq!(
        picked(&desk, cx),
        [0, 1],
        "Enter takes the option it stands on"
    );
    press(cx, "down");
    press(cx, "down");
    press(cx, "space");
    press(cx, "2");
    assert_eq!(picked(&desk, cx), [0, 2]);
    assert!(desk.replies.try_recv().is_none());

    press(cx, "tab");
    assert!(has_focus(cx, ids::question_action(desk.card, "reply")));
    press(cx, "enter");

    assert!(matches!(
        next_reply(&mut desk.replies),
        UserReply::Question { answer, .. } if answer == several(&[0, 2])
    ));
}
