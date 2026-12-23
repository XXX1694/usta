#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_ui::ids;
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Bounds, Modifiers, Pixels, TestAppContext, VisualTestContext, point, px};

use support::mac::{Mac, until};
use support::pointer::bounds;
use support::wakeups::pass;
use support::{frame, open};

const VERSION: &str = "2.1.357 (Claude Code)";
const HALF_A_SECOND_AND_MORE: usize = 60;

fn arrive<'a>(mac: &Mac, cx: &'a mut TestAppContext) -> &'a mut VisualTestContext {
    let (shell, cx) = open(cx, None);
    let cockpit = mac.move_in(&shell, cx);
    cockpit.update(cx, |cockpit, cx| cockpit.check_readiness(cx));
    until(cx, "the first look", |cx| {
        cockpit.read_with(cx, |cockpit, _| !cockpit.is_checking_readiness())
    });
    frame(cx);
    cx
}

fn is_told(cx: &mut VisualTestContext) -> bool {
    pass(HALF_A_SECOND_AND_MORE, cx);
    cx.update(|window, _| {
        window.try_find("tooltip-popup").is_some()
            || texts(window)
                .iter()
                .any(|text| text.text().starts_with("With an Anthropic Console account"))
    })
}

fn place_of_the_other_way(cx: &mut TestAppContext) -> Bounds<Pixels> {
    let mac = Mac::new();
    mac.install("bin", VERSION);
    let cx = arrive(&mac, cx);
    bounds(cx, ids::WELCOME_CONSOLE).unwrap()
}

#[gpui_kit::test]
fn a_hint_comes_only_when_the_pointer_moved_onto_its_button(cx: &mut TestAppContext) {
    let place = place_of_the_other_way(cx);
    let mac = Mac::new();
    let cx = arrive(&mac, cx);
    cx.simulate_mouse_move(place.center(), None, Modifiers::default());
    mac.install("bin", VERSION);
    until(cx, "the sign-in", |cx| {
        bounds(cx, ids::WELCOME_CONSOLE) == Some(place)
    });
    assert!(!is_told(cx), "nobody asked for it");

    let away = point(place.center().x, place.bottom() + px(200.));
    cx.simulate_mouse_move(away, None, Modifiers::default());
    cx.simulate_mouse_move(place.center(), None, Modifiers::default());
    assert!(is_told(cx));
}
