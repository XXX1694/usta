use std::sync::Arc;

use ade_core::{BusEvent, PermissionDecision, TracePayload};
use ade_ui::ids;
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, TestAppContext, VisualTestContext, px, size};

use crate::support::wakeups::let_cards_rest;
use crate::support::{feed, frame, next_reply};
use crate::window_asks::{Card, command, press, reply, says, shown, write};

#[gpui_kit::test]
fn the_field_grows_to_four_lines_and_the_card_never_jumps(cx: &mut TestAppContext) {
    let (mut card, cx) = shown(cx, "Bash", command());
    cx.simulate_resize(size(px(1440.), px(900.)));
    says(cx, card.id);
    let tall = |cx: &mut VisualTestContext| {
        let field = cx.update(|window, _| window.find(ids::permission_reason(card.id)).bounds());
        field.size.height
    };
    let top = |cx: &mut VisualTestContext| {
        cx.update(|window, _| window.find(ids::permission_card(card.id)).bounds().top())
    };
    let (mut heights, mut tops) = (vec![tall(cx)], vec![top(cx)]);
    for _ in 0..6 {
        press(cx, "shift-enter");
        write(cx, "use pnpm");
        for _ in 0..4 {
            tops.push(top(cx));
            frame(cx);
        }
        heights.push(tall(cx));
    }
    let moved = tops.iter().any(|top| (*top - tops[0]).abs() > px(1.));
    assert!(!moved, "{tops:?}");
    let line = heights[1] - heights[0];
    let grew = heights[6] - heights[0];
    assert!(line > px(10.), "{heights:?}");
    assert!((grew - line * 3.).abs() < px(1.), "{heights:?}");
    assert_eq!(heights[3], heights[6], "four lines at most");
    assert!(card.replies.try_recv().is_none());

    press(cx, "enter");
    let told = ["use pnpm"; 6].join("\n");
    assert_eq!(
        next_reply(&mut card.replies),
        reply(&card, PermissionDecision::Deny, Some(&told))
    );
}

fn is_denied(card: &Card, cx: &mut VisualTestContext) {
    let mut denied = card.asked.clone();
    if let TracePayload::Permission { decision, .. } = &mut denied.payload {
        *decision = Some(PermissionDecision::Deny);
    }
    let denied = BusEvent::Trace(Arc::new(denied.finished()));
    feed(&card.shell, cx, vec![denied]);
    let_cards_rest(cx);
}

fn said_back(card: &Card, cx: &mut VisualTestContext) -> Vec<String> {
    let under = ElementId::from(ids::said_back(card.id));
    cx.update(|window, _| {
        let drawn = texts(window).into_iter();
        let drawn = drawn.filter(|text| text.path().contains(&under));
        drawn.map(|text| text.text().to_owned()).collect()
    })
}

#[gpui_kit::test]
fn what_was_said_with_a_refusal_stands_under_its_row(cx: &mut TestAppContext) {
    let (card, cx) = shown(cx, "Bash", command());
    says(cx, card.id);
    write(cx, "use pnpm");
    press(cx, "enter");
    is_denied(&card, cx);
    assert_eq!(said_back(&card, cx), ["use pnpm"]);
    cx.update(|window, _| {
        let word = window.find(ids::decided(card.id)).bounds();
        let said = window.find(ids::said_back(card.id)).bounds();
        assert!(said.top() >= word.bottom() - px(1.));
    });
}

#[gpui_kit::test]
fn a_refusal_without_words_is_one_line(cx: &mut TestAppContext) {
    let (card, cx) = shown(cx, "Bash", command());
    let deny = ids::permission_action(card.id, "deny");
    cx.update(|window, cx| window.click(deny, cx));
    is_denied(&card, cx);
    cx.update(|window, _| {
        assert!(window.try_find(ids::decided(card.id)).is_some());
        assert!(window.try_find(ids::said_back(card.id)).is_none());
    });
}
