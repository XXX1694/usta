use ade_ui::{Shell, ids, prefs};
use gpui_kit::component::WindowExt as _;
use gpui_kit::{Entity, Pixels, TestAppContext, VisualTestContext, px};

use crate::support::keys::{bind, press};
use crate::support::pointer::{bounds, click_on};
use crate::support::wakeups::pass;
use crate::support::{feed, frame, open, world};

const RESTED: usize = 30;
const COMES: usize = 11;
const NEAR: Pixels = px(8.);

fn desk(cx: &mut TestAppContext) -> (Entity<Shell>, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let (_, _, _, events) = world();
    feed(&shell, cx, events);
    bind(&shell, cx);
    pass(RESTED, cx);
    (shell, cx)
}

fn top(cx: &mut VisualTestContext) -> Option<Pixels> {
    bounds(cx, ids::PALETTE).map(|palette| palette.origin.y)
}

fn clicks_the_search_row(cx: &mut VisualTestContext) {
    let row = bounds(cx, ids::SIDEBAR_SEARCH).expect("the search row");
    click_on(cx, row.center());
}

fn where_it_rests(cx: &mut VisualTestContext) -> Pixels {
    press(cx, "cmd-k");
    pass(RESTED, cx);
    let rest = top(cx).expect("an open palette");
    press(cx, "escape");
    pass(RESTED, cx);
    rest
}

#[gpui_kit::test]
fn from_the_keyboard_the_palette_is_there_and_gone_at_once(cx: &mut TestAppContext) {
    let (_shell, cx) = desk(cx);
    let rest = where_it_rests(cx);

    press(cx, "cmd-k");
    assert_eq!(top(cx), Some(rest), "it stands in its first frame");
    for _ in 0..COMES {
        pass(1, cx);
        assert_eq!(top(cx), Some(rest), "and never moves");
    }

    press(cx, "escape");
    assert_eq!(top(cx), None, "Escape leaves nothing behind");
    cx.update(|window, cx| assert!(!window.has_active_dialog(cx)));
}

#[gpui_kit::test]
fn opened_with_the_pointer_the_palette_settles_from_just_above(cx: &mut TestAppContext) {
    let (_shell, cx) = desk(cx);
    let rest = where_it_rests(cx);

    clicks_the_search_row(cx);
    let begins = top(cx).expect("an open palette");
    assert!(begins < rest && rest - begins <= NEAR, "{begins} of {rest}");
    let mut before = begins;
    for _ in 0..COMES {
        pass(1, cx);
        let now = top(cx).expect("it stays");
        assert!(now >= before && now <= rest, "it only settles: {now}");
        before = now;
    }
    assert_eq!(before, rest, "at rest within a fifth of a second");
    assert_eq!(pass(RESTED, cx), 0);

    press(cx, "escape");
    assert_eq!(top(cx), None, "a key still closes it at once");
}

#[gpui_kit::test]
fn with_reduced_motion_the_pointer_opens_it_at_once(cx: &mut TestAppContext) {
    let (_shell, cx) = desk(cx);
    let rest = where_it_rests(cx);
    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.reduce_motion = Some(true)));
    frame(cx);
    clicks_the_search_row(cx);
    assert_eq!(top(cx), Some(rest));
}
