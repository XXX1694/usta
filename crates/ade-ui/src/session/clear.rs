use gpui_kit::{App, Entity, Window};

use super::SessionView;
use super::slash::CLEAR;
use crate::dialogs::{Question, Weight, ask};
use crate::toasts::{self, Toast};

const TITLE: &str = "Clear the conversation?";
const NOTE: &str =
    "Claude Code forgets everything said in this session. Files and git stay as they are.";
const WITH_GOAL: &str = " The active goal stops too.";
const NOT_SENT: &str = "The conversation is not cleared";
const NOT_SENT_NOTE: &str =
    "Claude Code was not ready to take the command. Answer what it asks, then clear it again.";
const CONFIRM: &str = "Clear conversation";

pub fn confirm(view: Entity<SessionView>, goal: bool, window: &mut Window, cx: &mut App) {
    let note = if goal {
        format!("{NOTE}{WITH_GOAL}")
    } else {
        NOTE.to_owned()
    };
    let Some(session) = view.read(cx).shown else {
        return;
    };
    let question = Question {
        title: TITLE.into(),
        note: note.into(),
        answer: CONFIRM,
        weight: Weight::Destructive,
    };
    ask(question, window, cx, move |window, cx| {
        let sent = view.update(cx, |view, cx| view.run_command_in(session, CLEAR.text, cx));
        if !sent {
            let toast = Toast::error(NOT_SENT_NOTE).title(NOT_SENT).key(CLEAR.text);
            toasts::push(toast, window, cx);
        }
    });
}
