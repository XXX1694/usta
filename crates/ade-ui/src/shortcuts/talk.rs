use ade_core::Ability;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::WindowExt as _;
use gpui_kit::{AnyWindowHandle, App, Entity, KeyBinding, actions};

use super::command::command;
use super::{Command, anywhere, on};
use crate::closed::{FOR_EVERYBODY, Part};
use crate::shell::Shell;
use crate::voice;

actions!(usta, [ContinueApart, AskOnTheSide, Dictate]);

pub(super) fn bindings() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new("cmd-shift-l", AskOnTheSide, None),
        KeyBinding::new("cmd-d", Dictate, None),
    ]
}

pub(super) fn commands() -> Vec<Command> {
    vec![
        command(
            FOR_EVERYBODY,
            say::voice::dictate,
            IconName::Mic,
            say::voice::dictate_also,
            || Box::new(Dictate),
        ),
        command(
            Some(Part::SideTalk),
            say::side_talk::ask,
            IconName::MessageCircleQuestionMark,
            say::side_talk::ask_also,
            || Box::new(AskOnTheSide),
        )
        .needing(Ability::AnswersBeside),
        command(
            Some(Part::Fork),
            say::fork::goes_on_apart,
            IconName::Split,
            say::fork::goes_on_apart_also,
            || Box::new(ContinueApart),
        )
        .needing(Ability::GoesOnApart),
    ]
}

pub(super) fn bind(shell: &Entity<Shell>, handle: AnyWindowHandle, cx: &mut App) {
    anywhere::<Dictate>(shell, handle, cx, |shell, window, cx| {
        if voice::is_ended_from_anywhere(window, cx) || window.has_active_dialog(cx) {
            return;
        }
        let session = shell.read(cx).session().clone();
        session.update(cx, |session, cx| session.dictates(window, cx));
    });
    on::<ContinueApart>(shell, handle, cx, |shell, window, cx| {
        let session = shell.read(cx).session().clone();
        session.update(cx, |session, cx| session.continues_apart(window, cx));
    });
    on::<AskOnTheSide>(shell, handle, cx, |shell, window, cx| {
        let session = shell.read(cx).session().clone();
        session.update(cx, |session, cx| session.turns_the_side_sheet(window, cx));
    });
}
