use std::sync::Arc;

use ade_core::{Project, ProjectId, TaskSession};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement};

use super::ProjectView;
use crate::brands::stack_tile;
use crate::cockpit::{Cockpit, RunState};
use crate::format::home_path;
use crate::ids;
use crate::new_session;
use crate::page;
use crate::tokens::{size, space};
use crate::widgets::{Idle as _, mono};

const NO_SESSION: &str = "Start a session first: the app runs in its terminal";
const NO_COMMAND: &str = "Set a dev command first";
const NOT_APPROVED: &str = "Approve the commands first";
const RUNS: &str = "Run the app in the latest session of this project";
const STOPS: &str = "Stop the running app";

fn latest(cockpit: &Cockpit, project: ProjectId) -> Option<&Arc<TaskSession>> {
    cockpit
        .state()
        .sessions()
        .iter()
        .filter(|session| session.project_id == Some(project) && session.is_active())
        .max_by_key(|session| session.updated_at)
}

fn run_button(view: &ProjectView, project: ProjectId, cx: &Context<ProjectView>) -> Button {
    let cockpit = view.cockpit.read(cx);
    let session = latest(cockpit, project).map(|session| session.id);
    let state = session.map(|session| cockpit.run_state(session, cx));
    let running = matches!(state, Some(RunState::Running(_)));
    let ready = running || matches!(state, Some(RunState::Idle(_)));
    let hint = match &state {
        None => NO_SESSION,
        Some(RunState::NoCommand) => NO_COMMAND,
        Some(RunState::Unreviewed) => NOT_APPROVED,
        Some(RunState::Idle(_)) => RUNS,
        Some(RunState::Running(_)) => STOPS,
    };
    let (icon, label) = if running {
        (IconName::Square, "Stop")
    } else {
        (IconName::Play, "Run")
    };
    let target = view.cockpit.clone();
    Button::new(ids::PROJECT_RUN)
        .outline()
        .icon(icon)
        .label(label)
        .tooltip(hint)
        .idle(cx, !ready)
        .on_click(move |_, window, cx| {
            let Some(session) = session else {
                return;
            };
            target.update(cx, |cockpit, cx| {
                if running {
                    cockpit.stop_dev(session, cx);
                } else {
                    cockpit.open_session(session, cx);
                    cockpit.run_dev(session, window, cx);
                }
            });
        })
}

pub(super) fn header(
    view: &ProjectView,
    project: &Project,
    cx: &Context<ProjectView>,
) -> impl IntoElement {
    let path = mono(home_path(&project.root), cx)
        .truncate()
        .text_color(cx.theme().muted_foreground)
        .into_any_element();
    let (cockpit, id) = (view.cockpit.clone(), project.id);
    h_flex()
        .w_full()
        .gap(space::S4)
        .child(stack_tile(
            project.stack.as_deref(),
            size::TILE,
            size::LOGO,
            cx,
        ))
        .child(page::title(project.name.clone(), Some(path)))
        .child(
            h_flex()
                .flex_none()
                .gap(space::S2)
                .child(run_button(view, id, cx))
                .child(
                    Button::new(ids::PROJECT_NEW_SESSION)
                        .primary()
                        .label("New session")
                        .on_click(move |_, window, cx| {
                            new_session::open(&cockpit, Some(id), window, cx);
                        }),
                ),
        )
}
