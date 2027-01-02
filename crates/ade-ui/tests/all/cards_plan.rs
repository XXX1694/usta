use std::sync::Arc;

use ade_core::{
    AgentStatus, Asked, AskedKind, BusEvent, BusSubscription, EventBus, EventId,
    PermissionDecision, TraceKind, TracePayload, UserReply,
};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Modifiers, TestAppContext, VisualTestContext, point, px, size};

use crate::support::keys::{bind, has_focus, press};
use crate::support::pointer::{bounds, click_on};
use crate::support::wakeups::let_cards_rest;
use crate::support::{feed, frame, next_reply, open, open_session, project, session, trace};

const PLAN: &str = "Before the steps\n\n1. Read the queue\n2. Write the draft\n   - small\n3. Check\n\nAfter the steps";

struct Desk<'a> {
    replies: BusSubscription,
    card: EventId,
    cx: &'a mut VisualTestContext,
}

fn desk<'a>(plan: &str, cx: &'a mut TestAppContext) -> Desk<'a> {
    let bus = EventBus::new(256);
    let replies = bus.subscribe();
    let (shell, cx) = open(cx, Some(bus));
    bind(&shell, cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let harbor = project("harbor_app");
    let mut waiting = session(&harbor, "Receipts", AgentStatus::NeedsYou);
    waiting.attention = Some("Plan ready".to_owned());
    let card = trace(&waiting, TraceKind::Permission, "ExitPlanMode");
    let card = card.with_payload(TracePayload::Permission {
        request_id: "plan-1".to_owned(),
        tool: "ExitPlanMode".to_owned(),
        detail: "Receipts".to_owned(),
        asked: Some(Asked::new(AskedKind::Plan, plan)),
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
        replies,
        card: id,
        cx,
    }
}

impl Desk<'_> {
    fn has_a_note(&mut self, step: usize) -> bool {
        bounds(self.cx, ids::plan_note(self.card, step)).is_some()
    }

    fn writes(&mut self, words: &str) {
        self.cx.update(|window, cx| window.input(words, cx));
        let_cards_rest(self.cx);
    }

    fn click(&mut self, action: &'static str) {
        let button = bounds(self.cx, ids::permission_action(self.card, action)).unwrap();
        click_on(self.cx, button.center());
    }

    fn refused_with(&mut self) -> String {
        let UserReply::Permission {
            decision, reason, ..
        } = next_reply(&mut self.replies)
        else {
            panic!("a decision");
        };
        assert_eq!(decision, PermissionDecision::Deny);
        reason.unwrap_or_default()
    }
}

#[gpui_kit::test]
fn a_number_opens_a_note_under_its_step_and_enter_sends_it(cx: &mut TestAppContext) {
    let mut desk = desk(PLAN, cx);
    press(desk.cx, "cmd-shift-a");
    press(desk.cx, "9");
    assert!((0..3).all(|step| !desk.has_a_note(step)), "no ninth step");
    press(desk.cx, "2");
    frame(desk.cx);
    assert!(desk.has_a_note(1), "under the second step");
    press(desk.cx, "3");
    frame(desk.cx);
    assert!(!desk.has_a_note(2), "a number inside a note is a number");
    desk.writes(" things in order");
    assert!(desk.replies.try_recv().is_none());
    press(desk.cx, "enter");
    assert_eq!(desk.refused_with(), "Step 2: 3 things in order");
}

#[gpui_kit::test]
fn shift_enter_begins_a_line_in_a_note_and_sends_nothing(cx: &mut TestAppContext) {
    let mut desk = desk(PLAN, cx);
    press(desk.cx, "cmd-shift-a");
    press(desk.cx, "2");
    frame(desk.cx);
    desk.writes("keep it small");
    press(desk.cx, "shift-enter");
    let_cards_rest(desk.cx);
    assert!(desk.replies.try_recv().is_none(), "it is not finished");
    desk.writes("and ask first");
    press(desk.cx, "enter");
    let told = "Step 2: keep it small\nand ask first";
    assert_eq!(desk.refused_with(), told);
}

#[gpui_kit::test]
fn notes_go_with_the_reply_as_one_text(cx: &mut TestAppContext) {
    let mut desk = desk(PLAN, cx);
    for (key, words) in [("3", "with a real file"), ("1", "all of it")] {
        press(desk.cx, "cmd-shift-a");
        press(desk.cx, key);
        frame(desk.cx);
        desk.writes(words);
        press(desk.cx, "escape");
    }
    assert!(desk.has_a_note(0) && desk.has_a_note(2), "words are kept");
    desk.click("says");
    frame(desk.cx);
    desk.writes("and be quick");
    for action in ["allow", "accept"] {
        desk.click(action);
        assert!(
            desk.replies.try_recv().is_none(),
            "{action} would lose them"
        );
    }
    desk.click("deny");
    let told = "Step 1: all of it\nStep 3: with a real file\nand be quick";
    assert_eq!(desk.refused_with(), told);
}

#[gpui_kit::test]
fn an_empty_note_leaves_with_escape(cx: &mut TestAppContext) {
    let mut desk = desk(PLAN, cx);
    press(desk.cx, "cmd-shift-a");
    press(desk.cx, "1");
    frame(desk.cx);
    assert!(desk.has_a_note(0));
    press(desk.cx, "escape");
    frame(desk.cx);
    assert!(!desk.has_a_note(0));
    press(desk.cx, "3");
    frame(desk.cx);
    assert!(desk.has_a_note(2), "the keyboard is back on the plan");
    press(desk.cx, "cmd-shift-a");
    press(desk.cx, "1");
    frame(desk.cx);
    assert!(!desk.has_a_note(2), "an empty one gives way");
}

#[gpui_kit::test]
fn the_pointer_finds_the_sign_of_the_step_it_is_over(cx: &mut TestAppContext) {
    let mut desk = desk(PLAN, cx);
    let steps = bounds(desk.cx, ids::plan_steps(desk.card)).unwrap();
    let mut seen = Vec::new();
    let mut y = steps.top() + px(1.);
    while y < steps.bottom() {
        let at = point(steps.left() + px(60.), y);
        desk.cx.simulate_mouse_move(at, None, Modifiers::default());
        frame(desk.cx);
        let mut all = 0..3;
        let sign = all.find(|step| bounds(desk.cx, ids::plan_step(desk.card, *step)).is_some());
        if seen.last() != Some(&sign) {
            seen.push(sign);
        }
        y += px(3.);
    }
    let found: Vec<usize> = seen.iter().flatten().copied().collect();
    assert_eq!(found, [0, 1, 2], "{seen:?}");
    assert_eq!(
        seen.first(),
        Some(&None),
        "words before the steps have none"
    );
    assert_eq!(seen.last(), Some(&None), "and words after them");

    let mut y = steps.top() + px(1.);
    let second = ids::plan_step(desk.card, 1);
    while bounds(desk.cx, second.clone()).is_none() {
        let at = point(steps.left() + px(60.), y);
        desk.cx.simulate_mouse_move(at, None, Modifiers::default());
        frame(desk.cx);
        y += px(3.);
    }
    let sign = bounds(desk.cx, second).unwrap();
    click_on(desk.cx, sign.center());
    frame(desk.cx);
    assert!(desk.has_a_note(1));
    assert!(!has_focus(desk.cx, ids::plan_steps(desk.card)));
    desk.writes("shorter");
    press(desk.cx, "enter");
    assert_eq!(desk.refused_with(), "Step 2: shorter");
}
