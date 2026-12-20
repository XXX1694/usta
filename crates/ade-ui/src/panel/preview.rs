use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{SessionId, Surface, TaskSession, TraceEvent, TracePayload};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, SharedString, TestSupportExt, div, img, px};

use super::{Panel, live, runtime};
use crate::cockpit::RunState;
use crate::format::{counted, is_web_address};
use crate::ids;
use crate::theme::layout;
use crate::tokens::{Type, radius, size, space};
use crate::widgets::{dot, mono, quiet, row_icon};

const NO_ADDRESS: &str = "Set a preview address in the project settings to open the running app.";
const BAD_ADDRESS: &str = "The preview address has to start with http:// or https://.";
const NOT_OPENED: &str = "The page appears here when the agent opens it with Usta's device tools.";
const RUN_BEGAN: &str = "verify_begin";
const CHECK_PASSED: &str = "check_passed";
const CHECK_FAILED: &str = "check_failed";
const CAPTURE_HEIGHT: f32 = 96.;
const CAPTURE_WIDTH: f32 = 154.;

fn run_control(panel: &Panel, session: SessionId, cx: &Context<Panel>) -> AnyElement {
    let theme = cx.theme();
    let state = panel.cockpit.read(cx).run_state(session, cx);
    let target = panel.cockpit.clone();
    let button = Button::new(ids::PREVIEW_RUN).outline();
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
            button
                .icon(IconName::Play)
                .label("Run")
                .on_click(move |_, window, cx| {
                    target.update(cx, |cockpit, cx| {
                        cockpit.run_dev(session, window, cx);
                    });
                }),
        ),
        RunState::Running(command) => (
            Some(command.clone()),
            button
                .icon(IconName::Square)
                .label("Stop")
                .on_click(move |_, _, cx| {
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
        .gap(space::S2)
        .children(setup.map(|setup| {
            Button::new(ids::PREVIEW_SETUP)
                .ghost()
                .icon(IconName::Hammer)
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
        .child(button.flex_shrink_1().min_w_0())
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
        .gap(space::S3)
        .p(space::S6)
        .child(mono(address, cx))
        .child(
            Button::new(ids::PREVIEW_OPEN)
                .outline()
                .label("Open in the browser")
                .on_click(move |_, _, cx| cx.open_url(&opened)),
        )
        .child(
            div()
                .type_meta()
                .text_color(theme.muted_foreground)
                .child(NOT_OPENED),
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
    if view.state().project_of(session).is_none() {
        return quiet("This session has no project to preview.", cx).into_any_element();
    }
    let Some(active) = view.active_surface() else {
        return quiet("This project has nothing to preview.", cx).into_any_element();
    };
    let surfaces = view.surfaces_of(session);
    let selected = surfaces
        .iter()
        .position(|surface| *surface == active)
        .unwrap_or_default();
    let pick = panel.cockpit.clone();
    let choices = surfaces.clone();
    let body = match active {
        Surface::Runtime => runtime::runtime(panel, session, checks, cx),
        device => live::screen(panel, session.id, device, cx).unwrap_or_else(|| match device {
            Surface::Web => web(panel, session.id, cx),
            _ => live::waiting(device, cx, panel),
        }),
    };
    v_flex()
        .size_full()
        .child(
            h_flex()
                .flex_none()
                .h(size::SUBBAR)
                .px(space::S3)
                .gap(space::S3)
                .child(
                    TabBar::new(ids::PREVIEW_SURFACES)
                        .segmented()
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

fn step_of(step: &TraceEvent) -> (&str, &str, Option<&str>) {
    match &step.payload {
        TracePayload::Device {
            action,
            detail,
            capture,
            ..
        } => (action, detail, capture.as_deref()),
        _ => (&step.summary, "", None),
    }
}

fn run_result(steps: &[Arc<TraceEvent>]) -> Option<(usize, usize)> {
    let began = steps
        .iter()
        .rposition(|step| step_of(step).0 == RUN_BEGAN)?;
    let counted = |wanted: &str| {
        steps[began..]
            .iter()
            .filter(|step| step_of(step).0 == wanted)
            .count()
    };
    Some((counted(CHECK_PASSED), counted(CHECK_FAILED)))
}

fn qa_card(steps: &[Arc<TraceEvent>], cx: &App) -> AnyElement {
    let theme = cx.theme();
    let hidden = steps.len().saturating_sub(layout::QA_STEPS);
    let quiet_label = |text: String| {
        div()
            .type_meta()
            .text_color(theme.muted_foreground)
            .child(SharedString::from(text))
    };
    let result = run_result(steps).map(|(passed, failed)| {
        let tone = if failed > 0 {
            theme.danger
        } else if passed > 0 {
            theme.success
        } else {
            theme.muted_foreground
        };
        h_flex()
            .id(ids::QA_RESULT)
            .gap(space::S2)
            .child(dot(tone))
            .child(quiet_label(format!("{passed} passed · {failed} failed")))
            .test_support()
    });
    v_flex()
        .id(ids::QA_CARD)
        .flex_none()
        .m(space::S3)
        .p(space::S3)
        .gap(space::S1)
        .rounded(radius::LG)
        .border_1()
        .border_color(theme.border)
        .child(
            h_flex()
                .gap(space::S2)
                .pb(space::S1)
                .child(div().font_medium().child("QA verification"))
                .child(quiet_label(counted(steps.len(), "step")))
                .child(div().flex_1())
                .children(result),
        )
        .children(steps.iter().skip(hidden).map(|step| {
            let (action, detail, capture) = step_of(step);
            let mark = match action {
                CHECK_FAILED => dot(theme.danger).mx(space::S1).into_any_element(),
                CHECK_PASSED => dot(theme.success).mx(space::S1).into_any_element(),
                _ => row_icon(IconName::Check)
                    .text_color(theme.muted_foreground)
                    .into_any_element(),
            };
            let row = h_flex()
                .h(size::ROW)
                .gap(space::S2)
                .child(mark)
                .child(
                    div()
                        .flex_none()
                        .child(SharedString::from(action.replace('_', " "))),
                )
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .type_meta()
                        .text_color(theme.muted_foreground)
                        .child(SharedString::from(detail.replace('_', " "))),
                );
            v_flex().child(row).children(capture.map(|capture| {
                div()
                    .id(ids::qa_capture(step.id))
                    .ml(space::S6)
                    .mb(space::S1)
                    .w(px(CAPTURE_WIDTH))
                    .h(px(CAPTURE_HEIGHT))
                    .rounded(radius::MD)
                    .border_1()
                    .border_color(theme.border)
                    .overflow_hidden()
                    .child(img(PathBuf::from(capture)).size_full())
                    .test_support()
            }))
        }))
        .test_support()
        .into_any_element()
}
