use ade_words as say;
use gpui_kit::{App, Entity, Window};

use super::SessionView;
use super::slash::CLEAR;
use crate::dialogs::{Question, Weight, ask};
use crate::toasts::{self, Toast};

pub fn confirm(view: Entity<SessionView>, goal: bool, window: &mut Window, cx: &mut App) {
    let note = match goal {
        true => say::session::clear_with_the_goal(),
        false => say::session::claude_code_forgets_all(),
    };
    let Some(session) = view.read(cx).shown else {
        return;
    };
    let question = Question {
        title: say::session::clear_conversation().into(),
        note: note.into(),
        answer: say::session::clear(),
        weight: Weight::Destructive,
    };
    ask(question, window, cx, move |window, cx| {
        let sent = view.update(cx, |view, cx| view.run_command_in(session, CLEAR.text, cx));
        if !sent {
            let toast = Toast::error(say::session::claude_code_was_not())
                .title(say::session::conversation_was_not_cleared())
                .key(CLEAR.text);
            toasts::push(toast, window, cx);
        }
    });
}
