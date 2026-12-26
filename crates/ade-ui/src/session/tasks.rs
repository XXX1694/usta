use ade_core::{SessionTask, TaskSession, TaskState};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, Role, SharedString, TestSupportExt, div};

use super::SessionView;
use super::sheet::Sheet;
use crate::figures::figures;
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::motion::Edge;
use crate::steps;
use crate::theme::layout;
use crate::tokens::{Type, drop_to_baseline, face, radius, sheet, space};
use crate::widgets::{ROW_GROUP, inline_icon};

pub(super) fn checklist(
    session: &TaskSession,
    (open, edge): (bool, Edge),
    sheet: Sheet,
    cx: &Context<SessionView>,
) -> Option<AnyElement> {
    if session.tasks.is_empty() {
        return None;
    }
    let progress = session.task_progress();
    let (done, total) = (progress.done, progress.total);
    let whole = SharedString::from(say::session::tasks_done(done, total));
    let title = SharedString::from(format!("{done}/{total}"));
    let (quiet, bright) = (cx.theme().muted_foreground, cx.theme().foreground);
    let toggle = h_flex()
        .id(ids::TASKS_TOGGLE)
        .role(Role::Button)
        .aria_label(whole.clone())
        .aria_expanded(open)
        .keyboard_stop(cx)
        .group(ROW_GROUP)
        .h(sheet::ENTRY)
        .gap(space::S1)
        .rounded(radius::MD)
        .cursor_pointer()
        .type_note()
        .text_color(quiet)
        .hover(move |title| title.text_color(bright))
        .on_click(cx.listener(|this, _, _, cx| this.toggle_tasks(cx)))
        .child(
            div()
                .invisible()
                .group_hover(ROW_GROUP, |arrow| arrow.visible())
                .child(inline_icon(if open {
                    IconName::ChevronDown
                } else {
                    IconName::ChevronRight
                })),
        )
        .child(
            div()
                .top(drop_to_baseline(face::NOTE, face::BODY))
                .child(figures(ids::steps_of("tasks", session.id), title)),
        )
        .tooltip(move |window, cx| Tooltip::new(whole.clone()).build(window, cx))
        .test_support()
        .into_any_element();
    let more = sheet::ENTRY * total.saturating_sub(1) as f32;
    let list = if !open && edge.words <= 0.0 {
        now_line(session, cx)
            .h(sheet::ENTRY + more * edge.opened)
            .items_start()
            .into_any_element()
    } else {
        div()
            .id(ids::TASKS_LIST)
            .w_full()
            .h(sheet::ENTRY + more * edge.opened)
            .overflow_hidden()
            .child(
                steps::list(&session.tasks, cx)
                    .when(edge.words < 1.0, |list| list.opacity(edge.words)),
            )
            .test_support()
            .into_any_element()
    };
    let ruled = div()
        .w_full()
        .mt(space::S3)
        .h(layout::HAIRLINE)
        .bg(cx.theme().border);
    Some(
        v_flex()
            .w_full()
            .flex_none()
            .py(space::S2)
            .child(sheet.row(Some(toggle), list))
            .child(sheet.row(None, ruled))
            .into_any_element(),
    )
}

fn now_line(session: &TaskSession, cx: &App) -> Div {
    let left = || {
        session
            .tasks
            .iter()
            .filter(|task| task.state != TaskState::Done)
    };
    let at_work = left().find(|task| task.state == TaskState::InProgress);
    match at_work.or_else(|| left().next()) {
        Some(task) => line(task, cx),
        None => said(say::session::all_done()).text_color(cx.theme().muted_foreground),
    }
}

fn said(text: impl Into<SharedString>) -> Div {
    h_flex()
        .h(sheet::ENTRY)
        .type_body()
        .child(div().min_w_0().truncate().child(text.into()))
}

fn line(task: &SessionTask, cx: &App) -> Div {
    let at_work = task.state == TaskState::InProgress;
    let ink = match at_work {
        true => cx.theme().foreground,
        false => fill::idle(cx),
    };
    h_flex().w_full().type_body().text_color(ink).child(
        h_flex().w_full().h(sheet::ENTRY).child(
            div()
                .min_w_0()
                .truncate()
                .child(SharedString::from(task.title.clone())),
        ),
    )
}
