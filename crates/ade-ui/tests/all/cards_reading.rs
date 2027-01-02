use std::sync::Arc;

use ade_core::{
    AgentStatus, Asked, AskedKind, BusEvent, BusSubscription, EventBus, EventId, TraceKind,
    TracePayload,
};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, FocusHandle, TestAppContext, VisualTestContext, px, size};

use crate::support::keys::{bind, has_focus, press};
use crate::support::pointer::bounds;
use crate::support::wakeups::let_cards_rest;
use crate::support::{feed, frame, open, open_session, project, session, trace};

const SMALLEST: (f32, f32) = (880., 684.);
const ROOMY: (f32, f32) = (1_440., 1_000.);
const ANSWERS: [&str; 2] = ["allow", "deny"];
const STOPS_TO_THE_TEXT: usize = 8;

struct Desk<'a> {
    _shell: Entity<Shell>,
    replies: BusSubscription,
    card: EventId,
    cx: &'a mut VisualTestContext,
}

fn desk<'a>(command: &str, (wide, high): (f32, f32), cx: &'a mut TestAppContext) -> Desk<'a> {
    let bus = EventBus::new(256);
    let replies = bus.subscribe();
    let (shell, cx) = open(cx, Some(bus));
    bind(&shell, cx);
    cx.simulate_resize(size(px(wide), px(high)));
    let harbor = project("harbor_app");
    let waiting = session(&harbor, "Receipts", AgentStatus::NeedsYou);
    let card =
        trace(&waiting, TraceKind::Permission, "Bash").with_payload(TracePayload::Permission {
            request_id: "permission-1".to_owned(),
            tool: "Bash".to_owned(),
            detail: command.to_owned(),
            asked: Some(Asked::new(AskedKind::Command, command)),
            decision: None,
            settled: None,
        });
    let id = card.id;
    let events = vec![
        BusEvent::Project(Arc::new(harbor)),
        BusEvent::Session(Arc::new(waiting.clone())),
        BusEvent::Trace(Arc::new(card)),
    ];
    feed(&shell, cx, events);
    open_session(&shell, cx, waiting.id);
    let_cards_rest(cx);
    Desk {
        _shell: shell,
        replies,
        card: id,
        cx,
    }
}

fn lines(first: &str, count: usize) -> String {
    let rest = (1..count).map(|line| format!("echo step {line}"));
    let all: Vec<String> = [first.to_owned()].into_iter().chain(rest).collect();
    all.join("\n")
}

impl Desk<'_> {
    fn keyboard(&mut self) -> Option<FocusHandle> {
        self.cx.update(|window, cx| window.focused(cx))
    }

    fn is_on(&mut self, action: &'static str) -> bool {
        has_focus(self.cx, ids::permission_action(self.card, action))
    }

    fn is_cut(&mut self) -> bool {
        bounds(self.cx, ids::permission_action(self.card, "whole")).is_some()
    }

    fn reads(&mut self) -> Option<FocusHandle> {
        press(self.cx, "cmd-shift-a");
        let_cards_rest(self.cx);
        assert!(self.is_cut(), "the text is longer than its place");
        for _ in 0..STOPS_TO_THE_TEXT {
            if !ANSWERS.into_iter().any(|answer| self.is_on(answer)) && !self.is_on("whole") {
                return self.keyboard();
            }
            press(self.cx, "shift-tab");
        }
        panic!("the keyboard never comes to the text");
    }

    fn unfolds(&mut self) {
        let whole = ids::permission_action(self.card, "whole");
        self.cx.update(|window, cx| window.click(whole, cx));
        self.settles();
    }

    fn grows(&mut self) {
        let (wide, high) = ROOMY;
        self.cx.simulate_resize(size(px(wide), px(high)));
        self.settles();
        assert!(!self.is_cut(), "the whole text has come to fit");
    }

    fn settles(&mut self) {
        for _ in 0..4 {
            frame(self.cx);
        }
        let_cards_rest(self.cx);
    }

    fn answers_nothing_to_a_space(&mut self, read: &Option<FocusHandle>) {
        for answer in ANSWERS {
            assert!(!self.is_on(answer), "the keyboard went to {answer}");
        }
        assert_eq!(&self.keyboard(), read, "the keyboard left the text");
        press(self.cx, "space");
        assert!(self.replies.try_recv().is_none(), "a space gave an answer");
    }
}

#[gpui_kit::test]
fn a_text_that_is_unfolded_keeps_the_keyboard(cx: &mut TestAppContext) {
    let mut desk = desk(&lines("npm install left-pad", 40), ROOMY, cx);
    let read = desk.reads();
    desk.unfolds();
    desk.answers_nothing_to_a_space(&read);
}

#[gpui_kit::test]
fn a_text_that_comes_to_fit_keeps_the_keyboard(cx: &mut TestAppContext) {
    let mut desk = desk(&lines("npm install left-pad", 12), SMALLEST, cx);
    let read = desk.reads();
    desk.grows();
    desk.answers_nothing_to_a_space(&read);
}

#[gpui_kit::test]
fn what_cannot_be_undone_keeps_the_keyboard_in_its_text_too(cx: &mut TestAppContext) {
    let mut desk = desk(&lines("rm -rf fixtures/old", 40), ROOMY, cx);
    let read = desk.reads();
    desk.unfolds();
    desk.answers_nothing_to_a_space(&read);
}

#[gpui_kit::test]
fn tab_leaves_an_unfolded_text_by_the_way_it_is_read(cx: &mut TestAppContext) {
    let mut desk = desk(&lines("npm install left-pad", 40), ROOMY, cx);
    desk.reads();
    desk.unfolds();
    press(desk.cx, "tab");
    assert!(desk.is_on("whole"));
    press(desk.cx, "tab");
    assert!(desk.is_on("allow"));
}
