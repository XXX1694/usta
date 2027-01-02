use std::sync::Arc;

use ade_core::{
    AgentStatus, Asked, AskedKind, BusEvent, BusSubscription, EventBus, EventId,
    PermissionDecision, SessionId, TraceEvent, TraceKind, TracePayload, UserReply,
};
use ade_ui::{Shell, ids, shortcuts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    Entity, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext, point, px, size,
};

use crate::support::wakeups::{UNTIL_IT_STANDS, let_cards_rest, pass};
use crate::support::{feed, frame, next_reply, open, open_session, trace, world};

pub struct Card {
    pub id: EventId,
    session: SessionId,
    pub replies: BusSubscription,
    pub shell: Entity<Shell>,
    pub asked: TraceEvent,
}

pub fn shown<'a>(
    cx: &'a mut TestAppContext,
    tool: &str,
    asked: Asked,
) -> (Card, &'a mut VisualTestContext) {
    let bus = EventBus::new(64);
    let replies = bus.subscribe();
    let (shell, cx) = open(cx, Some(bus));
    let (_, running, _, mut events) = world();
    let request =
        trace(&running, TraceKind::Permission, tool).with_payload(TracePayload::Permission {
            request_id: "permission-1".to_owned(),
            tool: tool.to_owned(),
            detail: "short".to_owned(),
            asked: Some(asked),
            decision: None,
            settled: None,
        });
    let (id, asked) = (request.id, request.clone());
    events.extend((0..40).map(|turn| {
        let message = trace(&running, TraceKind::Message, &format!("note {turn}"));
        BusEvent::Trace(Arc::new(message))
    }));
    events.push(BusEvent::Trace(Arc::new(request)));
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    let_cards_rest(cx);
    let card = Card {
        id,
        session: running.id,
        replies,
        shell,
        asked,
    };
    (card, cx)
}

pub fn command() -> Asked {
    let mut asked = Asked::new(AskedKind::Command, &"echo harmless &&\n".repeat(200));
    asked.always = vec!["allows it without asking in this project".to_owned()];
    asked
}

fn click(cx: &mut VisualTestContext, id: gpui_kit::ElementId) {
    cx.update(|window, cx| window.click(id, cx));
    frame(cx);
}

pub fn press(cx: &mut VisualTestContext, key: &str) {
    cx.update(|window, cx| window.press(key, cx));
    frame(cx);
}

pub fn write(cx: &mut VisualTestContext, text: &str) {
    cx.update(|window, cx| window.input(text, cx));
    frame(cx);
}

pub fn reply(card: &Card, decision: PermissionDecision, reason: Option<&str>) -> UserReply {
    UserReply::Permission {
        session_id: card.session,
        request_id: "permission-1".to_owned(),
        decision,
        reason: reason.map(str::to_owned),
    }
}

#[gpui_kit::test]
fn a_long_command_scrolls_inside_the_card_above_its_buttons(cx: &mut TestAppContext) {
    let (card, cx) = shown(cx, "Bash", command());
    for (width, height) in [(1440., 900.), (1000., 700.), (880., 684.)] {
        cx.simulate_resize(size(px(width), px(height)));
        for _ in 0..4 {
            frame(cx);
        }
        cx.update(|window, _| {
            let feed = window.find(ids::SESSION_TIMELINE).bounds();
            let body = window.find(ids::permission_body(card.id)).bounds();
            assert!(body.size.height >= px(96.), "{body:?} at {height}");
            let whole = window.find(ids::permission_action(card.id, "whole"));
            assert!(whole.bounds().top() >= body.bottom());
            for answer in ["allow", "always", "deny"] {
                let button = window.find(ids::permission_action(card.id, answer));
                assert!(button.visible(), "{answer} at {height}");
                assert!(button.bounds().top() >= whole.bounds().bottom());
                assert!(
                    button.bounds().bottom() <= feed.bottom(),
                    "{answer} at {height}"
                );
            }
        });
    }
}

fn wheel(cx: &mut VisualTestContext, id: gpui_kit::ElementId, by: f32) {
    let position = cx.update(|window, _| window.find(id).bounds().center());
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), px(by))),
        ..ScrollEvent::default()
    });
    frame(cx);
}

#[gpui_kit::test]
fn a_wheel_over_the_command_scrolls_it_and_not_the_feed(cx: &mut TestAppContext) {
    let (card, cx) = shown(cx, "Bash", command());
    let body = ids::permission_body(card.id);
    let before = cx.update(|window, _| window.find(body.clone()).bounds());
    wheel(cx, body.clone(), -200.);
    wheel(cx, body.clone(), 100.);
    let after = cx.update(|window, _| window.find(body).bounds());
    assert_eq!(before, after);
}

