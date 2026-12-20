use ade_core::{SessionTask, TaskSession, TaskState};
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, Icon, Sizable, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, SharedString, TestSupportExt, div};

use super::SessionView;
use crate::ids;
use crate::tokens::{radius, size, space};
use crate::widgets::{mono, row_icon};

pub(super) fn checklist(
    session: &TaskSession,
    open: bool,
    cx: &Context<SessionView>,
) -> Option<AnyElement> {
    if session.tasks.is_empty() {
        return None;
    }
    let theme = cx.theme();
    let progress = session.task_progress();
    let list = v_flex()
        .w_full()
        .mt(space::S3)
        .rounded(radius::LG)
        .border_1()
        .border_color(theme.border)
        .child(
            h_flex()
                .id(ids::TASKS_TOGGLE)
                .h(size::ROW_LG)
                .px(space::S2)
                .gap(space::S2)
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| this.toggle_tasks(cx)))
                .child(row_icon(IconName::ListChecks).text_color(theme.muted_foreground))
                .child(div().font_medium().child("Tasks"))
                .child(
                    mono(format!("{} / {}", progress.done, progress.total), cx)
                        .text_color(theme.muted_foreground),
                )
                .child(div().flex_1())
                .child(
                    Icon::new(if open {
                        IconName::ChevronDown
                    } else {
                        IconName::ChevronRight
                    })
                    .xsmall()
                    .text_color(theme.muted_foreground),
                )
                .test_support(),
        )
        .when(open, |list| {
            list.child(
                v_flex()
                    .id(ids::TASKS_LIST)
                    .px(space::S2)
                    .pb(space::S1)
                    .children(session.tasks.iter().map(|task| task_row(task, cx)))
                    .test_support(),
            )
        });
    Some(list.into_any_element())
}

fn task_row(task: &SessionTask, cx: &App) -> Div {
    let theme = cx.theme();
    let (icon, tint, text) = match task.state {
        TaskState::Done => (
            IconName::Check,
            theme.muted_foreground,
            theme.muted_foreground,
        ),
        TaskState::InProgress => (IconName::CircleDot, theme.foreground, theme.foreground),
        TaskState::Pending => (IconName::Circle, theme.muted_foreground, theme.foreground),
    };
    h_flex()
        .h(size::ROW_SM)
        .gap(space::S2)
        .child(row_icon(icon).text_color(tint))
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_color(text)
                .child(SharedString::from(task.title.clone())),
        )
}
