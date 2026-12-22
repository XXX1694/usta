use ade_core::Effort;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, FontWeight, Hsla, Pixels, div, relative};

use super::slash::{Scale, effort_hint};
use crate::tokens::{DIM_ALPHA, TRACK_MIX, Type, mix, size, space, width};
use crate::widgets::dot;

pub const LABEL: &str = "Effort";
const KEYS: &str = "← → to choose · Enter to apply";
const UNSENT: &str = "Not applied yet";
const UNKNOWN: &str = "Not known";
const UNKNOWN_HINT: &str = "Choose a level to apply it";

pub fn notches(position: Option<f32>, scale: Scale, lit: Hsla, cx: &App) -> Div {
    let theme = cx.theme();
    let empty = theme.muted_foreground.opacity(DIM_ALPHA);
    h_flex()
        .items_end()
        .gap(space::S0_5)
        .children(scale.levels().iter().enumerate().map(|(index, _)| {
            let share = position.map_or(0.0, |at| (at + 1.0 - index as f32).clamp(0.0, 1.0));
            div()
                .w(size::NOTCH)
                .h(size::NOTCH_LOW + size::NOTCH_RISE * index as f32)
                .rounded(size::NOTCH)
                .bg(mix(empty, lit, share))
        }))
}

pub fn face(
    at: Option<f32>,
    unsent: bool,
    model: Option<&'static str>,
    overlay: Option<AnyElement>,
    scale: Scale,
    cx: &App,
) -> Div {
    let theme = cx.theme();
    let shown = at.map(|at| scale.at(at));
    let fade = at.map_or(1.0, |at| 1.0 - ((at - at.round()).abs() * 2.0).min(1.0));
    let title = shown.map_or(UNKNOWN, Effort::label);
    let hint = match shown {
        _ if unsent => UNSENT,
        Some(shown) => effort_hint(shown),
        None => UNKNOWN_HINT,
    };
    v_flex()
        .w(width::POPOVER)
        .gap(space::S3)
        .child(
            h_flex()
                .justify_between()
                .type_meta()
                .text_color(theme.muted_foreground)
                .child(LABEL)
                .children(model),
        )
        .child(
            v_flex()
                .gap(space::S0_5)
                .child(
                    div()
                        .type_title()
                        .font_weight(FontWeight::SEMIBOLD)
                        .opacity(fade)
                        .child(title),
                )
                .child(
                    h_flex()
                        .gap(space::S1)
                        .type_meta()
                        .opacity(fade)
                        .text_color(theme.muted_foreground)
                        .when(unsent, |line| line.child(dot(theme.foreground)))
                        .child(hint),
                ),
        )
        .child(track(at, overlay, scale, cx))
        .child(
            h_flex()
                .justify_between()
                .type_caption()
                .text_color(theme.muted_foreground)
                .child(Effort::Low.label())
                .child(Effort::Max.label()),
        )
        .child(
            div()
                .type_caption()
                .text_color(theme.muted_foreground)
                .child(KEYS),
        )
}

fn track(at: Option<f32>, overlay: Option<AnyElement>, scale: Scale, cx: &App) -> Div {
    let theme = cx.theme();
    let groove = mix(theme.popover, theme.muted_foreground, TRACK_MIX);
    let share = at.map_or(0.0, |at| (at / scale.last()).clamp(0.0, 1.0));
    let centred = |element: Div, extent: Pixels| element.top(relative(0.5)).mt(-(extent / 2.));
    let stops = scale.levels().iter().enumerate().map(|(index, _)| {
        let lit = at.is_some_and(|at| index as f32 <= at + f32::EPSILON);
        centred(
            div()
                .absolute()
                .left(relative(index as f32 / scale.last()))
                .ml(-(size::TRACK / 2.))
                .size(size::TRACK)
                .rounded(size::TRACK)
                .bg(if lit {
                    theme.primary_foreground
                } else {
                    theme.muted_foreground
                }),
            size::TRACK,
        )
    });
    div().w_full().px(size::THUMB / 2.).child(
        div()
            .relative()
            .w_full()
            .h(size::ROW_SM)
            .child(centred(
                div()
                    .absolute()
                    .left(-(size::TRACK / 2.))
                    .right(-(size::TRACK / 2.))
                    .h(size::TRACK)
                    .rounded(size::TRACK)
                    .bg(groove)
                    .child(
                        div()
                            .h_full()
                            .w(relative(share))
                            .rounded(size::TRACK)
                            .bg(theme.primary),
                    ),
                size::TRACK,
            ))
            .children(stops)
            .children(at.map(|_| {
                centred(
                    div()
                        .absolute()
                        .left(relative(share))
                        .ml(-(size::THUMB / 2.))
                        .size(size::THUMB)
                        .rounded(size::THUMB)
                        .bg(theme.foreground)
                        .border(size::STRIPE)
                        .border_color(theme.popover),
                    size::THUMB,
                )
            }))
            .children(overlay.map(|overlay| {
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .child(overlay)
            })),
    )
}
