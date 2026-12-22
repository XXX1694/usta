use std::sync::Arc;

use ade_core::{Project, ProjectId, TaskSession};
use chrono::{DateTime, Utc};
use gpui_kit::component::button::Button;
use gpui_kit::component::h_flex;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, Entity, SharedString, Stateful, TestSupportExt, Window, div};

use super::keys::{Keys, Spot};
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

pub(super) fn listed(cockpit: &Entity<Cockpit>, cx: &App) -> Vec<ProjectId> {
    let quiet = cockpit.read(cx).state().quiet_projects();
    quiet.into_iter().map(|(project, _)| project.id).collect()
}

pub(super) fn rows(
    cockpit: &Entity<Cockpit>,
    keys: &Keys,
    now: DateTime<Utc>,
    window: &Window,
    cx: &App,
) -> Vec<Stateful<Div>> {
    cockpit
        .read(cx)
        .state()
        .quiet_projects()
        .into_iter()
        .map(|(project, last)| project_row(cockpit, keys, project, last, now, window, cx))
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
    keys: &Keys,
    project: &Arc<Project>,
    last: Option<&Arc<TaskSession>>,
    now: DateTime<Utc>,
    window: &Window,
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
    let spot = Spot::Project(id);
    let (here, near) = (keys.is_here(spot, cx), keys.is_near(spot, window, cx));
    let shown = last.map(|last| last.id);
    let inner = match shown {
        Some(last) => {
            let read = cockpit.clone();
            let press = move |_: &mut Window, cx: &mut App| {
                read.update(cx, |cockpit, cx| cockpit.open_session(last, cx));
            };
            let line = h_flex().id(ids::session_menu(PLACE, last));
            keys.walkable(line, spot, project.name.clone().into(), press, cx)
        }
        None => keys.sighted(h_flex().id(ids::home_project_row(id)), spot, cx),
    };
    let inner = inner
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
                .tab_stop(here)
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    resume.update(cx, |cockpit, cx| {
                        cockpit.resume_session(last, window, cx);
                    });
                })
        }))
        .when(last.is_none(), |row| {
            row.child(
                div().flex_none().child(
                    keys.button(
                        spot,
                        Button::new(ids::home_begin(id))
                            .outline()
                            .label(BEGIN)
                            .on_click(move |_, window, cx| {
                                new_session::open(&begin, Some(id), window, cx);
                            }),
                        cx,
                    ),
                ),
            )
        })
        .child(more_lane(cockpit, shown, PLACE, near))
        .test_support();
    h_flex()
        .id(ids::home_project(id))
        .when(shown.is_some(), |row| row.cursor_pointer())
        .group(ROW_GROUP)
        .h(size::ROW_INBOX)
        .map(|row| match last {
            Some(last) => row.child(
                keys.stop(spot, inner, cx)
                    .context_menu(session_menu::menu(cockpit, last.id))
                    .occlude(true),
            ),
            None => row.child(inner),
        })
}
