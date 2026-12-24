use ade_core::{SessionId, TaskSession};
use gpui_kit::component::input::InputState;
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, Window};

use crate::cockpit::{Cockpit, Ending};
use crate::dialogs::{Naming, Question, Weight, ask, ask_for_name};
use crate::quit;

const RENAME_TITLE: &str = "Rename session";
const RENAME: &str = "Rename";
const END: &str = "End session";
const DELETE: &str = "Delete";
const STILL_WORKING: &str = "The agent is still working.";
const FORGOTTEN: &str = "Its history leaves Usta. A copy from before an update keeps it until newer copies replace it. Claude Code's own transcript stays.";

fn named(session: &TaskSession, verb: &str) -> String {
    format!("{verb} “{}”?", session.title)
}

pub(super) fn rename(cockpit: &Entity<Cockpit>, id: SessionId, window: &mut Window, cx: &mut App) {
    let Some(session) = cockpit.read(cx).known_session(id) else {
        return;
    };
    let title = session.title.clone();
    let field = cx.new(|cx| InputState::new(window, cx).default_value(title));
    let naming = Naming {
        title: RENAME_TITLE,
        field,
        answer: RENAME,
    };
    let cockpit = cockpit.clone();
    ask_for_name(naming, window, cx, move |name, _, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.rename_session(id, name, cx));
    });
}

fn ask_to_end(ending: Ending) -> Option<String> {
    let asks = ending.working || ending.queued > 0 || ending.terminals > 1;
    asks.then(|| {
        quit::warning(&quit::Work {
            working: usize::from(ending.working),
            running: ending.terminals,
            queued: ending.queued,
            ..quit::Work::default()
        })
        .unwrap_or_else(|| STILL_WORKING.to_owned())
    })
}

pub(super) fn end(cockpit: &Entity<Cockpit>, id: SessionId, window: &mut Window, cx: &mut App) {
    let view = cockpit.read(cx);
    let Some(session) = view.known_session(id) else {
        return;
    };
    let Some(note) = ask_to_end(view.ending(id, cx)) else {
        cockpit.update(cx, |cockpit, cx| cockpit.end_session(id, cx));
        return;
    };
    let question = Question {
        title: named(&session, "End").into(),
        note: note.into(),
        answer: END,
        weight: Weight::Destructive,
    };
    let cockpit = cockpit.clone();
    ask(question, window, cx, move |_, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.end_session(id, cx));
    });
}

fn forgotten(session: &TaskSession) -> String {
    match session.slot {
        Some(slot) => format!("{FORGOTTEN} Worktree {slot} keeps its files."),
        None => FORGOTTEN.to_owned(),
    }
}

pub(super) fn delete(cockpit: &Entity<Cockpit>, id: SessionId, window: &mut Window, cx: &mut App) {
    let Some(session) = cockpit.read(cx).known_session(id) else {
        return;
    };
    let question = Question {
        title: named(&session, "Delete").into(),
        note: forgotten(&session).into(),
        answer: DELETE,
        weight: Weight::Destructive,
    };
    let cockpit = cockpit.clone();
    ask(question, window, cx, move |_, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.delete_session(id, cx));
    });
}
