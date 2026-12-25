use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::{App, KeyBinding, actions};

use super::command::{Command, command};
use crate::closed::FOR_EVERYBODY;
use crate::text_size;

actions!(usta, [LargerText, SmallerText, UsualText]);

pub(super) fn bindings() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new("cmd-+", LargerText, None),
        KeyBinding::new("cmd-=", LargerText, None),
        KeyBinding::new("cmd--", SmallerText, None),
        KeyBinding::new("cmd-0", UsualText, None),
    ]
}

pub(super) fn commands() -> [Command; 3] {
    [
        command(
            FOR_EVERYBODY,
            say::commands::larger_text,
            IconName::AArrowUp,
            say::commands::larger_text_also,
            || Box::new(LargerText),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::smaller_text,
            IconName::AArrowDown,
            say::commands::smaller_text_also,
            || Box::new(SmallerText),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::usual_text,
            IconName::ALargeSmall,
            say::commands::usual_text_also,
            || Box::new(UsualText),
        ),
    ]
}

pub(super) fn bind(cx: &mut App) {
    cx.on_action(|_: &LargerText, cx| cx.defer(text_size::larger));
    cx.on_action(|_: &SmallerText, cx| cx.defer(text_size::smaller));
    cx.on_action(|_: &UsualText, cx| cx.defer(text_size::usual));
}