#[gpui_kit::test]
fn the_answers_stand_in_one_row_and_the_words_belong_to_the_refusal(cx: &mut TestAppContext) {
    let (card, cx) = shown(cx, "Bash", command());
    says(cx, card.id);
    cx.update(|window, _| {
        let of = |action| {
            window
                .find(ids::permission_action(card.id, action))
                .bounds()
        };
        assert!(of("allow").right() < of("deny").left());
        assert!(of("deny").right() < of("says").left());
        let last = of("always");
        assert!(of("says").right() < last.left() || of("says").bottom() <= last.top());
        for other in ["deny", "says"] {
            assert_eq!(of("allow").center().y, of(other).center().y, "{other}");
        }
        let words = window.find(ids::permission_reason(card.id)).bounds();
        assert!(words.top() >= of("deny").bottom());
    });
}

fn is_shown(cx: &mut VisualTestContext, id: gpui_kit::ElementId) -> bool {
    cx.update(|window, _| window.try_find(id).is_some())
}

pub fn says(cx: &mut VisualTestContext, card: EventId) {
    click(cx, ids::permission_action(card, "says"));
    pass(UNTIL_IT_STANDS, cx);
    let_cards_rest(cx);
}

#[gpui_kit::test]
fn enter_in_the_field_denies_with_what_was_written(cx: &mut TestAppContext) {
    let (mut card, cx) = shown(cx, "Bash", command());
    says(cx, card.id);
    press(cx, "enter");
    assert!(card.replies.try_recv().is_none());

    write(cx, "use pnpm");
    press(cx, "enter");
    assert_eq!(
        next_reply(&mut card.replies),
        reply(&card, PermissionDecision::Deny, Some("use pnpm"))
    );
}

#[gpui_kit::test]
fn written_words_are_never_folded_away(cx: &mut TestAppContext) {
    let (mut card, cx) = shown(cx, "Bash", command());
    assert!(!is_shown(cx, ids::permission_reason(card.id)));
    says(cx, card.id);
    write(cx, "use pnpm");
    says(cx, card.id);
    assert!(is_shown(cx, ids::permission_reason(card.id)));
    click(cx, ids::permission_action(card.id, "deny"));
    assert_eq!(
        next_reply(&mut card.replies),
        reply(&card, PermissionDecision::Deny, Some("use pnpm"))
    );
}

#[gpui_kit::test]
fn an_empty_field_folds_and_the_keyboard_goes_back_to_the_card(cx: &mut TestAppContext) {
    let (mut card, cx) = shown(cx, "Bash", command());
    says(cx, card.id);
    says(cx, card.id);
    assert!(!is_shown(cx, ids::permission_reason(card.id)));
    cx.update(|window, _| {
        let focused = window.find(ids::permission_card(card.id)).focused();
        assert_eq!(focused, Some(true));
    });
    press(cx, "enter");
    assert!(card.replies.try_recv().is_none(), "nothing is sent");
}

#[gpui_kit::test]
fn the_deny_button_takes_the_words_along(cx: &mut TestAppContext) {
    let (mut card, cx) = shown(cx, "Bash", command());
    says(cx, card.id);
    write(cx, "use pnpm");
    click(cx, ids::permission_action(card.id, "deny"));
    assert_eq!(
        next_reply(&mut card.replies),
        reply(&card, PermissionDecision::Deny, Some("use pnpm"))
    );
}

#[gpui_kit::test]
fn allow_does_not_send_the_words(cx: &mut TestAppContext) {
    let (mut card, cx) = shown(cx, "Bash", command());
    says(cx, card.id);
    write(cx, "use pnpm");
    click(cx, ids::permission_action(card.id, "allow"));
    assert_eq!(
        next_reply(&mut card.replies),
        reply(&card, PermissionDecision::AllowOnce, None)
    );
}

#[gpui_kit::test]
fn escape_leaves_the_field_and_tab_goes_on_to_the_buttons(cx: &mut TestAppContext) {
    let (mut card, cx) = shown(cx, "Bash", command());
    says(cx, card.id);
    write(cx, "use");
    press(cx, "escape");
    write(cx, " nothing more");
    press(cx, "enter");
    assert!(card.replies.try_recv().is_none());

    click(cx, ids::permission_reason(card.id));
    press(cx, "shift-tab");
    press(cx, "shift-tab");
    press(cx, "enter");
    assert_eq!(
        next_reply(&mut card.replies),
        reply(&card, PermissionDecision::Deny, Some("use"))
    );
}

