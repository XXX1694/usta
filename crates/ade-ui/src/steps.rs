use ade_core::{SessionTask, TaskProgress, TaskState};
use gpui_kit::base::{Transition, transition};
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Div, ElementId, Hsla, Pixels, SharedString, Window, div, relative, transparent_black,
};

use crate::fill;
use crate::theme::layout;
use crate::tokens::{TRACK_MIX, Type, mix, motion, size, space, width};
use crate::widgets::ROW_GROUP;

pub fn share(progress: TaskProgress) -> f32 {
    if progress.total == 0 {
        return 0.0;
    }
    progress.done as f32 / progress.total as f32
}

pub fn glide(id: ElementId, progress: TaskProgress, window: &mut Window, cx: &mut App) -> f32 {
    transition(
        id,
        share(progress),
        Transition::new(motion::BASE),
        window,
        cx,
    )
}

pub fn meter(shown: f32, progress: TaskProgress, cx: &App) -> Div {
    let theme = cx.theme();
    h_flex()
        .flex_none()
        .gap(space::S2)
        .type_meta()
        .text_color(theme.muted_foreground)
        .child(
            div()
                .w(width::METER)
                .h(size::TRACK)
                .rounded(size::TRACK)
                .bg(groove(cx))
                .child(
                    div()
                        .h_full()
                        .w(relative(shown.clamp(0.0, 1.0)))
                        .rounded(size::TRACK)
                        .bg(theme.primary),
                ),
        )
        .child(figures(progress))
}

pub fn figures(progress: TaskProgress) -> SharedString {
    SharedString::from(format!("{} / {}", progress.done, progress.total))
}

pub fn rail(tasks: &[SessionTask], activity: Option<&str>, cx: &App) -> Div {
    v_flex()
        .w_full()
        .children(tasks.iter().enumerate().map(|(at, task)| {
            let next = tasks.get(at + 1).map(|next| next.state);
            let doing = activity.filter(|_| task.state == TaskState::InProgress);
            step(task, at == 0, next, doing, cx)
        }))
}

fn step(
    task: &SessionTask,
    first: bool,
    next: Option<TaskState>,
    doing: Option<&str>,
    cx: &App,
) -> Div {
    let reached = |state: TaskState| state != TaskState::Pending;
    let above = segment(!first, reached(task.state), cx);
    let below = segment(next.is_some(), next.is_some_and(reached), cx);
    h_flex()
        .w_full()
        .items_stretch()
        .gap(space::S2)
        .child(
            v_flex()
                .flex_none()
                .w(size::ICON)
                .items_center()
                .child(div().w(layout::HAIRLINE).h(lead(task.state)).bg(above))
                .child(node(task.state, cx))
                .child(div().w(layout::HAIRLINE).flex_1().bg(below)),
        )
        .child(label(task, doing, cx))
}

fn label(task: &SessionTask, doing: Option<&str>, cx: &App) -> Div {
    let theme = cx.theme();
    let tint = match task.state {
        TaskState::Done => theme.muted_foreground,
        TaskState::InProgress => theme.foreground,
        TaskState::Pending => fill::idle(cx),
    };
    let lit = fill::idle_lit(cx);
    v_flex()
        .flex_1()
        .min_w_0()
        .child(
            h_flex()
                .h(size::ROW_SM)
                .min_w_0()
                .text_color(tint)
                .when(task.state == TaskState::Pending, |title| {
                    title.group_hover(ROW_GROUP, move |title| title.text_color(lit))
                })
                .when(task.state == TaskState::InProgress, |title| {
                    title.font_medium()
                })
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .child(SharedString::from(task.title.clone())),
                ),
        )
        .children(doing.map(|doing| {
            div()
                .pb(space::S2)
                .min_w_0()
                .truncate()
                .type_meta()
                .text_color(theme.muted_foreground)
                .child(SharedString::from(doing.to_owned()))
        }))
}

fn node(state: TaskState, cx: &App) -> Div {
    let theme = cx.theme();
    match state {
        TaskState::Done => div()
            .flex_none()
            .size(size::DOT)
            .rounded_full()
            .bg(theme.primary),
        TaskState::InProgress => div()
            .flex_none()
            .size(size::NODE)
            .rounded_full()
            .border_2()
            .border_color(theme.primary),
        TaskState::Pending => div()
            .flex_none()
            .size(size::DOT)
            .rounded_full()
            .border_1()
            .border_color(groove(cx)),
    }
}

fn lead(state: TaskState) -> Pixels {
    let node = if state == TaskState::InProgress {
        size::NODE
    } else {
        size::DOT
    };
    (size::ROW_SM - node) * 0.5
}

fn segment(drawn: bool, lit: bool, cx: &App) -> Hsla {
    match (drawn, lit) {
        (false, _) => transparent_black(),
        (true, true) => cx.theme().primary,
        (true, false) => groove(cx),
    }
}

fn groove(cx: &App) -> Hsla {
    let theme = cx.theme();
    mix(theme.background, theme.muted_foreground, TRACK_MIX)
}
