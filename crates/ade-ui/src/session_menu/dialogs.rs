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

pub(super) fn end(cockpit: &Entity<Cockpit>, id: SessionId, window: &mut Window, cx: &mut App) {
    let view = cockpit.read(cx);
    let Some(session) = view.known_session(id) else {
        return;
    };
    match ask_to_end(view.ending(id, cx)) {
        Some(work) => ask_and_end(cockpit, &session, Some(work), After::Stays, window, cx),
        None => After::Stays.ends(cockpit, id, cx),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum After {
    Stays,
    IsPutAway,
}

impl After {
    fn ends(self, cockpit: &Entity<Cockpit>, id: SessionId, cx: &mut App) {
        cockpit.update(cx, |cockpit, cx| {
            cockpit.end_session(id, cx);
            if self == After::IsPutAway {
                cockpit.archive_session(id, true, cx);
            }
        });
    }
}

pub(crate) fn end_and_put_away(
    cockpit: &Entity<Cockpit>,
    id: SessionId,
    window: &mut Window,
    cx: &mut App,
) {
    let view = cockpit.read(cx);
    let Some(session) = view.known_session(id) else {
        return;
    };
    match ask_to_end(view.ending(id, cx)) {
        Some(work) => ask_and_end(cockpit, &session, Some(work), After::IsPutAway, window, cx),
        None => After::IsPutAway.ends(cockpit, id, cx),
    }
}

pub fn what_stays(cockpit: &Cockpit, id: SessionId) -> &'static str {
    match cockpit.returns(id) {
        true => say::session_menu::conversation_stays(),
        false => say::session_menu::files_stay(),
    }
}

pub(crate) fn end_after_a_question(
    cockpit: &Entity<Cockpit>,
    id: SessionId,
    window: &mut Window,
    cx: &mut App,
) {
    let view = cockpit.read(cx);
    let Some(session) = view.known_session(id) else {
        return;
    };
    let work = ask_to_end(view.ending(id, cx));
    ask_and_end(cockpit, &session, work, After::Stays, window, cx);
}

fn ask_and_end(
    cockpit: &Entity<Cockpit>,
    session: &TaskSession,
    work: Option<String>,
    after: After,
    window: &mut Window,
    cx: &mut App,
) {
    let id = session.id;
    let stays = what_stays(cockpit.read(cx), id);
    let note = match work {
        Some(work) => format!("{work} {stays}"),
        None => stays.to_owned(),
    };
    let question = Question {
        title: say::session_menu::end_title(session.shown_title()).into(),
        note: note.into(),
        answer: say::commands::end_session(),
        weight: Weight::Destructive,
    };
    let cockpit = cockpit.clone();
    ask(question, window, cx, move |_, cx| {
        after.ends(&cockpit, id, cx)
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
        title: say::session_menu::delete_title(session.shown_title()).into(),
        note: forgotten(&session).into(),
        answer: say::session_menu::deletes(),
        weight: Weight::Destructive,
    };
    let cockpit = cockpit.clone();
    ask(question, window, cx, move |_, cx| {
        cockpit.update(cx, |cockpit, cx| cockpit.delete_session(id, cx));
    });
}
