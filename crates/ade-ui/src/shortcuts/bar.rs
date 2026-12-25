use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::{AnyWindowHandle, App, Entity, KeyBinding, actions};

use super::command::command;
use super::{Command, on};
use crate::closed::FOR_EVERYBODY;
use crate::shell::Shell;
use crate::{bar, prefs};

actions!(usta, [ShowBar, ToggleBar]);

pub(super) fn bindings() -> Vec<KeyBinding> {
    vec![KeyBinding::new("f6", ShowBar, None)]
}

pub(super) fn commands() -> [Command; 2] {
    [
        command(
            FOR_EVERYBODY,
            say::commands::status_bar,
            IconName::PanelBottom,
            say::commands::status_bar_also,
            || Box::new(ShowBar),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::hide_or_show_the_bar,
            IconName::PanelBottomClose,
            say::commands::hide_or_show_the_bar_also,
            || Box::new(ToggleBar),
        ),
    ]
}

pub(super) fn bind(shell: &Entity<Shell>, handle: AnyWindowHandle, cx: &mut App) {
    on::<ShowBar>(shell, handle, cx, |shell, window, cx| {
        bar::shows(true, cx);
        let bar = shell.read(cx).bar().clone();
        bar.update(cx, |bar, cx| bar.takes_the_keyboard(window, cx));
    });
    on::<ToggleBar>(shell, handle, cx, |_, _, cx| {
        let is_shown = prefs::read(cx).status_bar;
        bar::shows(!is_shown, cx);
    });
}
