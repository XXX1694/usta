use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{TraceEvent, TracePayload};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, SharedString, TestSupportExt, div, img, px};

use crate::format::counted;
use crate::ids;
use crate::surface::Card as _;
use crate::theme::layout;
use crate::tokens::{Type, radius, size, space};
use crate::widgets::{dot, row_icon};

const RUN_BEGAN: &str = "verify_begin";
const CHECK_PASSED: &str = "check_passed";
const CHECK_FAILED: &str = "check_failed";
const CAPTURE_HEIGHT: f32 = 96.;
const CAPTURE_WIDTH: f32 = 154.;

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

pub(super) fn verification(steps: &[Arc<TraceEvent>], cx: &App) -> AnyElement {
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
        .card(cx)
        .p(space::S3)
        .gap(space::S1)
        .child(
            h_flex()
                .gap(space::S2)
                .pb(space::S1)
                .child(div().font_medium().child("Verification"))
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
