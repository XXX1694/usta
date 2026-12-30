use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, BusSubscription, EventBus, PhoneLink, PhoneNews, TaskSession, TraceKind,
    TracePayload, UserReply, time,
};
use ade_ui::cockpit::ForTheStage;
use ade_ui::{Shell, ids, toasts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, TestAppContext, VisualTestContext, px, size};
use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

use crate::support::wakeups::let_cards_rest;
use crate::support::{
    cockpit, feed, frame, next_reply, open, open_session, project, session, trace,
};

struct Desk<'a> {
    shell: Entity<Shell>,
    session: TaskSession,
    replies: BusSubscription,
    typed: UnboundedReceiver<ForTheStage>,
    cx: &'a mut VisualTestContext,
}

fn desk(cx: &mut TestAppContext, status: AgentStatus) -> Desk<'_> {
    let bus = EventBus::new(64);
    let replies = bus.subscribe();
    let (shell, cx) = open(cx, Some(bus));
    let harbor = project("harbor_app");
    let mut session = session(&harbor, "Uneven splits", status);
    session.heard_at = Some(time::now());
    session.phone.link = PhoneLink::On {
        id: Some("cse_1".to_owned()),
        url: Some("https://claude.ai/code/session_1".to_owned()),
        heard_at: time::now(),
    };
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(session.clone())),
    ];
    feed(&shell, cx, events);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let (ear, typed) = unbounded_channel();
    cockpit(&shell, cx).update(cx, |cockpit, cx| {
        cockpit.stand_in([session.id], ear, cx);
        cockpit.offer_the_phone();
    });
    open_session(&shell, cx, session.id);
    frame(cx);
    let mut desk = Desk {
        shell,
        session,
        replies,
        typed,
        cx,
    };
    desk.clicks(ids::SESSION_PHONE);
    desk
}

impl Desk<'_> {
    fn clicks(&mut self, id: impl Into<ElementId>) {
        let id = id.into();
        self.cx.update(|window, cx| window.click(id, cx));
        frame(self.cx);
    }

    fn becomes(&mut self, change: impl FnOnce(&mut TaskSession)) {
        change(&mut self.session);
        self.session.touch();
        let told = BusEvent::Session(Arc::new(self.session.clone()));
        feed(&self.shell, self.cx, vec![told]);
        frame(self.cx);
    }

    fn act(&mut self) -> (String, bool) {
        self.cx.update(|window, _| {
            let button = window.find(ids::PHONE_ACT);
            let label = button.label().unwrap_or_default().to_owned();
            (label, button.disabled() == Some(true))
        })
    }

    fn shows_the_code(&mut self) -> bool {
        self.cx
            .update(|window, _| window.try_find(ids::PHONE_CODE).is_some())
    }

    fn said(&mut self) -> Vec<String> {
        let shown = self.cx.update(|_, cx| toasts::shown(cx));
        shown.iter().map(|it| it.message().to_string()).collect()
    }
}

#[gpui_kit::test]
fn a_phone_is_disconnected_after_the_turn_and_not_in_it(cx: &mut TestAppContext) {
    let mut desk = desk(cx, AgentStatus::Working);
    let shut = ("Disconnect after this turn".to_owned(), true);
    assert_eq!(desk.act(), shut);
    desk.clicks(ids::PHONE_ACT);
    let id = desk.session.id;
    let phones = cockpit(&desk.shell, desk.cx);
    desk.cx.update(|window, cx| {
        phones.update(cx, |cockpit, cx| {
            cockpit.disconnects_the_phone(id, window, cx);
        });
    });
    assert!(desk.typed.try_recv().is_err(), "nothing is typed");
    assert!(desk.replies.try_recv().is_none(), "nothing is promised");
    assert_eq!(desk.said(), ["Disconnect after this turn"]);
    desk.becomes(|session| session.agent_status = AgentStatus::Idle);
    let open = ("Disconnect in the terminal…".to_owned(), false);
    assert_eq!(desk.act(), open);
}

#[gpui_kit::test]
fn a_phone_sent_away_hides_its_code_and_says_what_is_left_to_press(cx: &mut TestAppContext) {
    let mut desk = desk(cx, AgentStatus::Idle);
    assert!(desk.shows_the_code());
    desk.clicks(ids::PHONE_ACT);
    let ForTheStage::Prompt(_, typed) = desk.typed.try_recv().expect("the command went") else {
        panic!("not a command");
    };
    assert_eq!(typed, "/remote-control");
    assert!(matches!(
        next_reply(&mut desk.replies),
        UserReply::Phone {
            news: PhoneNews::NotWanted,
            ..
        }
    ));
    assert_eq!(desk.said(), ["Press Disconnect there"]);
    desk.becomes(|session| session.phone.wanted = Some(false));
    assert!(!desk.shows_the_code(), "it leads nowhere soon");
    let again = ("Disconnect in the terminal…".to_owned(), false);
    assert_eq!(desk.act(), again);
}

#[gpui_kit::test]
fn disconnect_is_not_promised_over_an_open_question(cx: &mut TestAppContext) {
    let mut desk = desk(cx, AgentStatus::Idle);
    let row = trace(&desk.session, TraceKind::Question, "Which?");
    let card = row.with_payload(TracePayload::Question {
        request_id: "question-1".to_owned(),
        question: "Which?".to_owned(),
        options: vec!["Tea".to_owned(), "Coffee".to_owned()],
        about: Vec::new(),
        several: None,
        answer: None,
        settled: None,
    });
    feed(&desk.shell, desk.cx, vec![BusEvent::Trace(Arc::new(card))]);
    let_cards_rest(desk.cx);
    desk.clicks(ids::PHONE_ACT);
    assert!(desk.typed.try_recv().is_err());
    assert!(desk.replies.try_recv().is_none(), "nobody disconnected it");
    assert_eq!(desk.said(), ["Answer the question first, then disconnect"]);
}
