use std::sync::Arc;

use ade_core::{RowKind, Surface, TaskSession, ToolRow, TraceEvent, TracePayload};
use gpui_kit::assets::IconName;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::{ActiveTheme, Sizable, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, SharedString, TestSupportExt, div};

use super::Panel;
use crate::format::counted;
use crate::ids;
use crate::theme::layout;
use crate::widgets::{quiet, row_icon};

fn hint(surface: Surface) -> &'static str {
    match surface {
        Surface::IosSim => "The iOS Simulator is not connected yet.",
        Surface::Android => "The Android emulator is not connected yet.",
        Surface::Web => "The web preview is not connected yet.",
        Surface::Runtime => "The runtime output is not connected yet.",
    }
}

pub(super) fn preview(panel: &Panel, session: &TaskSession, cx: &Context<Panel>) -> AnyElement {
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
    let steps: Vec<Arc<TraceEvent>> = view
        .state()
        .timeline(session.id)
        .into_iter()
        .flat_map(|timeline| timeline.rows(RowKind::Device))
        .flat_map(ToolRow::events)
        .cloned()
        .collect();
    let pick = panel.cockpit.clone();
    let choices = surfaces.clone();
    v_flex()
        .size_full()
        .child(
            h_flex().flex_none().h_10().px_3().child(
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
            ),
        )
        .child(div().flex_1().min_h_0().child(quiet(hint(active), cx)))
        .when(!steps.is_empty(), |body| body.child(qa_card(&steps, cx)))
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
