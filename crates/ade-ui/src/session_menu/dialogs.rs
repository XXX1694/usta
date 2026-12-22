use ade_core::{SessionId, TaskSession};
use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::ButtonVariant;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, TestSupportExt, Window, div};

use crate::cockpit::{Cockpit, Ending};
use crate::tokens::{radius, space};
use crate::{ids, quit};

const RENAME_TITLE: &str = "Rename session";
const RENAME: &str = "Rename";
const END: &str = "End session";
const DELETE: &str = "Delete";
const STILL_WORKING: &str = "The agent is still working.";
const FORGOTTEN: &str = "Usta forgets this session and its history. \
     The conversation file of Claude Code is not touched.";

fn named(session: &TaskSession, verb: &str) -> String {
    format!("{verb} “{}”?", session.title)
}

pub(super) fn rename(cockpit: &Entity<Cockpit>, id: SessionId, window: &mut Window, cx: &mut App) {
    let Some(session) = cockpit.read(cx).known_session(id) else {
        return;
    };
    let title = session.title.clone();
    let field = cx.new(|cx| InputState::new(window, cx).default_value(title));
    let (cockpit, shown) = (cockpit.clone(), field.clone());
    window.open_alert_dialog(cx, move |alert, _, _| {
        let (cockpit, typed) = (cockpit.clone(), shown.clone());
        alert
            .rounded(radius::XL)
            .confirm()
            .title(RENAME_TITLE)
            .description(
                div()
                    .id(ids::RENAME_NAME)
                    .w_full()
                    .pt(space::S2)
                    .child(Input::new(&shown))
                    .test_support(),
            )
            .ok_text(RENAME)
            .on_ok(move |_, _, cx| {
                let name = typed.read(cx).value();
                cockpit.update(cx, |cockpit, cx| cockpit.rename_session(id, &name, cx));
                true
            })
    });
    window.defer(cx, move |window, cx| {
        field.update(cx, |field, cx| {
            field.focus(window, cx);
            field.select_all(window, cx);
        });
    });
}

fn ask_to_end(ending: Ending) -> Option<String> {
    let asks = ending.working || ending.queued > 0 || ending.terminals > 1;
    asks.then(|| {
        quit::warning(usize::from(ending.working), ending.terminals, ending.queued)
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
    let title = named(&session, "End");
    let cockpit = cockpit.clone();
    window.open_alert_dialog(cx, move |alert, _, _| {
        let cockpit = cockpit.clone();
        alert
            .rounded(radius::XL)
            .confirm()
            .title(title.clone())
            .description(note.clone())
            .ok_text(END)
            .ok_variant(ButtonVariant::Danger)
            .on_ok(move |_, _, cx| {
                cockpit.update(cx, |cockpit, cx| cockpit.end_session(id, cx));
                true
            })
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
    let (title, note) = (named(&session, "Delete"), forgotten(&session));
    let cockpit = cockpit.clone();
    window.open_alert_dialog(cx, move |alert, _, _| {
        let cockpit = cockpit.clone();
        alert
            .rounded(radius::XL)
            .confirm()
            .title(title.clone())
            .description(note.clone())
            .ok_text(DELETE)
            .ok_variant(ButtonVariant::Danger)
            .on_ok(move |_, _, cx| {
                cockpit.update(cx, |cockpit, cx| cockpit.delete_session(id, cx));
                true
            })
    });
}
