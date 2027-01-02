use std::sync::Arc;

use ade_core::{
    AgentStatus, Asked, AskedKind, BusEvent, EventId, PermissionDecision, TextSize, TraceEvent,
    TraceKind, TracePayload,
};
use ade_ui::text_size;
use ade_ui::{Shell, ids};
use ade_words::{Tongue, here};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Bounds, Entity, Pixels, TestAppContext, VisualTestContext, px, size};

use crate::support::keys::{bind, has_focus, press};
use crate::support::pointer::bounds;
use crate::support::wakeups::let_cards_rest;
use crate::support::{feed, frame, open, open_session, project, session, trace};

const LARGE: u16 = 130;
const SMALLEST: (f32, f32) = (880., 684.);
const COMMAND: &str = "npm install \\\n  @tanstack/react-virtual@3.13.12 \\\n  --save-exact \\\n  --no-audit\nnpm test";

struct Desk<'a> {
    shell: Entity<Shell>,
    card: TraceEvent,
    cx: &'a mut VisualTestContext,
}

fn desk(asks_twice: bool, cx: &mut TestAppContext) -> Desk<'_> {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    cx.update(|_, cx| text_size::follow(TextSize::nearest(LARGE), cx));
    let (wide, high) = SMALLEST;
    cx.simulate_resize(size(px(wide), px(high)));
    let harbor = project("harbor_app");
    let waiting = session(&harbor, "Receipts", AgentStatus::NeedsYou);
    let other = session(&harbor, "Totals", AgentStatus::NeedsYou);
    let asks = |of, request: &str| {
        trace(of, TraceKind::Permission, "Bash").with_payload(TracePayload::Permission {
            request_id: request.to_owned(),
            tool: "Bash".to_owned(),
            detail: COMMAND.to_owned(),
            asked: Some(Asked::new(AskedKind::Command, COMMAND)),
            decision: None,
            settled: None,
        })
    };
    let said = (0..12).map(|line| {
        let text = format!("The list is measured once more, step {line}.");
        let said = trace(&waiting, TraceKind::Message, "said");
        BusEvent::Trace(Arc::new(said.with_payload(TracePayload::Text { text })))
    });
    let card = asks(&waiting, "permission-1");
    let mut events = vec![
        BusEvent::Project(Arc::new(harbor.clone())),
        BusEvent::Session(Arc::new(waiting.clone())),
        BusEvent::Session(Arc::new(other.clone())),
    ];
    events.extend(said);
    events.push(BusEvent::Trace(Arc::new(card.clone())));
    if asks_twice {
        events.push(BusEvent::Trace(Arc::new(asks(&other, "permission-2"))));
    }
    feed(&shell, cx, events);
    open_session(&shell, cx, waiting.id);
    let mut desk = Desk { shell, card, cx };
    desk.settles();
    desk
}

impl Desk<'_> {
    fn id(&self) -> EventId {
        self.card.id
    }

    fn settles(&mut self) {
        let_cards_rest(self.cx);
        for _ in 0..6 {
            frame(self.cx);
        }
    }

    fn is_reached(&mut self) {
        let card = ids::permission_card(self.card.id);
        for _ in 0..3 {
            press(self.cx, "cmd-shift-a");
            self.settles();
            if bounds(self.cx, card.clone()).is_some() {
                return;
            }
        }
        panic!("the key never comes to the request");
    }

    fn view(&mut self) -> Bounds<Pixels> {
        bounds(self.cx, ids::SESSION_TIMELINE).unwrap()
    }

    fn part(&mut self, action: &'static str) -> Bounds<Pixels> {
        bounds(self.cx, ids::permission_action(self.card.id, action)).unwrap()
    }

    fn follows(&mut self) -> bool {
        bounds(self.cx, ids::JUMP_TO_LATEST).is_none()
    }

    fn shows(&mut self, action: &'static str) -> bool {
        let (view, part) = (self.view(), self.part(action));
        part.top() >= view.top() && part.bottom() <= view.bottom()
    }
}

#[gpui_kit::test]
fn a_request_taller_than_the_chat_shows_who_asks(cx: &mut TestAppContext) {
    for tongue in Tongue::ALL {
        let _here = here(tongue);
        let mut desk = desk(true, cx);
        desk.is_reached();
        let card = bounds(desk.cx, ids::permission_card(desk.id())).unwrap();
        assert!(
            card.size.height > desk.view().size.height,
            "{tongue:?}: the card fits, nothing is tried here"
        );
        assert!(desk.shows("title"), "{tongue:?}: the title is cut");
    }
    cx.update(|cx| text_size::follow(TextSize::default(), cx));
}

#[gpui_kit::test]
fn the_field_of_a_reply_comes_into_sight_in_a_tall_request(cx: &mut TestAppContext) {
    let mut desk = desk(true, cx);
    desk.is_reached();
    let says = ids::permission_action(desk.id(), "says");
    desk.cx.update(|window, cx| window.click(says, cx));
    desk.settles();
    let field = bounds(desk.cx, ids::permission_reason(desk.id())).unwrap();
    assert!(field.bottom() <= desk.view().bottom());
    gives_the_letters_back(desk.cx);
}

fn gives_the_letters_back(cx: &mut VisualTestContext) {
    cx.update(|_, cx| text_size::follow(TextSize::default(), cx));
}

#[gpui_kit::test]
fn the_chat_follows_its_end_again_once_a_tall_request_is_answered(cx: &mut TestAppContext) {
    let mut desk = desk(false, cx);
    desk.is_reached();
    assert!(desk.shows("title"));
    let mut answered = desk.card.clone();
    if let TracePayload::Permission { decision, .. } = &mut answered.payload {
        *decision = Some(PermissionDecision::AllowOnce);
    }
    feed(
        &desk.shell,
        desk.cx,
        vec![BusEvent::Trace(Arc::new(answered.finished()))],
    );
    desk.settles();
    desk.settles();
    assert!(desk.follows(), "the chat stays behind what comes");
    gives_the_letters_back(desk.cx);
}

#[gpui_kit::test]
fn the_keyboard_never_stands_on_an_answer_out_of_sight(cx: &mut TestAppContext) {
    let mut desk = desk(true, cx);
    desk.is_reached();
    assert!(desk.shows("title"));
    for action in ["whole", "allow", "deny"] {
        press(desk.cx, "tab");
        desk.settles();
        let on = ids::permission_action(desk.id(), action);
        assert!(has_focus(desk.cx, on), "{action}");
        assert!(
            action == "whole" || desk.shows(action),
            "{action} is out of sight"
        );
    }
    for _ in 0..3 {
        press(desk.cx, "shift-tab");
        desk.settles();
    }
    assert!(desk.shows("title"), "the text is read from its head again");
    gives_the_letters_back(desk.cx);
}
