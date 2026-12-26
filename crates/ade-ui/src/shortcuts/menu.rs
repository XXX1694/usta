use ade_words as say;
use gpui_kit::component::input::{Copy, Cut, Paste, Redo, SelectAll, Undo};
use gpui_kit::{
    AnyWindowHandle, App, Entity, KeyBinding, Menu, MenuItem, OsAction, SystemMenuType, actions,
};

use super::code::ToggleCode;
use super::text::{LargerText, SmallerText, UsualText};
use super::{
    GoHome, LookForUpdate, NewSession, NewTask, NextNeedsYou, OpenPalette, OpenSettings,
    PointAtElement, Quit, ShowAbout, ShowBoard, ShowChanges, ShowPreview, ShowTeam, ShowVersions,
    StopAgent, ToggleBar, ToggleCommits, TogglePanel, ToggleSidebar, ToggleTerminal, anywhere,
};
use crate::closed;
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
    super::text::bind(cx);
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
    closed::open_menus(vec![
        menu(
            "Usta",
            vec![
                MenuItem::action(say::menu::about(), ShowVersions),
                MenuItem::action(say::menu::update(), LookForUpdate),
                MenuItem::separator(),
                MenuItem::action(say::menu::settings(), OpenSettings),
                MenuItem::action(say::menu::command_palette(), OpenPalette),
                MenuItem::separator(),
                MenuItem::os_submenu(say::menu::services(), SystemMenuType::Services),
                MenuItem::separator(),
                MenuItem::action(say::menu::hide(), Hide),
                MenuItem::action(say::menu::hide_others(), HideOthers),
                MenuItem::action(say::menu::show_all(), ShowAll),
                MenuItem::separator(),
                MenuItem::action(say::menu::quit(), Quit),
            ],
        ),
        menu(
            say::menu::edit(),
            vec![
                MenuItem::os_action(say::menu::undo(), Undo, OsAction::Undo),
                MenuItem::os_action(say::menu::redo(), Redo, OsAction::Redo),
                MenuItem::separator(),
                MenuItem::os_action(say::menu::cut(), Cut, OsAction::Cut),
                MenuItem::os_action(say::menu::copy(), Copy, OsAction::Copy),
                MenuItem::os_action(say::menu::paste(), Paste, OsAction::Paste),
                MenuItem::os_action(say::menu::select_all(), SelectAll, OsAction::SelectAll),
            ],
        ),
        menu(
            say::menu::view(),
            vec![
                MenuItem::action(say::menu::home(), GoHome),
                MenuItem::separator(),
                MenuItem::action(say::menu::larger_text(), LargerText),
                MenuItem::action(say::menu::smaller_text(), SmallerText),
                MenuItem::action(say::menu::usual_text(), UsualText),
                MenuItem::separator(),
                MenuItem::action(say::menu::sidebar(), ToggleSidebar),
                MenuItem::action(say::menu::commits(), ToggleCommits),
                MenuItem::action(say::menu::side_panel(), TogglePanel),
                MenuItem::action(say::menu::terminal(), ToggleTerminal),
                MenuItem::action(say::commands::hide_or_show_the_bar(), ToggleBar),
                MenuItem::separator(),
                MenuItem::action(say::menu::changes(), ShowChanges),
                MenuItem::action(say::commands::code(), ToggleCode),
                MenuItem::action(say::menu::preview(), ShowPreview),
                MenuItem::action(say::point::point_at_an_element(), PointAtElement),
                MenuItem::action(say::menu::device_board(), ShowBoard),
                MenuItem::action(say::menu::team(), ShowTeam),
            ],
        ),
        menu(
            say::menu::session(),
            vec![
                MenuItem::action(say::menu::new_session(), NewSession),
                MenuItem::action(say::queue::new_task(), NewTask),
                MenuItem::action(say::menu::next_needs_you(), NextNeedsYou),
                MenuItem::separator(),
                MenuItem::action(say::menu::stop_agent(), StopAgent),
            ],
        ),
        menu(
            say::menu::window(),
            vec![
                MenuItem::action(say::menu::minimize(), Minimize),
                MenuItem::action(say::menu::zoom(), Zoom),
                MenuItem::separator(),
                MenuItem::action(say::menu::close_window(), CloseWindow),
            ],
        ),
        menu(
            say::menu::help(),
            vec![
                MenuItem::action(say::menu::report_a_problem(), ShowAbout),
                MenuItem::action(say::menu::on_github(), OpenRepository),
            ],
        ),
    ])
}
