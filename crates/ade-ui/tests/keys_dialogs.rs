#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_ui::cockpit::CenterView;
use ade_ui::ids;
use gpui_kit::TestAppContext;
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use support::agent::written;
use support::keys::{bind, press};
use support::{feed, open, open_session, world};

#[gpui_kit::test]
fn a_second_new_session_key_does_not_stack_a_second_form(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, _, _, events) = world();
    feed(&shell, cx, events);
    bind(&shell, cx);

    press(cx, "cmd-n");
    press(cx, "cmd-n");
    press(cx, "escape");

    cx.update(|window, cx| assert!(!window.has_active_dialog(cx)));
}

#[gpui_kit::test]
fn typing_stays_in_the_dialog_that_is_open(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    let cockpit = bind(&shell, cx);
    open_session(&shell, cx, running.id);

    press(cx, "cmd-n");
    for keys in ["cmd-,", "cmd-shift-h", "cmd-shift-f", "cmd-l"] {
        press(cx, keys);
        cockpit.read_with(cx, |cockpit, _| {
            assert_eq!(cockpit.view(), CenterView::Session, "{keys}");
        });
    }
    cx.update(|window, cx| {
        assert!(window.has_active_dialog(cx));
        window.input("typed behind", cx);
    });

    assert_eq!(written(&shell, cx), "");
    press(cx, "escape");
    press(cx, "cmd-l");
    cx.update(|window, cx| window.input("typed after", cx));
    assert_eq!(written(&shell, cx), "typed after");
}

#[gpui_kit::test]
fn a_command_of_the_palette_still_opens_its_dialog(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, _, _, events) = world();
    feed(&shell, cx, events);
    bind(&shell, cx);

    press(cx, "cmd-k");
    cx.update(|window, cx| window.input("new session", cx));
    press(cx, "enter");
    press(cx, "shift");

    cx.update(|window, _| assert!(window.try_find(ids::NEW_SESSION_FORM).is_some()));
}
