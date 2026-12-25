use ade_core::Effort;
use ade_words as say;
use gpui_kit::component::{ActiveTheme, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, FontWeight, Pixels, div, relative};

use super::slash::Scale;
use crate::tokens::{TRACK_MIX, Type, mix, size, space, width};

pub fn face(at: Option<f32>, overlay: Option<AnyElement>, scale: Scale, cx: &App) -> Div {
    let shown = at.map(|at| scale.at(at));
    let fade = at.map_or(1.0, |at| 1.0 - ((at - at.round()).abs() * 2.0).min(1.0));
    let title = shown.map_or(say::session::not_known(), Effort::label);
    h_flex()
        .w_full()
        .gap(space::S4)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(track(at, overlay, scale, cx)),
        )
        .child(
            div()
                .flex_none()
                .w(width::EFFORT)
                .type_meta()
                .font_weight(FontWeight::MEDIUM)
                .opacity(fade)
                .child(title),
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
                            .bg(theme.ring),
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
                    size::THUMB.px(),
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
