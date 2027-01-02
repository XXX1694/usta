use std::path::PathBuf;
use std::sync::Arc;

use ade_core::{TraceEvent, TracePayload, deeds};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::Button;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Pixels, Role, SharedString, TestSupportExt, Window, canvas, div,
    image_cache, img, retain_all,
};

use super::Panel;
use crate::emblem::{device_icon, emblem};
use crate::ids;
use crate::surface::Foot as _;
use crate::theme::layout;
use crate::tokens::scale::scale;
use crate::tokens::{Type, answer, phone, radius, size, space};
use crate::widgets::inline_icon;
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

fn line(step: &TraceEvent, lines: usize, cx: &App) -> impl IntoElement + use<> {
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
        .child(
            div()
                .id(ids::qa_words(step.id))
                .text_ellipsis()
                .line_clamp(lines)
                .child(said.clone())
                .when(lines < phone::LINES, |words| {
                    words.tooltip(move |window, cx| Tooltip::new(said.clone()).build(window, cx))
                }),
        )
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
    window.viewport_size().height / scale() < answer::TALL_WINDOW
}

pub(super) fn measures_the_stage(panel: &Panel, cx: &Context<Panel>) -> impl IntoElement + use<> {
    let (tall, this) = (panel.stage_tall.clone(), cx.weak_entity());
    canvas(
        move |bounds, window, cx| {
            if tall.replace(bounds.size.height) != bounds.size.height {
                window.defer(cx, move |_, cx| {
                    this.update(cx, |_, cx| cx.notify()).ok();
                });
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}

fn room_for_steps(panel: &Panel, window: &Window) -> Pixels {
    let known = Some(panel.stage_tall.get()).filter(|tall| *tall > Pixels::ZERO);
    let whole = known.unwrap_or_else(|| window.viewport_size().height * phone::STAGE_SHARE);
    let screen = phone::ROOM + phone::LEAST + size::ROW.px() * 2. + space::S4;
    let head = space::S3 * 2. + space::S2 + space::S4 + size::ROW_SM.px();
    whole - screen - head
}

fn tall(step: &TraceEvent, lines: usize) -> Pixels {
    let words = size::BODY_LINE.px() * lines as f32 + space::S1;
    match step_of(step).2 {
        Some(_) => words + phone::CAPTURE_HEIGHT + space::S1 * 2.,
        None => words,
    }
}

fn fitting(steps: &[Arc<TraceEvent>], lines: usize, room: Pixels) -> usize {
    let last = steps.iter().rev().take(layout::QA_STEPS);
    last.scan(Pixels::ZERO, |taken, step| {
        *taken += tall(step, lines);
        Some(*taken)
    })
    .take_while(|taken| *taken <= room)
    .count()
}

fn counted(steps: &[Arc<TraceEvent>], is_one_line: bool, cx: &App) -> Option<AnyElement> {
    let (passed, failed) = run_result(steps)?;
    let (quiet, danger) = (cx.theme().muted_foreground, cx.theme().danger);
    let told = [
        Some((
            IconName::Check,
            passed,
            say::panel::passed_count(passed),
            quiet,
        )),
        (failed > 0).then(|| {
            (
                IconName::X,
                failed,
                say::panel::failed_count(failed),
                danger,
            )
        }),
    ];
    let told: Vec<_> = told.into_iter().flatten().collect();
    let whole: Vec<&str> = told.iter().map(|(_, _, said, _)| said.as_str()).collect();
    let whole = SharedString::from(whole.join(", "));
    let parts = told.into_iter().map(|(icon, count, said, ink)| {
        let part = h_flex().gap(space::S1).text_color(ink);
        match is_one_line {
            true => part
                .child(inline_icon(icon).text_color(ink))
                .child(SharedString::from(count.to_string())),
            false => part.child(SharedString::from(said)),
        }
    });
    let result = h_flex()
        .id(ids::QA_RESULT)
        .flex_none()
        .ml_auto()
        .gap(space::S2)
        .type_meta()
        .tabular()
        .role(Role::Label)
        .aria_label(whole.clone())
        .children(parts)
        .when(is_one_line, |result| {
            result.tooltip(move |window, cx| Tooltip::new(whole.clone()).build(window, cx))
        });
    Some(result.test_support().into_any_element())
}

fn folds(more: usize, is_unfolded: bool, cx: &Context<Panel>) -> Button {
    let button = Button::new(ids::QA_MORE).xsmall();
    let button = match is_unfolded {
        true => button.label(say::called::show_less()),
        false => button.label(say::panel::more_steps(more)),
    };
    let button = button.word(cx.theme().muted_foreground, cx);
    let button = match is_unfolded {
        true => button,
        false => button.opens(cx),
    };
    button.on_click(cx.listener(move |panel, _, _, cx| {
        panel.shows_more_steps = !is_unfolded;
        cx.notify();
    }))
}

pub(super) fn verification(
    steps: &[Arc<TraceEvent>],
    panel: &Panel,
    window: &Window,
    cx: &Context<Panel>,
) -> AnyElement {
    let theme = cx.theme();
    let all = steps.len().min(layout::QA_STEPS);
    let room = room_for_steps(panel, window);
    let is_roomy = fitting(steps, phone::LINES, room) == all;
    let fit = match is_roomy {
        true => all,
        false => fitting(steps, 1, room),
    };
    let is_unfolded = panel.shows_more_steps && fit < all;
    let (shown, lines) = match is_unfolded {
        true => (all, phone::LINES),
        false => (fit, if is_roomy { phone::LINES } else { 1 }),
    };
    let title = h_flex()
        .w_full()
        .when(shown > 0, |title| title.flex_wrap().pb(space::S2))
        .gap(space::S2)
        .child(
            div()
                .flex_none()
                .type_running_head()
                .child(say::panel::verification()),
        )
        .children((fit < all).then(|| folds(all - shown, is_unfolded, cx)))
        .children(counted(steps, shown == 0, cx));
    let hidden = steps.len() - shown;
    let most = (room + phone::LEAST / 2.).max(size::BODY_LINE.px() * phone::LEAST_UNFOLDED);
    let rows = v_flex()
        .id(ids::QA_STEPS)
        .w_full()
        .children(steps.iter().skip(hidden).map(|step| line(step, lines, cx)));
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
        .child(match is_unfolded {
            true => rows.max_h(most).overflow_y_scroll(),
            false => rows,
        })
        .test_support()
        .into_any_element()
}
