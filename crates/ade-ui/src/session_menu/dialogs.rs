use ade_core::{SessionId, TaskSession};
use ade_words as say;
use gpui_kit::component::input::InputState;
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, Window};

use crate::cockpit::{Cockpit, Ending};
use crate::dialogs::{Naming, Question, Weight, ask, ask_for_name};
use crate::quit;

pub(super) fn rename(cockpit: &Entity<Cockpit>, id: SessionId, window: &mut Window, cx: &mut App) {
    let Some(session) = cockpit.read(cx).known_session(id) else {
        return;
    };
    let title = session.title.clone();
    let field = cx.new(|cx| InputState::new(window, cx).default_value(title));
    let naming = Naming {
        title: say::session_menu::rename_title(),
        field,
        answer: say::session_menu::renames(),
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
        .unwrap_or_else(|| say::session_menu::still_working().to_owned())
    })
}

pub(crate) fn end(cockpit: &Entity<Cockpit>, id: SessionId, window: &mut Window, cx: &mut App) {
    let view = cockpit.read(cx);
    let Some(session) = view.known_session(id) else {
        return;
    };
    let Some(note) = ask_to_end(view.ending(id, cx)) else {
        cockpit.update(cx, |cockpit, cx| cockpit.end_session(id, cx));
        return;
    };
    let question = Question {
        title: say::session_menu::end_title(&session.title).into(),
        note: note.into(),
        answer: say::commands::end_session(),
        weight: Weight::Destructive,
    };
    let cockpit = cockpit.clone();
    ask(question, window, cx, move |_, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.end_session(id, cx));
    });
}

fn forgotten(session: &TaskSession) -> String {
    match session.slot {
        Some(slot) => [
            say::session_menu::forgotten(),
            &say::session_menu::keeps_its_files(slot),
        ]
        .join(" "),
        None => say::session_menu::forgotten().to_owned(),
    }
}

pub(super) fn delete(cockpit: &Entity<Cockpit>, id: SessionId, window: &mut Window, cx: &mut App) {
    let Some(session) = cockpit.read(cx).known_session(id) else {
        return;
    };
    let question = Question {
        title: say::session_menu::delete_title(&session.title).into(),
        note: forgotten(&session).into(),
        answer: say::session_menu::deletes(),
        weight: Weight::Destructive,
    };
    let cockpit = cockpit.clone();
    ask(question, window, cx, move |_, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.delete_session(id, cx));
    });
}
