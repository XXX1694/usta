use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{TraceEvent, TracePayload};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, SharedString, TestSupportExt, div, img, px};

use crate::format::counted;
use crate::ids;
use crate::theme::layout;
use crate::tokens::{Type, drop_to_baseline, face, phone, radius, sheet, size, space};

const TITLE: &str = "Verification";
const PASSED: &str = "Passed";
const FAILED: &str = "Failed";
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

fn words(text: &str) -> SharedString {
    SharedString::from(text.replace('_', " "))
}

fn line(step: &TraceEvent, cx: &App) -> Div {
    let theme = cx.theme();
    let (action, detail, capture) = step_of(step);
    let (word, ink) = match action {
        CHECK_PASSED => (SharedString::from(PASSED), theme.success),
        CHECK_FAILED => (SharedString::from(FAILED), theme.danger),
        other => (words(other), theme.muted_foreground),
    };
    let checked = matches!(action, CHECK_PASSED | CHECK_FAILED);
    let beside = div()
        .flex_none()
        .w(phone::MARGIN)
        .text_right()
        .truncate()
        .type_note()
        .line_height(size::TITLE_LINE)
        .top(drop_to_baseline(face::NOTE, face::BODY))
        .text_color(ink)
        .child(word);
    let told = v_flex()
        .flex_1()
        .min_w_0()
        .pb(space::S1)
        .type_body()
        .text_color(if checked {
            theme.foreground
        } else {
            theme.muted_foreground
        })
        .child(div().line_clamp(phone::LINES).child(words(detail)))
        .children(capture.map(|capture| {
            div()
                .id(ids::qa_capture(step.id))
                .my(space::S1)
                .w(px(CAPTURE_WIDTH))
                .h(px(CAPTURE_HEIGHT))
                .rounded(radius::MD)
                .overflow_hidden()
                .child(img(PathBuf::from(capture)).size_full())
                .test_support()
        }));
    h_flex()
        .w_full()
        .items_start()
        .gap(sheet::GAP)
        .child(beside)
        .child(told)
}

pub(super) fn verification(steps: &[Arc<TraceEvent>], cx: &App) -> AnyElement {
    let theme = cx.theme();
    let hidden = steps.len().saturating_sub(layout::QA_STEPS);
    let quiet = theme.muted_foreground;
    let result = run_result(steps).map(|(passed, failed)| {
        let ink = if failed > 0 { theme.danger } else { quiet };
        h_flex()
            .id(ids::QA_RESULT)
            .flex_none()
            .gap(space::S2)
            .type_meta()
            .tabular()
            .text_color(quiet)
            .child(SharedString::from(format!("{passed} passed")))
            .child(
                div()
                    .text_color(ink)
                    .child(SharedString::from(format!("{failed} failed"))),
            )
            .test_support()
    });
    let title = h_flex()
        .w_full()
        .gap(space::S3)
        .pb(space::S2)
        .child(div().type_running_head().child(TITLE))
        .child(
            div()
                .flex_1()
                .type_meta()
                .text_color(quiet)
                .child(SharedString::from(counted(steps.len(), "step"))),
        )
        .children(result);
    v_flex()
        .id(ids::QA_CARD)
        .flex_none()
        .bg(theme.background)
        .px(space::S5)
        .pt(space::S3)
        .pb(space::S4)
        .child(
            div()
                .w_full()
                .h(layout::HAIRLINE)
                .mb(space::S3)
                .bg(theme.border),
        )
        .child(title)
        .children(steps.iter().skip(hidden).map(|step| line(step, cx)))
        .test_support()
        .into_any_element()
}
