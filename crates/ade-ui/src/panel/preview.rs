use std::sync::Arc;

use ade_core::{SessionId, Surface, TaskSession, TraceEvent, TracePayload};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::{ActiveTheme, Sizable, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, SharedString, TestSupportExt, div};

use super::{Panel, runtime};
use crate::cockpit::RunState;
use crate::format::counted;
use crate::ids;
use crate::theme::layout;
use crate::widgets::{dot, mono, quiet, row_icon};

const NO_ADDRESS: &str = "Set a preview address in the project settings to open the running app.";
const BAD_ADDRESS: &str = "The preview address has to start with http:// or https://.";
const NOT_EMBEDDED: &str = "The embedded web preview is not connected yet.";

fn hint(surface: Surface) -> &'static str {
    match surface {
        Surface::IosSim => "The iOS Simulator is not connected yet.",
        Surface::Android => "The Android emulator is not connected yet.",
        Surface::Web | Surface::Runtime => "",
    }
}

fn is_web_address(address: &str) -> bool {
    ["http://", "https://"]
        .iter()
        .any(|scheme| address.len() > scheme.len() && address.starts_with(scheme))
}

fn run_control(panel: &Panel, session: SessionId, cx: &Context<Panel>) -> AnyElement {
    let theme = cx.theme();
    let state = panel.cockpit.read(cx).run_state(session, cx);
    let target = panel.cockpit.clone();
    let button = Button::new(ids::PREVIEW_RUN).outline().small();
    let (command, button) = match &state {
        RunState::NoCommand => (
            None,
            button.label("Set a dev command").on_click(move |_, _, cx| {
                target.update(cx, |cockpit, cx| cockpit.open_session_project(session, cx));
            }),
        ),
        RunState::Unreviewed => (
            None,
            button
                .label("Review the command")
                .on_click(move |_, _, cx| {
                    target.update(cx, |cockpit, cx| cockpit.open_session_project(session, cx));
                }),
        ),
        RunState::Idle(command) => (
            Some(command.clone()),
            button.label("Run").on_click(move |_, window, cx| {
                target.update(cx, |cockpit, cx| {
                    cockpit.run_dev(session, window, cx);
                });
            }),
        ),
        RunState::Running(command) => (
            Some(command.clone()),
            button.label("Stop").on_click(move |_, _, cx| {
                target.update(cx, |cockpit, cx| cockpit.stop_dev(session, cx));
            }),
        ),
    };
    let setup = panel
        .cockpit
        .read(cx)
        .setup_command(session)
        .map(str::to_owned);
    let prepared = panel.cockpit.clone();
    h_flex()
        .flex_1()
        .min_w_0()
        .justify_end()
        .gap_2()
        .children(setup.map(|setup| {
            Button::new(ids::PREVIEW_SETUP)
                .ghost()
                .small()
                .label("Setup")
                .tooltip(format!("Run the setup command: {setup}"))
                .on_click(move |_, window, cx| {
                    prepared.update(cx, |cockpit, cx| {
                        cockpit.run_setup(session, window, cx);
                    });
                })
        }))
        .children(command.map(|command| {
            mono(command, cx)
                .min_w_0()
                .truncate()
                .text_color(theme.muted_foreground)
        }))
        .when(matches!(state, RunState::Running(_)), |row| {
            row.child(dot(theme.success))
        })
        .child(button)
        .into_any_element()
}

fn web(panel: &Panel, session: SessionId, cx: &Context<Panel>) -> AnyElement {
    let theme = cx.theme();
    let Some(address) = panel
        .cockpit
        .read(cx)
        .preview_address(session)
        .map(str::to_owned)
    else {
        return quiet(NO_ADDRESS, cx).into_any_element();
    };
    if !is_web_address(&address) {
        return quiet(BAD_ADDRESS, cx).into_any_element();
    }
    let opened = address.clone();
    v_flex()
        .size_full()
        .items_center()
        .justify_center()
        .gap_3()
        .p_6()
        .child(mono(address, cx))
        .child(
            Button::new(ids::PREVIEW_OPEN)
                .outline()
                .small()
                .label("Open in the browser")
                .on_click(move |_, _, cx| cx.open_url(&opened)),
        )
        .child(
            div()
                .text_sm()
                .text_color(theme.muted_foreground)
                .child(NOT_EMBEDDED),
        )
        .into_any_element()
}

pub(super) fn preview(
    panel: &Panel,
    session: &TaskSession,
    steps: &[Arc<TraceEvent>],
    checks: &[Arc<TraceEvent>],
    cx: &Context<Panel>,
) -> AnyElement {
    let view = panel.cockpit.read(cx);
    let Some(project) = view.state().project_of(session) else {
        return quiet("This session has no project to preview.", cx).into_any_element();
    };
    let Some(active) = view.active_surface() else {
        return quiet("This project has nothing to preview.", cx).into_any_element();
    };
    let surfaces = project.surfaces.clone();
    let selected = surfaces
        .iter()
        .position(|surface| *surface == active)
        .unwrap_or_default();
    let pick = panel.cockpit.clone();
    let choices = surfaces.clone();
    let body = match active {
        Surface::Runtime => runtime::runtime(panel, session, checks, cx),
        Surface::Web => web(panel, session.id, cx),
        device => quiet(hint(device), cx).into_any_element(),
    };
    v_flex()
        .size_full()
        .child(
            h_flex()
                .flex_none()
                .h_10()
                .px_3()
                .gap_3()
                .child(
                    TabBar::new(ids::PREVIEW_SURFACES)
                        .segmented()
                        .small()
                        .selected_index(selected)
                        .on_click(move |index: &usize, _, cx| {
                            if let Some(surface) = choices.get(*index).copied() {
                                pick.update(cx, |cockpit, cx| cockpit.show_surface(surface, cx));
                            }
                        })
                        .children(
                            surfaces
                                .iter()
                                .map(|surface| Tab::new().label(surface.label())),
                        ),
                )
                .child(run_control(panel, session.id, cx)),
        )
        .child(div().flex_1().min_h_0().child(body))
        .when(!steps.is_empty(), |body| body.child(qa_card(steps, cx)))
        .into_any_element()
}

fn qa_card(steps: &[Arc<TraceEvent>], cx: &App) -> AnyElement {
    let theme = cx.theme();
    let hidden = steps.len().saturating_sub(layout::QA_STEPS);
    v_flex()
        .id(ids::QA_CARD)
        .flex_none()
        .m_3()
        .p_3()
        .gap_1()
        .rounded_lg()
        .border_1()
        .border_color(theme.border)
        .child(
            h_flex()
                .gap_2()
                .pb_1()
                .child(div().font_medium().child("QA verification"))
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.muted_foreground)
                        .child(SharedString::from(counted(steps.len(), "step"))),
                ),
        )
        .children(steps.iter().skip(hidden).map(|step| {
            let (action, detail) = match &step.payload {
                TracePayload::Device { action, detail, .. } => {
                    (action.replace('_', " "), detail.clone())
                }
                _ => (step.summary.clone(), String::new()),
            };
            h_flex()
                .h_7()
                .gap_2()
                .child(row_icon(IconName::Check).text_color(theme.muted_foreground))
                .child(div().flex_none().child(SharedString::from(action)))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_sm()
                        .text_color(theme.muted_foreground)
                        .child(SharedString::from(detail)),
                )
        }))
        .test_support()
        .into_any_element()
}
