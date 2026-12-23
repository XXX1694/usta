use std::sync::Arc;

use ade_core::{AgentStatus, Project, ProjectId, TaskSession};
use chrono::{DateTime, Utc};
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Entity, SharedString, TestSupportExt, Window, div};

use super::keys::{Keys, Spot};
use super::leaf::{Leaf, progress_rule};
use super::rows::{beside, entry_frame, headed, more_lane, quiet_text};
use crate::brands::stack_mark;
use crate::cockpit::{Cockpit, nothing_was_said};
use crate::fault::sign_in_a_list;
use crate::format::age;
use crate::status::status_label;
use crate::tokens::{Type, leaf as paper, size, space};
use crate::widgets::diff_stat;
use crate::words::Words as _;
use crate::{ids, new_session, session_menu};

pub(super) const TITLE: &str = "Projects";
const NOTHING_YET: &str = "No sessions yet";
const BEGIN: &str = "New session";
const RESUME: &str = "Resume";
const MEND: &str = "Repair";
const NOT_STARTED: &str = "Not started";
const PLACE: &str = "home-project";

pub(super) fn listed(cockpit: &Entity<Cockpit>, cx: &App) -> Vec<ProjectId> {
    let quiet = cockpit.read(cx).state().quiet_projects();
    quiet.into_iter().map(|(project, _)| project.id).collect()
}

pub(super) fn rows(
    cockpit: &Entity<Cockpit>,
    keys: &Keys,
    leaf: Leaf,
    now: DateTime<Utc>,
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    let quiet: Vec<(Arc<Project>, Option<Arc<TaskSession>>)> = cockpit
        .read(cx)
        .state()
        .quiet_projects()
        .into_iter()
        .map(|(project, last)| (Arc::clone(project), last.cloned()))
        .collect();
    quiet
        .iter()
        .enumerate()
        .map(|(at, (project, last))| {
            let title = (at == 0).then_some(TITLE);
            let row = Quiet {
                project,
                last: last.as_ref(),
                title,
            };
            project_row(cockpit, keys, row, leaf, now, window, cx).into_any_element()
        })
        .collect()
}

struct Quiet<'a> {
    project: &'a Arc<Project>,
    last: Option<&'a Arc<TaskSession>>,
    title: Option<&'static str>,
}

fn ended(last: &TaskSession, now: DateTime<Utc>) -> String {
    let age = age(last.updated_at, now);
    let is_now = age == "now";
    match &last.trouble {
        Some(trouble) if last.agent_status == AgentStatus::Failed => {
            let brief = trouble.cause.brief();
            return match is_now {
                true => brief.to_owned(),
                false => format!("{brief}, {age} ago"),
            };
        }
        _ if nothing_was_said(last) => return NOT_STARTED.to_owned(),
        _ => {}
    }
    let how = status_label(last.agent_status);
    match is_now {
        true => format!("{how} now"),
        false => format!("{how} {age} ago"),
    }
}