#[gpui_kit::test]
fn tab_leaves_the_field_forwards_and_writes_nothing(cx: &mut TestAppContext) {
    let (mut card, cx) = shown(cx, "Bash", command());
    says(cx, card.id);
    write(cx, "use pnpm");
    press(cx, "tab");
    write(cx, "nothing more");
    press(cx, "enter");
    assert_eq!(
        next_reply(&mut card.replies),
        reply(&card, PermissionDecision::Deny, Some("use pnpm"))
    );
}

#[gpui_kit::test]
fn the_next_waiting_session_opens_with_the_keyboard_on_its_request(cx: &mut TestAppContext) {
    let bus = EventBus::new(64);
    let mut replies = bus.subscribe();
    let (shell, cx) = open(cx, Some(bus));
    let (_, mut waiting, _, mut events) = world();
    waiting.agent_status = AgentStatus::NeedsYou;
    let request =
        trace(&waiting, TraceKind::Permission, "Bash").with_payload(TracePayload::Permission {
            request_id: "permission-1".to_owned(),
            tool: "Bash".to_owned(),
            detail: "short".to_owned(),
            asked: Some(command()),
            decision: None,
            settled: None,
        });
    events.push(BusEvent::Session(Arc::new(waiting.clone())));
    events.push(BusEvent::Trace(Arc::new(request)));
    feed(&shell, cx, events);
    cx.update(|window, cx| {
        shortcuts::bind_keys(cx);
        shortcuts::bind(&shell, window, cx);
    });
    frame(cx);

    press(cx, "cmd-shift-a");
    let_cards_rest(cx);
    press(cx, "enter");
    assert!(replies.try_recv().is_none());
    for _ in 0..2 {
        press(cx, "tab");
    }
    press(cx, "enter");

    assert_eq!(
        next_reply(&mut replies),
        UserReply::Permission {
            session_id: waiting.id,
            request_id: "permission-1".to_owned(),
            decision: PermissionDecision::AllowOnce,
            reason: None,
        }
    );
}

#[gpui_kit::test]
fn a_plan_offers_approval_with_edits_and_keeps_planning(cx: &mut TestAppContext) {
    let plan = Asked::new(AskedKind::Plan, "## Add unlock\n\n1. Add a port");
    let (mut card, cx) = shown(cx, "ExitPlanMode", plan);
    cx.update(|window, _| {
        assert!(
            window
                .try_find(ids::permission_action(card.id, "always"))
                .is_none()
        );
        assert!(window.find(ids::permission_body(card.id)).visible());
    });
    click(cx, ids::permission_action(card.id, "accept"));
    assert_eq!(
        next_reply(&mut card.replies),
        reply(&card, PermissionDecision::AllowAcceptingEdits, None)
    );
}

#[gpui_kit::test]
fn the_words_have_a_button_of_their_own_once_they_are_written(cx: &mut TestAppContext) {
    let (mut card, cx) = shown(cx, "Bash", command());
    says(cx, card.id);
    assert!(!is_shown(cx, ids::permission_action(card.id, "send")));

    write(cx, "use pnpm");
    click(cx, ids::permission_action(card.id, "send"));
    assert_eq!(
        next_reply(&mut card.replies),
        reply(&card, PermissionDecision::Deny, Some("use pnpm"))
    );
}

#[gpui_kit::test]
fn a_request_that_scrolls_takes_the_keyboard_itself(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, Some(EventBus::new(64)));
    let (_, mut waiting, _, mut events) = world();
    waiting.agent_status = AgentStatus::NeedsYou;
    let request =
        trace(&waiting, TraceKind::Permission, "Bash").with_payload(TracePayload::Permission {
            request_id: "permission-1".to_owned(),
            tool: "Bash".to_owned(),
            detail: "long".to_owned(),
            asked: Some(command()),
            decision: None,
            settled: None,
        });
    let card = request.id;
    events.push(BusEvent::Session(Arc::new(waiting.clone())));
    events.push(BusEvent::Trace(Arc::new(request)));
    feed(&shell, cx, events);
    cx.update(|window, cx| {
        shortcuts::bind_keys(cx);
        shortcuts::bind(&shell, window, cx);
    });
    frame(cx);

    press(cx, "cmd-shift-a");
    frame(cx);

    cx.update(|window, _| {
        for answer in ["allow", "deny"] {
            let button = window.find(ids::permission_action(card, answer));
            assert_eq!(button.focused(), Some(false), "{answer}");
        }
        let all = window.find(ids::permission_card(card));
        assert_eq!(all.focused(), Some(true));
    });
}
