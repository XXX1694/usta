#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_core::{AgentKind, Project};
use ade_ui::cockpit::Choices;
use ade_ui::{quit, shortcuts};
use gpui_kit::component::WindowExt as _;
use gpui_kit::{MenuItem, TestAppContext};
use support::{cockpit, frame, open, use_plain_shell, wait_until};

#[test]
fn the_menu_bar_has_the_standard_menus() {
    let menus = shortcuts::menus();
    let names: Vec<String> = menus.iter().map(|menu| menu.name.to_string()).collect();
    assert_eq!(names, ["Usta", "Edit", "View", "Session", "Window", "Help"]);
    let edit: Vec<String> = menus[1]
        .items
        .iter()
        .filter_map(|item| match item {
            MenuItem::Action { name, .. } => Some(name.to_string()),
            _ => None,
        })
        .collect();
    assert_eq!(edit, ["Undo", "Redo", "Cut", "Copy", "Paste", "Select All"]);
}

#[gpui_kit::test]
fn closing_the_window_asks_what_quitting_asks(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_plain_shell(&shell, cx);
    let view = cockpit(&shell, cx);
    cx.update(|window, cx| {
        view.update(cx, |view, cx| {
            let project = view.register_project(Project::new("harbor_app", folder.path()), cx);
            view.start_session(project, Choices::default().of(AgentKind::Shell), window, cx)
        })
    })
    .unwrap();
    wait_until(cx, "the terminal to run", |cx| {
        cx.update(|_, cx| quit::blocker(&view, cx)).is_some()
    });
    cx.update(|window, cx| {
        shortcuts::bind_keys(cx);
        shortcuts::bind(&shell, window, cx);
    });

    cx.simulate_keystrokes("cmd-w");
    frame(cx);

    cx.update(|window, cx| assert!(window.has_active_dialog(cx)));
}
