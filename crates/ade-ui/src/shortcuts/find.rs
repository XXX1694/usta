use ade_core::SessionId;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::{AnyWindowHandle, App, Entity, KeyBinding, Window, actions};

use super::command::command;
use super::{Command, on};
use crate::closed::FOR_EVERYBODY;
use crate::cockpit::{CenterView, Cockpit};
use crate::session::find::{IN_THE_CHAT, WHILE_FINDING};
use crate::shell::Shell;
use crate::transcript;

actions!(
    usta,
    [
        FindInChat,
        FindNextInChat,
        FindBeforeInChat,
        ShowMcpCalls,
        CopyConversation,
        SaveConversation
    ]
);

pub(super) fn bindings() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new("cmd-f", FindInChat, None),
        KeyBinding::new("cmd-f", FindInChat, Some(IN_THE_CHAT)),
        KeyBinding::new("cmd-g", FindNextInChat, Some(WHILE_FINDING)),
        KeyBinding::new("cmd-shift-g", FindBeforeInChat, Some(WHILE_FINDING)),
    ]
}

pub(super) fn commands() -> Vec<Command> {
    vec![
        command(
            FOR_EVERYBODY,
            say::commands::find_in_the_chat,
            IconName::Search,
            say::commands::find_in_the_chat_also,
            || Box::new(FindInChat),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::mcp_calls,
            IconName::Plug,
            say::commands::mcp_calls_also,
            || Box::new(ShowMcpCalls),
        ),
        command(
            FOR_EVERYBODY,
            say::session_menu::copy_the_talk,
            IconName::Copy,
            say::session_menu::talk_also,
            || Box::new(CopyConversation),
        ),
        command(
            FOR_EVERYBODY,
            say::session_menu::save_the_talk,
            IconName::Download,
            say::session_menu::talk_also,
            || Box::new(SaveConversation),
        ),
    ]
}

type Does = fn(&Entity<Cockpit>, SessionId, &mut Window, &mut App);

fn with_the_talk(shell: &Entity<Shell>, window: &mut Window, cx: &mut App, does: Does) {
    let cockpit = shell.read(cx).cockpit().clone();
    let shown = cockpit.read(cx).selected_session();
    let talks = shown.filter(|session| session.talks_in_the_chat());
    if let Some(id) = talks.map(|session| session.id) {
        does(&cockpit, id, window, cx);
    }
}

pub(super) fn bind(shell: &Entity<Shell>, handle: AnyWindowHandle, cx: &mut App) {
    on::<FindInChat>(shell, handle, cx, |shell, window, cx| {
        let (cockpit, session) = {
            let shell = shell.read(cx);
            (shell.cockpit().clone(), shell.session().clone())
        };
        cockpit.update(cx, |cockpit, cx| cockpit.seek_a_setting(cx));
        let is_in_the_chat = session.read(cx).holds_the_keyboard(window, cx);
        if cockpit.read(cx).view() == CenterView::Session || is_in_the_chat {
            session.update(cx, |session, cx| session.finds_in_the_chat(window, cx));
        }
    });
    on::<ShowMcpCalls>(shell, handle, cx, |shell, window, cx| {
        let (cockpit, session) = {
            let shell = shell.read(cx);
            (shell.cockpit().clone(), shell.session().clone())
        };
        let shown = cockpit.read(cx).selected_session();
        let talks = shown.is_some_and(|session| session.talks_in_the_chat());
        if talks && cockpit.read(cx).view() == CenterView::Session {
            session.update(cx, |session, cx| session.shows_the_calls(window, cx));
        }
    });
    on::<CopyConversation>(shell, handle, cx, |shell, window, cx| {
        with_the_talk(shell, window, cx, transcript::copy);
    });
    on::<SaveConversation>(shell, handle, cx, |shell, window, cx| {
        with_the_talk(shell, window, cx, transcript::save);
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
