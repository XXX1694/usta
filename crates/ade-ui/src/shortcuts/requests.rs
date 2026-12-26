use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::{AnyWindowHandle, App, Entity, KeyBinding, actions};

use super::command::command;
use super::{Command, on};
use crate::closed::Part;
use crate::cockpit::CenterView;
use crate::shell::Shell;

actions!(usta, [PreviousRequest, NextRequest]);

pub(super) fn bindings() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new("cmd-alt-up", PreviousRequest, None),
        KeyBinding::new("cmd-alt-down", NextRequest, None),
    ]
}

pub(super) fn commands() -> Vec<Command> {
    vec![
        command(
            Some(Part::Line),
            say::line::previous_request,
            IconName::ArrowUp,
            say::line::requests_also,
            || Box::new(PreviousRequest),
        ),
        command(
            Some(Part::Line),
            say::line::next_request,
            IconName::ArrowDown,
            say::line::requests_also,
            || Box::new(NextRequest),
        ),
    ]
}

fn goes(shell: &Entity<Shell>, forward: bool, cx: &mut App) {
    let shell = shell.read(cx);
    if shell.cockpit().read(cx).view() != CenterView::Session {
        return;
    }
    let session = shell.session().clone();
    session.update(cx, |session, cx| session.goes_by_requests(forward, cx));
}

pub(super) fn bind(shell: &Entity<Shell>, handle: AnyWindowHandle, cx: &mut App) {
    on::<PreviousRequest>(shell, handle, cx, |shell, _, cx| goes(shell, false, cx));
    on::<NextRequest>(shell, handle, cx, |shell, _, cx| goes(shell, true, cx));
}
