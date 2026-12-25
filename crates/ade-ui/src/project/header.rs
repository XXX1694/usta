use std::sync::Arc;

use ade_core::{Project, ProjectId, TaskSession};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{Context, IntoElement};

use super::ProjectView;
use crate::brands::stack_mark;
use crate::cockpit::{Cockpit, RunState};
use crate::format::home_path;
use crate::ids;
use crate::new_session;
use crate::page::{self, Leaf, Opening};
use crate::tokens::{size, space};
use crate::widgets::{Idle as _, inline_icon, mono};
use crate::words::Words as _;

const NO_SESSION: &str = "Start a session first";
const NO_COMMAND: &str = "Set a dev command first";
const NOT_APPROVED: &str = "Approve the commands first";
const RUNS: &str = "Run in the latest session";
const STOPS: &str = "Stop the app";
const AWAY: &str = "The folder is out of reach";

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
        .icon(inline_icon(icon))
        .label(label)
        .word(cx.theme().foreground, cx)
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
    leaf: Leaf,
    asked: bool,
    cx: &Context<ProjectView>,
) -> impl IntoElement {
    let logo = |size| stack_mark(project.stack.as_deref(), size, cx);
    let path = h_flex()
        .w_full()
        .gap(space::S2)
        .when(!leaf.annotated(), |line| {
            line.child(logo(size::ICON_SM.px()))
        })
        .child(
            mono(home_path(&project.root), cx)
                .min_w_0()
                .truncate()
                .text_ellipsis_middle()
                .text_color(cx.theme().muted_foreground),
        )
        .into_any_element();
    let (cockpit, id) = (view.cockpit.clone(), project.id);
    let away = cockpit.read(cx).is_out_of_reach(id);
    let begin = Button::new(ids::PROJECT_NEW_SESSION)
        .label("New session")
        .map(|begin| {
            if away {
                begin
                    .word(cx.theme().foreground, cx)
                    .tooltip(AWAY)
                    .idle(cx, true)
            } else if asked {
                begin.word(cx.theme().foreground, cx)
            } else {
                begin.commit(false, cx)
            }
        })
        .on_click(move |_, window, cx| {
            new_session::open(&cockpit, Some(id), window, cx);
        });
    let actions = h_flex()
        .gap(space::S2)
        .when(!away, |actions| actions.child(run_button(view, id, cx)))
        .child(begin);
    page::opening(
        leaf,
        Opening {
            title: project.name.clone().into(),
            sign: Some(logo(size::LOGO.px())),
            under: Some(path),
            actions: Some(actions.into_any_element()),
        },
    )
}
