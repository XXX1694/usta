use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::{AnyWindowHandle, App, Entity, KeyBinding, actions};

use super::command::command;
use super::{Command, on};
use crate::closed::FOR_EVERYBODY;
use crate::cockpit::CenterView;
use crate::session::find::{IN_THE_CHAT, WHILE_FINDING};
use crate::shell::Shell;

actions!(usta, [FindInChat, FindNextInChat, FindBeforeInChat]);

pub(super) fn bindings() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new("cmd-f", FindInChat, None),
        KeyBinding::new("cmd-f", FindInChat, Some(IN_THE_CHAT)),
        KeyBinding::new("cmd-g", FindNextInChat, Some(WHILE_FINDING)),
        KeyBinding::new("cmd-shift-g", FindBeforeInChat, Some(WHILE_FINDING)),
    ]
}

pub(super) fn commands() -> Vec<Command> {
    vec![command(
        FOR_EVERYBODY,
        say::commands::find_in_the_chat,
        IconName::Search,
        say::commands::find_in_the_chat_also,
        || Box::new(FindInChat),
    )]
}

pub(super) fn bind(shell: &Entity<Shell>, handle: AnyWindowHandle, cx: &mut App) {
    on::<FindInChat>(shell, handle, cx, |shell, window, cx| {
        let (cockpit, session) = {
            let shell = shell.read(cx);
            (shell.cockpit().clone(), shell.session().clone())
        };
        let is_in_the_chat = session.read(cx).holds_the_keyboard(window, cx);
        if cockpit.read(cx).view() == CenterView::Session || is_in_the_chat {
            session.update(cx, |session, cx| session.finds_in_the_chat(window, cx));
        }
    });
    on::<FindNextInChat>(shell, handle, cx, |shell, _, cx| {
        let session = shell.read(cx).session().clone();
        session.update(cx, |session, cx| session.steps_through_the_found(1, cx));
    });
    on::<FindBeforeInChat>(shell, handle, cx, |shell, _, cx| {
        let session = shell.read(cx).session().clone();
        session.update(cx, |session, cx| session.steps_through_the_found(-1, cx));
    });
}
