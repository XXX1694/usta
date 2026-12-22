#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent};
use ade_ui::cockpit::{CenterView, Cockpit, PanelTab};
use ade_ui::{Shell, ids, shortcuts};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use support::{cockpit, feed, frame, open, project, session};

fn with_keys(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Entity<Cockpit> {
    let shell = shell.clone();
    cx.update(|window, cx| {
        shortcuts::bind_keys(cx);
        shortcuts::bind(&shell, window, cx);
    });
    cockpit(&shell, cx)
}

fn press(cx: &mut VisualTestContext, keys: &str) {
    cx.update(|window, cx| window.press(keys, cx));
    frame(cx);
}

#[gpui_kit::test]
fn keys_from_other_editors_reach_sessions_the_palette_and_the_search(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let first = session(&harbor, "Export to CSV", AgentStatus::Working);
    let second = session(&harbor, "Tidy the theme", AgentStatus::Idle);
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor)),
            BusEvent::Session(Arc::new(first)),
            BusEvent::Session(Arc::new(second)),
        ],
    );
    let cockpit = with_keys(&shell, cx);
    let listed = cockpit.read_with(cx, |cockpit, _| cockpit.listed_sessions());
    let shown = |cx: &mut VisualTestContext| {
        cockpit.read_with(cx, |cockpit, _| (cockpit.view(), cockpit.shown_session()))
    };

    press(cx, "cmd-2");
    assert_eq!(shown(cx), (CenterView::Session, Some(listed[1])));
    press(cx, "cmd-1");
    assert_eq!(shown(cx).1, Some(listed[0]));
    press(cx, "cmd-9");
    assert_eq!(
        shown(cx).1,
        Some(listed[0]),
        "a place with no session changes nothing"
    );
    press(cx, "cmd-shift-]");
    assert_eq!(shown(cx).1, Some(listed[1]));
    press(cx, "cmd-shift-[");
    assert_eq!(shown(cx).1, Some(listed[0]));

    press(cx, "cmd-shift-p");
    cx.update(|window, cx| assert!(window.has_active_dialog(cx)));
    press(cx, "escape");
    press(cx, "cmd-p");
    cx.update(|window, cx| assert!(window.has_active_dialog(cx)));
    press(cx, "escape");

    press(cx, "cmd-b");
    assert!(!cockpit.read_with(cx, |cockpit, _| cockpit.sidebar_shown()));
    press(cx, "cmd-shift-f");
    assert!(cockpit.read_with(cx, |cockpit, _| cockpit.sidebar_shown()));
    let searching = shell.read_with(cx, |shell, cx| shell.sidebar().read(cx).searching(cx));
    cx.update(|window, _| assert!(searching.is_focused(window)));
}

fn two_sessions(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Entity<Cockpit> {
    let harbor = project("harbor_app");
    let first = session(&harbor, "Export to CSV", AgentStatus::Working);
    let second = session(&harbor, "Tidy the theme", AgentStatus::Idle);
    feed(
        shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor)),
            BusEvent::Session(Arc::new(first)),
            BusEvent::Session(Arc::new(second)),
        ],
    );
    let cockpit = with_keys(shell, cx);
    press(cx, "cmd-1");
    cockpit
}

fn maximize(cockpit: &Entity<Cockpit>, cx: &mut VisualTestContext) {
    cx.update(|window, cx| cockpit.update(cx, |cockpit, cx| cockpit.open_terminal(window, cx)));
    frame(cx);
    assert_eq!(layout(cockpit, cx), (true, false, PanelTab::Terminal));
    cx.update(|window, _| assert!(window.try_find(ids::COMPOSER).is_none()));
}

fn layout(cockpit: &Entity<Cockpit>, cx: &mut VisualTestContext) -> (bool, bool, PanelTab) {
    cockpit.read_with(cx, |cockpit, _| {
        (
            cockpit.terminal_maximized(),
            cockpit.panel_shown(),
            cockpit.panel_tab(),
        )
    })
}

fn sees_the_chat(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, _| {
        window
            .try_find(ids::COMPOSER)
            .is_some_and(|composer| composer.visible())
    })
}

#[gpui_kit::test]
fn a_maximized_terminal_makes_room_for_the_chat_when_the_person_writes(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let cockpit = two_sessions(&shell, cx);
    maximize(&cockpit, cx);

    press(cx, "cmd-l");
    cx.update(|window, cx| window.input("hello", cx));
    frame(cx);

    assert_eq!(layout(&cockpit, cx), (false, true, PanelTab::Terminal));
    assert!(sees_the_chat(cx));
    let written = shell.read_with(cx, |shell, cx| {
        shell.session().read(cx).composer().read(cx).value()
    });
    assert_eq!(written, "hello");
}

#[gpui_kit::test]
fn the_keys_that_hide_the_terminal_and_the_panel_hide_a_maximized_one(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let cockpit = two_sessions(&shell, cx);
    for keys in ["ctrl-`", "cmd-j"] {
        maximize(&cockpit, cx);
        press(cx, keys);
        assert_eq!(
            layout(&cockpit, cx),
            (false, false, PanelTab::Terminal),
            "{keys}"
        );
        assert!(sees_the_chat(cx), "{keys}");
        press(cx, keys);
        assert_eq!(
            layout(&cockpit, cx),
            (false, true, PanelTab::Terminal),
            "{keys}"
        );
        assert!(sees_the_chat(cx), "{keys}");
    }
}

#[gpui_kit::test]
fn a_maximized_terminal_stays_in_its_session_and_its_tab(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let cockpit = two_sessions(&shell, cx);
    maximize(&cockpit, cx);
    press(cx, "cmd-2");
    assert!(sees_the_chat(cx), "another session opens with its chat");
    press(cx, "cmd-1");
    assert!(sees_the_chat(cx));

    maximize(&cockpit, cx);
    press(cx, "cmd-shift-g");
    assert_eq!(layout(&cockpit, cx), (false, true, PanelTab::Changes));
    press(cx, "ctrl-`");
    assert_eq!(layout(&cockpit, cx), (false, true, PanelTab::Terminal));
    assert!(sees_the_chat(cx));
}
