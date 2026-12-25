use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::{AnyWindowHandle, App, Entity, KeyBinding, actions};

use super::command::command;
use super::{Command, in_cockpit, on};
use crate::closed::FOR_EVERYBODY;
use crate::cockpit::Half;
use crate::shell::Shell;

actions!(
    usta,
    [OpenBeside, CloseColumn, ToTheLeft, ToTheRight, PanelApart]
);

pub(super) fn bindings() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new("cmd-\\", OpenBeside, None),
        KeyBinding::new("cmd-shift-\\", CloseColumn, None),
        KeyBinding::new("cmd-alt-left", ToTheLeft, None),
        KeyBinding::new("cmd-alt-right", ToTheRight, None),
    ]
}

pub(super) fn commands() -> [Command; 5] {
    [
        command(
            FOR_EVERYBODY,
            say::columns::open_beside,
            IconName::Columns2,
            say::columns::open_beside_also,
            || Box::new(OpenBeside),
        ),
        command(
            FOR_EVERYBODY,
            say::columns::close,
            IconName::Square,
            say::columns::close_also,
            || Box::new(CloseColumn),
        ),
        command(
            FOR_EVERYBODY,
            say::columns::to_the_left,
            IconName::ArrowLeft,
            say::columns::to_the_left_also,
            || Box::new(ToTheLeft),
        ),
        command(
            FOR_EVERYBODY,
            say::columns::to_the_right,
            IconName::ArrowRight,
            say::columns::to_the_right_also,
            || Box::new(ToTheRight),
        ),
        command(
            FOR_EVERYBODY,
            say::columns::panel_in_a_window,
            IconName::AppWindow,
            say::columns::panel_in_a_window_also,
            || Box::new(PanelApart),
        ),
    ]
}

pub(super) fn bind(shell: &Entity<Shell>, handle: AnyWindowHandle, cx: &mut App) {
    in_cockpit::<OpenBeside>(shell, handle, cx, |cockpit, _, cx| {
        cockpit.open_the_last_beside(cx);
    });
    in_cockpit::<CloseColumn>(shell, handle, cx, |cockpit, _, cx| {
        cockpit.close_this_column(cx);
    });
    on::<PanelApart>(shell, handle, cx, |shell, window, cx| {
        shell.update(cx, |shell, cx| shell.turn_the_panel_apart(window, cx));
    });
    on::<ToTheLeft>(shell, handle, cx, |shell, window, cx| {
        shell.update(cx, |shell, cx| shell.turn_to(Half::Left, window, cx));
    });
    on::<ToTheRight>(shell, handle, cx, |shell, window, cx| {
        shell.update(cx, |shell, cx| shell.turn_to(Half::Right, window, cx));
    });
}
