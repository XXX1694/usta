#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::PathBuf;

use ade_ui::ids;
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt;

use support::agent::written;
use support::pointer::drop_on;
use support::{cockpit, feed, frame, open, open_session, world};

const SHOT: &str = "/Users/me/Desktop/Screenshot 2026-12-20 at 10.15.02.png";

#[gpui_kit::test]
fn a_screenshot_dropped_on_the_message_box_is_mentioned_there(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (project, running, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);

    drop_on(
        cx,
        ids::COMPOSER,
        vec![project.root.join("lib/main.dart"), PathBuf::from(SHOT)],
    );

    assert_eq!(written(&shell, cx), format!("@lib/main.dart \"{SHOT}\" "));
}

#[gpui_kit::test]
fn a_file_dropped_anywhere_on_the_chat_lands_in_the_message_box(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (project, running, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);

    drop_on(cx, ids::SESSION_BLANK, vec![project.root.join("README.md")]);

    assert_eq!(written(&shell, cx), "@README.md ");
}

#[gpui_kit::test]
fn what_is_typed_after_a_dropped_file_follows_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (project, running, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);

    drop_on(cx, ids::COMPOSER, vec![project.root.join("README.md")]);
    frame(cx);
    cx.update(|window, cx| window.input("please read it", cx));

    assert_eq!(written(&shell, cx), "@README.md please read it");
}

#[gpui_kit::test]
fn what_is_typed_after_a_comment_on_a_line_follows_it(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);

    cockpit(&shell, cx).update(cx, |view, cx| {
        view.offer_draft(running.id, "@src/lib.rs:4 rename this".to_owned(), cx);
    });
    frame(cx);
    cx.update(|window, cx| window.input(" and test it", cx));

    assert_eq!(written(&shell, cx), "@src/lib.rs:4 rename this and test it");
}

#[gpui_kit::test]
fn a_file_dropped_after_typing_is_not_lost(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (project, running, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);

    drop_on(cx, ids::COMPOSER, vec![project.root.join("README.md")]);
    frame(cx);
    cx.update(|window, cx| window.input("and ", cx));
    cx.simulate_keystrokes("shift-right");
    drop_on(cx, ids::SESSION_BLANK, vec![project.root.join("cart.js")]);

    assert_eq!(written(&shell, cx), "@README.md and @cart.js ");
}
