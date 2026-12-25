use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::{Action, AnyWindowHandle, App, Entity, KeyBinding, actions};

use super::command::command;
use super::{Command, in_cockpit, on};
use crate::closed::FOR_EVERYBODY;
use crate::shell::Shell;
use crate::toasts::{self, Toast};

actions!(
    usta,
    [
        SearchSessions,
        RunProject,
        StopProject,
        NewTerminal,
        ShowAgentTerminal,
        AddFiles,
        GoToSession1,
        GoToSession2,
        GoToSession3,
        GoToSession4,
        GoToSession5,
        GoToSession6,
        GoToSession7,
        GoToSession8,
        GoToSession9
    ]
);

pub(super) fn commands() -> Vec<Command> {
    vec![
        command(
            FOR_EVERYBODY,
            say::commands::search_sessions,
            IconName::Search,
            say::commands::search_sessions_also,
            || Box::new(SearchSessions),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::first_session,
            IconName::ArrowUpToLine,
            say::commands::first_session_also,
            || Box::new(GoToSession1),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::run_project,
            IconName::Play,
            say::commands::run_project_also,
            || Box::new(RunProject),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::stop_project,
            IconName::Square,
            say::commands::stop_project_also,
            || Box::new(StopProject),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::new_terminal,
            IconName::SquareTerminal,
            say::commands::new_terminal_also,
            || Box::new(NewTerminal),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::add_files,
            IconName::Paperclip,
            say::commands::add_files_also,
            || Box::new(AddFiles),
        ),
        command(
            FOR_EVERYBODY,
            say::commands::agent_terminal,
            IconName::Bot,
            say::commands::agent_terminal_also,
            || Box::new(ShowAgentTerminal),
        ),
    ]
}

pub(super) fn bindings() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new("cmd-shift-p", super::OpenPalette, None),
        KeyBinding::new("cmd-p", super::OpenPalette, None),
        KeyBinding::new("cmd-shift-]", super::NextSession, None),
        KeyBinding::new("cmd-shift-[", super::PreviousSession, None),
        KeyBinding::new("cmd-shift-f", SearchSessions, None),
        KeyBinding::new("cmd-r", RunProject, None),
        KeyBinding::new("cmd-.", StopProject, None),
        KeyBinding::new("ctrl-shift-`", NewTerminal, None),
        KeyBinding::new("cmd-u", AddFiles, None),
        KeyBinding::new("cmd-1", GoToSession1, None),
        KeyBinding::new("cmd-2", GoToSession2, None),
        KeyBinding::new("cmd-3", GoToSession3, None),
        KeyBinding::new("cmd-4", GoToSession4, None),
        KeyBinding::new("cmd-5", GoToSession5, None),
        KeyBinding::new("cmd-6", GoToSession6, None),
        KeyBinding::new("cmd-7", GoToSession7, None),
        KeyBinding::new("cmd-8", GoToSession8, None),
        KeyBinding::new("cmd-9", GoToSession9, None),
    ]
}

fn go_to<A: Action>(shell: &Entity<Shell>, handle: AnyWindowHandle, place: usize, cx: &mut App) {
    in_cockpit::<A>(shell, handle, cx, move |cockpit, _, cx| {
        cockpit.open_listed(place, cx);
    });
}

pub(super) fn bind(shell: &Entity<Shell>, handle: AnyWindowHandle, cx: &mut App) {
    on::<SearchSessions>(shell, handle, cx, |shell, window, cx| {
        let cockpit = shell.read(cx).cockpit().clone();
        cockpit.update(cx, |cockpit, cx| cockpit.show_sidebar(cx));
        let sidebar = shell.read(cx).sidebar().clone();
        sidebar.update(cx, |sidebar, cx| sidebar.focus_search(window, cx));
    });
    in_cockpit::<RunProject>(shell, handle, cx, |cockpit, window, cx| {
        cockpit.run_project(window, cx);
    });
    in_cockpit::<StopProject>(shell, handle, cx, |cockpit, _, cx| {
        cockpit.stop_project(cx);
    });
    in_cockpit::<NewTerminal>(shell, handle, cx, |cockpit, window, cx| {
        cockpit.new_terminal(window, cx);
    });
    on::<AddFiles>(shell, handle, cx, |shell, window, cx| {
        let session = shell.read(cx).session().clone();
        session.update(cx, |session, cx| session.attach(window, cx));
    });
    on::<ShowAgentTerminal>(shell, handle, cx, |shell, window, cx| {
        let cockpit = shell.read(cx).cockpit().clone();
        if !cockpit.update(cx, |cockpit, cx| cockpit.open_agent_terminal(window, cx)) {
            toasts::push(
                Toast::info(say::commands::no_agent()).key("no-agent"),
                window,
                cx,
            );
        }
    });
    go_to::<GoToSession1>(shell, handle, 0, cx);
    go_to::<GoToSession2>(shell, handle, 1, cx);
    go_to::<GoToSession3>(shell, handle, 2, cx);
    go_to::<GoToSession4>(shell, handle, 3, cx);
    go_to::<GoToSession5>(shell, handle, 4, cx);
    go_to::<GoToSession6>(shell, handle, 5, cx);
    go_to::<GoToSession7>(shell, handle, 6, cx);
    go_to::<GoToSession8>(shell, handle, 7, cx);
    go_to::<GoToSession9>(shell, handle, 8, cx);
}
