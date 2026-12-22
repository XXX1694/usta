use ade_core::{SessionTask, TaskProgress, TaskState};
use gpui_kit::assets::IconName;
use gpui_kit::base::{Transition, transition};
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, ElementId, SharedString, Window, div};

use crate::fill;
use crate::tokens::{Type, motion, sheet, size, space};
use crate::widgets::inline_icon;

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

pub fn list(tasks: &[SessionTask], cx: &App) -> Div {
    v_flex()
        .w_full()
        .children(tasks.iter().map(|task| line(task, cx)))
}

pub fn line(task: &SessionTask, cx: &App) -> Div {
    let theme = cx.theme();
    let ink = match task.state {
        TaskState::Done => theme.muted_foreground,
        TaskState::InProgress => theme.foreground,
        TaskState::Pending => fill::idle(cx),
    };
    h_flex()
        .w_full()
        .h(sheet::ENTRY)
        .gap(space::S2)
        .type_body()
        .text_color(ink)
        .child(sign(task.state, cx))
        .child(
            div()
                .min_w_0()
                .truncate()
                .when(task.state == TaskState::InProgress, |title| {
                    title.font_medium()
                })
                .child(SharedString::from(task.title.clone())),
        )
}

fn sign(state: TaskState, cx: &App) -> Div {
    let theme = cx.theme();
    let cell = h_flex().flex_none().size(size::ICON).justify_center();
    match state {
        TaskState::Done => cell.child(inline_icon(IconName::Check).text_color(theme.primary)),
        TaskState::InProgress => cell.child(
            div()
                .size(size::DOT)
                .rounded_full()
                .border_2()
                .border_color(theme.primary),
        ),
        TaskState::Pending => cell.child(
            div()
                .size(size::DOT)
                .rounded_full()
                .border_1()
                .border_color(fill::idle(cx)),
        ),
    }
}
