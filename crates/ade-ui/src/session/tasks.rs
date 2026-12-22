use ade_core::{SessionTask, TaskSession, TaskState};
use gpui_kit::assets::IconName;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, Role, SharedString, TestSupportExt, div};

use super::SessionView;
use super::sheet::Sheet;
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::steps;
use crate::theme::layout;
use crate::tokens::{Type, drop_to_baseline, face, radius, sheet, space};
use crate::widgets::{ROW_GROUP, inline_icon};

const TITLE: &str = "Tasks";
const ALL_DONE: &str = "All of them are done";

pub(super) fn checklist(
    session: &TaskSession,
    open: bool,
    short: bool,
    sheet: Sheet,
    cx: &Context<SessionView>,
) -> Option<AnyElement> {
    if session.tasks.is_empty() {
        return None;
    }
    let progress = session.task_progress();
    let (done, total) = (progress.done, progress.total);
    let whole = SharedString::from(format!("{TITLE} {done} of {total}"));
    let title = SharedString::from(format!("{done}/{total}"));
    let (quiet, bright) = (cx.theme().muted_foreground, cx.theme().foreground);
    let toggle = h_flex()
        .id(ids::TASKS_TOGGLE)
        .role(Role::Button)
        .aria_label(TITLE)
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
                .child(title),
        )
        .tooltip(move |window, cx| Tooltip::new(whole.clone()).build(window, cx))
        .test_support()
        .into_any_element();
    let shown: Vec<Div> = if open {
        vec![steps::list(&session.tasks, cx)]
    } else {
        now_and_next(session, short, cx)
    };
    let list = v_flex().w_full().children(shown).map(|list| match open {
        true => list.id(ids::TASKS_LIST).test_support().into_any_element(),
        false => list.into_any_element(),
    });
    let ruled = div()
        .w_full()
        .mt(space::S3)
        .h(layout::HAIRLINE)
        .bg(cx.theme().border);
    Some(
        v_flex()
            .w_full()
            .flex_none()
            .pt(space::S2)
            .child(sheet.row(Some(toggle), list))
            .child(sheet.row(None, ruled))
            .into_any_element(),
    )
}

fn now_and_next(session: &TaskSession, short: bool, cx: &App) -> Vec<Div> {
    let left: Vec<&SessionTask> = session
        .tasks
        .iter()
        .filter(|task| task.state != TaskState::Done)
        .collect();
    let at = left
        .iter()
        .position(|task| task.state == TaskState::InProgress)
        .unwrap_or_default();
    let Some(now) = left.get(at) else {
        let quiet = cx.theme().muted_foreground;
        return vec![said(ALL_DONE).text_color(quiet)];
    };
    let shown = if short { 1 } else { 2 };
    let more = left.len().saturating_sub(shown);
    let next = left.iter().enumerate().find(|(index, _)| *index != at);
    let next = next.filter(|_| !short).map(|(_, task)| {
        let more = (more > 0).then(|| format!("and {more} more"));
        line(task, more, cx)
    });
    std::iter::once(line(now, None, cx)).chain(next).collect()
}

fn said(text: impl Into<SharedString>) -> Div {
    h_flex()
        .h(sheet::ENTRY)
        .type_body()
        .child(div().min_w_0().truncate().child(text.into()))
}

fn line(task: &SessionTask, more: Option<String>, cx: &App) -> Div {
    let theme = cx.theme();
    let at_work = task.state == TaskState::InProgress;
    let ink = if at_work {
        theme.foreground
    } else {
        fill::idle(cx)
    };
    h_flex()
        .w_full()
        .h(sheet::ENTRY)
        .gap(space::S3)
        .type_body()
        .text_color(ink)
        .child(
            div()
                .min_w_0()
                .truncate()
                .when(at_work, |title| title.font_medium())
                .child(SharedString::from(task.title.clone())),
        )
        .children(more.map(|more| {
            div()
                .flex_none()
                .type_meta()
                .child(SharedString::from(more))
        }))
}
