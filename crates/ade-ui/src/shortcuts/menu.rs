use gpui_kit::component::input::{Copy, Cut, Paste, Redo, SelectAll, Undo};
use gpui_kit::{
    AnyWindowHandle, App, Entity, KeyBinding, Menu, MenuItem, OsAction, SystemMenuType, actions,
};

use super::{
    GoHome, NewSession, NextNeedsYou, OpenPalette, OpenSettings, Quit, ShowAbout, ShowBoard,
    ShowChanges, ShowPreview, ShowTeam, StopAgent, ToggleCommits, TogglePanel, ToggleSidebar,
    ToggleTerminal, anywhere,
};
use crate::offscreen;
use crate::quit;
use crate::shell::Shell;

actions!(
    usta,
    [
        Hide,
        HideOthers,
        ShowAll,
        Minimize,
        Zoom,
        CloseWindow,
        OpenRepository
    ]
);

const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

pub(super) fn bindings() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new("cmd-h", Hide, None),
        KeyBinding::new("cmd-alt-h", HideOthers, None),
        KeyBinding::new("cmd-m", Minimize, None),
        KeyBinding::new("cmd-w", CloseWindow, None),
    ]
}

pub(super) fn bind(shell: &Entity<Shell>, handle: AnyWindowHandle, cx: &mut App) {
    anywhere::<CloseWindow>(shell, handle, cx, |shell, window, cx| {
        let cockpit = shell.read(cx).cockpit().clone();
        quit::request(&cockpit, window, cx);
    });
    anywhere::<Minimize>(shell, handle, cx, |_, window, _| {
        if !offscreen::is_driven() {
            window.minimize_window();
        }
    });
    anywhere::<Zoom>(shell, handle, cx, |_, window, _| window.zoom_window());
}

pub fn bind_application(cx: &mut App) {
    cx.on_action(|_: &Hide, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
    cx.on_action(|_: &OpenRepository, cx| cx.open_url(REPOSITORY));
}

fn menu(name: &'static str, items: Vec<MenuItem>) -> Menu {
    Menu {
        name: name.into(),
        items,
        disabled: false,
    }
}

pub fn menus() -> Vec<Menu> {
    vec![
        menu(
            "Usta",
            vec![
                MenuItem::action("About Usta", ShowAbout),
                MenuItem::separator(),
                MenuItem::action("Settings…", OpenSettings),
                MenuItem::action("Command Palette…", OpenPalette),
                MenuItem::separator(),
                MenuItem::os_submenu("Services", SystemMenuType::Services),
                MenuItem::separator(),
                MenuItem::action("Hide Usta", Hide),
                MenuItem::action("Hide Others", HideOthers),
                MenuItem::action("Show All", ShowAll),
                MenuItem::separator(),
                MenuItem::action("Quit Usta", Quit),
            ],
        ),
        menu(
            "Edit",
            vec![
                MenuItem::os_action("Undo", Undo, OsAction::Undo),
                MenuItem::os_action("Redo", Redo, OsAction::Redo),
                MenuItem::separator(),
                MenuItem::os_action("Cut", Cut, OsAction::Cut),
                MenuItem::os_action("Copy", Copy, OsAction::Copy),
                MenuItem::os_action("Paste", Paste, OsAction::Paste),
                MenuItem::os_action("Select All", SelectAll, OsAction::SelectAll),
            ],
        ),
        menu(
            "View",
            vec![
                MenuItem::action("Home", GoHome),
                MenuItem::separator(),
                MenuItem::action("Sidebar", ToggleSidebar),
                MenuItem::action("Commits", ToggleCommits),
                MenuItem::action("Side Panel", TogglePanel),
                MenuItem::action("Terminal", ToggleTerminal),
                MenuItem::separator(),
                MenuItem::action("Changes", ShowChanges),
                MenuItem::action("Preview", ShowPreview),
                MenuItem::action("Device Board", ShowBoard),
                MenuItem::action("Team", ShowTeam),
            ],
        ),
        menu(
            "Session",
            vec![
                MenuItem::action("New Session…", NewSession),
                MenuItem::action("Next That Needs You", NextNeedsYou),
                MenuItem::separator(),
                MenuItem::action("Stop Agent", StopAgent),
            ],
        ),
        menu(
            "Window",
            vec![
                MenuItem::action("Minimize", Minimize),
                MenuItem::action("Zoom", Zoom),
                MenuItem::separator(),
                MenuItem::action("Close Window", CloseWindow),
            ],
        ),
        menu(
            "Help",
            vec![
                MenuItem::action("Report a Problem…", ShowAbout),
                MenuItem::action("Usta on GitHub", OpenRepository),
            ],
        ),
    ]
}
