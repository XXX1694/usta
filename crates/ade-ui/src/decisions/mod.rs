mod form;

use std::path::{Path, PathBuf};

use ade_core::{EventId, ProjectId, SessionId, TaskSession, time};
use ade_project::MadeIn;
use ade_words::{self as say, figures};
use chrono::{Datelike as _, Local, NaiveDate};
use gpui_kit::component::WindowExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{App, Entity, Window};

pub use form::DecisionForm;

use crate::closed::Part;
use crate::cockpit::Cockpit;
use crate::dialogs;

const LONGEST_TITLE: usize = 90;
pub(crate) const DAY: &str = "%Y-%m-%d";

#[derive(Clone, Debug)]
pub struct Said {
    pub project: ProjectId,
    pub root: PathBuf,
    pub is_in_a_copy: bool,
    pub made_in: MadeIn,
    pub text: String,
}

pub fn can_be_kept() -> bool {
    Part::Knowledge.is_open()
}

pub fn said_in(cockpit: &Cockpit, session: SessionId, event: EventId, text: &str) -> Option<Said> {
    let session = cockpit.known_session(session)?;
    let project = session.project_id?;
    let root = cockpit.state().project(project)?.root.clone();
    Some(Said {
        project,
        is_in_a_copy: is_a_copy(&session, &root),
        root: session.project_root.clone(),
        made_in: MadeIn {
            session: session.id.to_string(),
            event: event.to_string(),
        },
        text: text.trim().to_owned(),
    })
}

fn is_a_copy(session: &TaskSession, root: &Path) -> bool {
    session.project_root != root
}

pub fn day_of(date: &str) -> String {
    let Ok(day) = NaiveDate::parse_from_str(date, DAY) else {
        return date.to_owned();
    };
    let today = time::now().with_timezone(&Local).date_naive();
    let named = figures::day(day.month0() as usize, day.day());
    match day.year() == today.year() {
        true => named,
        false => format!("{named} {}", day.year()),
    }
}

pub fn title_of(text: &str) -> String {
    let first = crate::session::first_words(text);
    let end = first.find(['.', '!', '?']).unwrap_or(first.len());
    let title = first[..end].trim();
    match title.chars().count() > LONGEST_TITLE {
        true => title.chars().take(LONGEST_TITLE).collect(),
        false => title.to_owned(),
    }
}

pub fn ask(cockpit: &Entity<Cockpit>, said: Said, window: &mut Window, cx: &mut App) {
    let form = cx.new(|cx| DecisionForm::new(cockpit.clone(), said, window, cx));
    let title = form.read(cx).title().clone();
    window.open_dialog(cx, move |dialog, window, cx| {
        let confirmed = form.clone();
        let answers = form.update(cx, |form, cx| form.answers(cx));
        dialogs::form(dialog, say::knowledge::new_decision(), window, cx)
            .on_ok(move |_, window, cx| {
                confirmed.update(cx, |form, cx| form.save(window, cx));
                false
            })
            .child(form.clone())
            .footer(answers)
    });
    title.update(cx, |title, cx| title.focus(window, cx));
}
