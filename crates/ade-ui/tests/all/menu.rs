use crate::support::{cockpit, frame, open, quitting_warns, use_plain_shell, wait_until};
use ade_core::{AgentKind, Project};
use ade_ui::cockpit::Choices;
use ade_ui::shortcuts::{self, ToggleCode};
use gpui_kit::component::WindowExt as _;
use gpui_kit::{MenuItem, TestAppContext};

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

#[test]
fn the_editor_opens_from_the_view_menu_as_it_does_by_its_key() {
    let menus = shortcuts::menus();
    let view = menus.iter().find(|menu| menu.name == "View").unwrap();
    let code = view.items.iter().find_map(|item| match item {
        MenuItem::Action { name, action, .. } if name == "Code" => Some(action),
        _ => None,
    });
    assert!(code.unwrap().partial_eq(&ToggleCode));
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
        cx.update(|_, cx| quitting_warns(&view, cx)).is_some()
    });
    cx.update(|window, cx| {
        shortcuts::bind_keys(cx);
        shortcuts::bind(&shell, window, cx);
    });

    cx.simulate_keystrokes("cmd-w");
    frame(cx);

    cx.update(|window, cx| assert!(window.has_active_dialog(cx)));
}