fn project_row(
    cockpit: &Entity<Cockpit>,
    keys: &Keys,
    row: Quiet<'_>,
    leaf: Leaf,
    now: DateTime<Utc>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let Quiet {
        project,
        last,
        title,
    } = row;
    let id = project.id;
    let (quiet, ink) = (cx.theme().muted_foreground, cx.theme().foreground);
    let fault = cockpit
        .read(cx)
        .fault_of_project(id)
        .filter(|fault| fault.waits);
    let resumable = last
        .filter(|_| fault.is_none())
        .map(|last| last.id)
        .filter(|last| cockpit.read(cx).can_resume(*last, cx));
    let below = div()
        .flex_1()
        .min_w_0()
        .truncate()
        .type_living()
        .text_color(quiet)
        .child(match (&fault, last) {
            (Some(fault), _) => SharedString::from(fault.headline().to_owned()),
            (None, Some(last)) => SharedString::from(last.title.clone()),
            (None, None) => SharedString::from(NOTHING_YET),
        });
    let (resume, begin) = (cockpit.clone(), cockpit.clone());
    let spot = Spot::Project(id);
    let here = keys.is_here(spot, cx);
    let shown = last.map(|last| last.id);
    let inner = match shown {
        Some(last) => {
            let read = cockpit.clone();
            let press = move |_: &mut Window, cx: &mut App| {
                read.update(cx, |cockpit, cx| cockpit.open_session(last, cx));
            };
            let line = v_flex().id(ids::session_menu(PLACE, last));
            keys.walkable(line, spot, project.name.clone().into(), press, cx)
        }
        None => keys.sighted(v_flex().id(ids::home_project_row(id)), spot, cx),
    };
    let first = h_flex()
        .relative()
        .w_full()
        .h(size::HEADLINE)
        .gap(space::S2)
        .child(match &fault {
            Some(fault) => sign_in_a_list(ids::GROUND_ON_HOME, fault, cx),
            None => stack_mark(project.stack.as_deref(), size::ICON, cx),
        })
        .child(headed(&project.name))
        .children(resumable.map(|last| {
            Button::new(ids::home_resume(last))
                .label(RESUME)
                .word(ink, cx)
                .tab_stop(here)
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    resume.update(cx, |cockpit, cx| {
                        cockpit.resume_session(last, window, cx);
                    });
                })
        }))
        .when(fault.is_some(), |row| {
            let mender = cockpit.clone();
            row.child(
                Button::new(ids::home_mend(id))
                    .label(MEND)
                    .word(ink, cx)
                    .tab_stop(here)
                    .on_click(move |_, _, cx| {
                        cx.stop_propagation();
                        mender.update(cx, |cockpit, cx| cockpit.open_project(id, cx));
                    }),
            )
        })
        .when(last.is_none() && fault.is_none(), |row| {
            row.child(
                div().flex_none().child(
                    keys.button(
                        spot,
                        Button::new(ids::home_begin(id))
                            .label(BEGIN)
                            .word(ink, cx)
                            .on_click(move |_, window, cx| {
                                new_session::open(&begin, Some(id), window, cx);
                            }),
                        cx,
                    ),
                ),
            )
        });
    let second = h_flex()
        .w_full()
        .gap(space::S4)
        .child(below)
        .children(last.map(|last| quiet_text(ended(last, now), cx).flex_none()))
        .children(
            last.filter(|last| last.diff.files > 0)
                .map(|last| diff_stat(last.diff.added, last.diff.removed, false, cx)),
        );
    let inner = inner
        .w_full()
        .py(paper::ENTRY)
        .child(first)
        .child(second)
        .children(more_lane(
            cockpit,
            shown,
            PLACE,
            keys.acts(spot, window, cx),
        ))
        .test_support();
    let (menu, opened) = (cockpit.clone(), cockpit.clone());
    let frame = entry_frame(ids::home_project(id), keys, spot, window, cx)
        .when_some(shown, |row, last| {
            row.cursor_pointer().on_click(move |_, _, cx| {
                opened.update(cx, |cockpit, cx| cockpit.open_session(last, cx));
            })
        })
        .map(|row| match last {
            Some(last) => row.child(
                keys.stop(spot, inner, cx)
                    .context_menu(session_menu::menu(&menu, last.id))
                    .occlude(true),
            ),
            None => row.child(inner),
        })
        .test_support();
    let notes = beside(title.map(|title| (title, quiet)), None, cx).pt(paper::ENTRY);
    leaf.row(
        Some(notes),
        v_flex()
            .w_full()
            .child(frame)
            .child(progress_rule(None, false, cx)),
    )
}

#[cfg(test)]
mod tests {
    use ade_core::{Cause, Trouble};
    use chrono::TimeDelta;

    use super::*;

    #[test]
    fn a_trouble_is_not_run_together_with_its_time() {
        let mut last = TaskSession::new("Totals", "fix the total", "/work/shop");
        last.agent_status = AgentStatus::Failed;
        last.trouble = Some(Trouble::new(Cause::Cut));
        let after = |minutes| last.updated_at + TimeDelta::minutes(minutes);
        assert_eq!(ended(&last, after(0)), "Usta closed while it worked");
        assert_eq!(
            ended(&last, after(5)),
            "Usta closed while it worked, 5m ago"
        );
    }

    #[test]
    fn a_plain_end_keeps_its_time_beside_it() {
        let mut last = TaskSession::new("Totals", "fix the total", "/work/shop");
        last.agent_status = AgentStatus::Failed;
        let after = |minutes| last.updated_at + TimeDelta::minutes(minutes);
        assert_eq!(ended(&last, after(0)), "Failed now");
        assert_eq!(ended(&last, after(5)), "Failed 5m ago");
    }
}
