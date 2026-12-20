#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_ui::{ids, shortcuts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, VisualTestContext, px, size};
use support::{cockpit, feed, frame, open, world};

fn press(cx: &mut VisualTestContext, keys: &str) {
    cx.update(|window, cx| window.press(keys, cx));
    frame(cx);
}

#[gpui_kit::test]
fn a_narrow_window_folds_the_sidebar_and_brings_it_back(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    let handle = shell.clone();
    cx.update(|window, cx| {
        shortcuts::bind_keys(cx);
        shortcuts::bind(&handle, window, cx);
    });
    let cockpit = cockpit(&shell, cx);
    support::open_session(&shell, cx, running.id);
    let fit = |cx: &mut VisualTestContext| {
        cockpit.read_with(cx, |cockpit, _| {
            (cockpit.sidebar_shown(), cockpit.panel_shown())
        })
    };

    cx.simulate_resize(size(px(1440.), px(900.)));
    frame(cx);
    assert_eq!(fit(cx), (true, true));

    cx.simulate_resize(size(px(1000.), px(700.)));
    frame(cx);
    assert_eq!(fit(cx), (false, true), "the panel keeps its room");

    press(cx, "cmd-b");
    assert_eq!(fit(cx), (true, false), "the sidebar asked for comes back");

    press(cx, "cmd-j");
    assert_eq!(fit(cx), (false, true));

    cx.simulate_resize(size(px(1440.), px(900.)));
    frame(cx);
    assert_eq!(fit(cx), (true, true), "a wide window shows both again");

    press(cx, "cmd-b");
    assert_eq!(fit(cx), (false, true), "hidden on purpose stays hidden");
    cx.update(|window, _| {
        assert!(window.try_find(ids::SIDEBAR_TOGGLE).is_some());
    });
}
