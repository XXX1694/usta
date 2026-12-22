use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Entity, Window};

use super::SessionView;
use super::slash::CLEAR;
use crate::dialogs::{Weight, question};

const TITLE: &str = "Clear the conversation?";
const NOTE: &str =
    "Claude Code forgets everything said in this session. Files and git stay as they are.";
const WITH_GOAL: &str = " The active goal stops too.";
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
    window.open_alert_dialog(cx, move |alert, _, cx| {
        let view = view.clone();
        question(alert, TITLE, note.clone(), CONFIRM, Weight::Destructive, cx).on_ok(
            move |_, _, cx| {
                view.update(cx, |view, cx| view.run_command_in(session, CLEAR.text, cx));
                true
            },
        )
    });
}
