use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{TraceEvent, TracePayload, deeds};
use ade_words as say;
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, SharedString, TestSupportExt, Window, div, image_cache, img,
    retain_all,
};

use super::Panel;
use crate::emblem::{device_icon, emblem};
use crate::ids;
use crate::surface::Foot as _;
use crate::theme::layout;
use crate::tokens::{Type, answer, phone, radius, size, space};
use crate::words::Words as _;

const RUN_BEGAN: &str = "verify_begin";
const CHECK_PASSED: &str = "check_passed";
const CHECK_FAILED: &str = "check_failed";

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

fn told(action: &str, detail: &str) -> SharedString {
    match action {
        CHECK_PASSED | CHECK_FAILED => SharedString::from(detail.to_owned()),
        _ => SharedString::from(deeds::told_step(action, detail)),
    }
}

fn line(step: &TraceEvent, cx: &App) -> impl IntoElement + use<> {
    let theme = cx.theme();
    let (action, detail, capture) = step_of(step);
    let said = told(action, detail);
    let (word, ink) = match action {
        CHECK_PASSED => (SharedString::from(say::panel::passed()), theme.success),
        CHECK_FAILED => (SharedString::from(say::panel::failed()), theme.danger),
        _ => (said.clone(), theme.muted_foreground),
    };
    let checked = matches!(action, CHECK_PASSED | CHECK_FAILED);
    let sign = emblem(
        ids::emblem(step.id),
        device_icon(action),
        word,
        size::TITLE_LINE.px(),
        ink,
    );
    let line = v_flex()
        .flex_1()
        .min_w_0()
        .pb(space::S1)
        .type_body()
        .text_color(if checked {
            theme.foreground
        } else {
            theme.muted_foreground
        })
        .child(div().text_ellipsis().line_clamp(phone::LINES).child(said))
        .children(capture.map(|capture| {
            div()
                .id(ids::qa_capture(step.id))
                .my(space::S1)
                .w(phone::CAPTURE_WIDTH)
                .h(phone::CAPTURE_HEIGHT)
                .rounded(radius::MD)
                .overflow_hidden()
                .child(
                    image_cache(retain_all(ids::PICTURE))
                        .size_full()
                        .child(img(PathBuf::from(capture)).size_full()),
                )
                .test_support()
        }));
    h_flex()
        .id(ids::qa_step(step.id))
        .w_full()
        .items_start()
        .gap(space::S3)
        .child(sign)
        .child(line)
        .test_support()
}

pub(super) fn has_little_height(window: &Window) -> bool {
    window.viewport_size().height < answer::TALL_WINDOW
}

pub(super) fn verification(
    steps: &[Arc<TraceEvent>],
    is_unfolded: bool,
    window: &Window,
    cx: &Context<Panel>,
) -> AnyElement {
    let theme = cx.theme();
    let most = match has_little_height(window) && !is_unfolded {
        true => layout::QA_STEPS_LOW,
        false => layout::QA_STEPS,
    };
    let more = steps.len().min(layout::QA_STEPS).saturating_sub(most);
    let more = (more > 0).then(|| {
        Button::new(ids::QA_MORE)
            .xsmall()
            .label(say::panel::more_steps(more))
            .word(theme.muted_foreground, cx)
            .opens(cx)
            .on_click(cx.listener(|panel, _, _, cx| {
                panel.shows_more_steps = true;
                cx.notify();
            }))
    });
    let hidden = steps.len().saturating_sub(most);
    let quiet = theme.muted_foreground;
    let result = run_result(steps).map(|(passed, failed)| {
        h_flex()
            .id(ids::QA_RESULT)
            .flex_none()
            .ml_auto()
            .gap(space::S2)
            .type_meta()
            .tabular()
            .text_color(quiet)
            .child(SharedString::from(say::panel::passed_count(passed)))
            .children((failed > 0).then(|| {
                div()
                    .text_color(theme.danger)
                    .child(SharedString::from(say::panel::failed_count(failed)))
            }))
            .test_support()
    });
    let title = h_flex()
        .w_full()
        .flex_wrap()
        .gap(space::S2)
        .pb(space::S2)
        .child(div().type_running_head().child(say::panel::verification()))
        .children(more)
        .children(result);
    v_flex()
        .id(ids::QA_CARD)
        .flex_none()
        .bg(theme.background)
        .at_the_foot()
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
