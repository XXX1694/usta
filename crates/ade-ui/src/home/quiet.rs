use std::sync::Arc;

use ade_core::{Project, TaskSession};
use chrono::{DateTime, Utc};
use gpui_kit::component::button::Button;
use gpui_kit::component::h_flex;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Entity, SharedString, Stateful, div};

use super::rows::{lane, more_lane, quiet_text, two_lines};
use crate::brands::stack_mark;
use crate::cockpit::Cockpit;
use crate::format::age;
use crate::status::status_label;
use crate::tokens::{size, space, width};
use crate::widgets::{ROW_GROUP, diff_stat};
use crate::{ids, new_session, session_menu};

const NOTHING_YET: &str = "No sessions yet";
const BEGIN: &str = "New session";
const RESUME: &str = "Resume";
const PLACE: &str = "home-project";

pub(super) fn rows(cockpit: &Entity<Cockpit>, now: DateTime<Utc>, cx: &App) -> Vec<Stateful<Div>> {
    cockpit
        .read(cx)
        .state()
        .quiet_projects()
        .into_iter()
        .map(|(project, last)| project_row(cockpit, project, last, now, cx))
        .collect()
}

fn ended(last: &TaskSession, now: DateTime<Utc>) -> String {
    match age(last.updated_at, now).as_str() {
        "now" => format!("{} now", status_label(last.agent_status)),
        age => format!("{} {age} ago", status_label(last.agent_status)),
    }
}

fn project_row(
    cockpit: &Entity<Cockpit>,
    project: &Arc<Project>,
    last: Option<&Arc<TaskSession>>,
    now: DateTime<Utc>,
    cx: &App,
) -> Stateful<Div> {
    let id = project.id;
    let resumable = last
        .map(|last| last.id)
        .filter(|last| cockpit.read(cx).can_resume(*last, cx));
    let below = quiet_text(
        last.map_or_else(
            || SharedString::from(NOTHING_YET),
            |last| SharedString::from(last.title.clone()),
        ),
        cx,
    )
    .w_full()
    .truncate();
    let (resume, begin) = (cockpit.clone(), cockpit.clone());
    let read = last.map(|last| (cockpit.clone(), last.id));
    let inner = h_flex()
        .id(last.map_or_else(
            || ids::home_project_row(id),
            |last| ids::session_menu(PLACE, last.id),
        ))
        .size_full()
        .pl(space::CARD)
        .pr(space::S3)
        .gap(space::S4)
        .child(
            h_flex()
                .flex_1()
                .min_w_0()
                .gap(space::S2)
                .child(stack_mark(project.stack.as_deref(), size::ICON, cx))
                .child(two_lines(&project.name, below)),
        )
        .children(last.map(|last| {
            let diff = last.diff;
            lane(width::LANE_DIFF).when(diff.files > 0, |lane| {
                lane.child(diff_stat(diff.added, diff.removed, false, cx))
            })
        }))
        .children(last.map(|last| {
            quiet_text(ended(last, now), cx)
                .flex_none()
                .min_w(width::LANE_ACTION)
                .text_right()
        }))
        .children(resumable.map(|last| {
            Button::new(ids::home_resume(last))
                .outline()
                .label(RESUME)
                .on_click(move |_, window, cx| {
                    resume.update(cx, |cockpit, cx| {
                        cockpit.resume_session(last, window, cx);
                    });
                })
        }))
        .when(last.is_none(), |row| {
            row.child(
                div().flex_none().child(
                    Button::new(ids::home_begin(id))
                        .outline()
                        .label(BEGIN)
                        .on_click(move |_, window, cx| {
                            new_session::open(&begin, Some(id), window, cx);
                        }),
                ),
            )
        })
        .child(more_lane(cockpit, last.map(|last| last.id), PLACE));
    h_flex()
        .id(ids::home_project(id))
        .when_some(read, |row, (cockpit, last)| {
            row.cursor_pointer().on_click(move |_, _, cx| {
                cockpit.update(cx, |cockpit, cx| cockpit.open_session(last, cx));
            })
        })
        .group(ROW_GROUP)
        .h(size::ROW_INBOX)
        .map(|row| match last {
            Some(last) => row.child(
                inner
                    .context_menu(session_menu::menu(cockpit, last.id))
                    .occlude(true),
            ),
            None => row.child(inner),
        })
}
