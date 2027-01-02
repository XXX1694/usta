use std::sync::Arc;
use std::time::Duration;

use ade_core::{
    BusEvent, EventBus, PermissionDecision, Scene, TextSize, TimelineItem, TracePayload, time,
};
use ade_ui::{ids, stage, text_size};
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Pixels, ScrollDelta, TestAppContext, VisualTestContext, point, px, size};

use crate::support::pointer::bounds;
use crate::support::wakeups::{let_cards_rest, live_for};
use crate::support::{cockpit, feed, frame, next_reply, open_on};
use crate::window_asks::{Card, command, press, reply, says, shown, write};

const UNDER_THE_WORDS: Pixels = px(5.);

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

#[gpui_kit::test]
fn the_words_and_their_button_stand_on_one_line(cx: &mut TestAppContext) {
    let (card, cx) = shown(cx, "Bash", command());
    says(cx, card.id);
    write(cx, "use pnpm");
    for percent in [100, 130] {
        cx.update(|_, cx| text_size::follow(TextSize::nearest(percent), cx));
        frame(cx);
        frame(cx);
        let field = bounds(cx, ids::permission_reason(card.id)).unwrap();
        let send = bounds(cx, ids::permission_action(card.id, "send")).unwrap();
        let middle = field.top() + (field.size.height - UNDER_THE_WORDS) / 2.;
        let apart = (send.center().y - middle).abs();
        assert!(apart < px(1.), "{percent}: {send:?} in {field:?}");
    }
    cx.update(|_, cx| text_size::follow(TextSize::default(), cx));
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
    let under = ids::said_back(card.id);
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

#[gpui_kit::test]
fn after_a_refusal_nothing_leads_to_a_last_line_that_is_in_sight(cx: &mut TestAppContext) {
    for (wide, high) in [(1440., 900.), (880., 684.)] {
        time::hold(Scene::held_at());
        let bus = EventBus::new(1_024);
        let (shell, cx) = open_on(cx, &bus);
        cx.executor().allow_parking();
        cx.simulate_resize(size(px(wide), px(high)));
        cx.update(|_, cx| {
            let toolbox = stage::scene_toolbox();
            stage::set(Scene::Permission, &shell, toolbox, &bus, cx);
        });
        let_cards_rest(cx);
        let_cards_rest(cx);
        let cockpit = cockpit(&shell, cx);
        let timeline = |cx: &mut VisualTestContext| {
            cockpit.read_with(cx, |cockpit, _| {
                let shown = cockpit.shown_session().unwrap();
                let told = cockpit.state().timeline(shown).unwrap();
                let asked = told.awaiting_user().map(TimelineItem::key);
                (asked, told.items().last().unwrap().key())
            })
        };
        let card = timeline(cx).0.expect("the scene asks");
        let deny = ids::permission_action(card, "deny");
        cx.update(|window, cx| window.click(deny, cx));
        for _ in 0..30 {
            live_for(Duration::from_millis(100), cx);
            let offers = bounds(cx, ids::JUMP_TO_LATEST);
            assert!(offers.is_none(), "{wide}x{high}: {offers:?}");
        }
        let (asked, last) = timeline(cx);
        assert!(asked.is_none() && last != card, "the agent goes on");
        assert!(bounds(cx, ids::timeline_event(last)).is_some());
        let up = ScrollDelta::Pixels(point(px(0.), px(400.)));
        cx.update(|window, cx| window.scroll(ids::SESSION_TIMELINE, up, cx));
        live_for(Duration::from_millis(500), cx);
        let has_gone = bounds(cx, ids::timeline_event(last)).is_none();
        let offers = bounds(cx, ids::JUMP_TO_LATEST).is_some();
        assert_eq!(offers, has_gone, "{wide}x{high}");
    }
}
