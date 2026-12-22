use ade_core::{SessionTask, TaskSession, TaskState};
use gpui_kit::assets::IconName;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, HighlightStyle, Role, SharedString, StyledText, TestSupportExt,
    div, relative,
};

use super::SessionView;
use super::sheet::Sheet;
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::theme::layout;
use crate::tokens::{Type, drop_to_baseline, face, radius, sheet, size, space};
use crate::widgets::{ROW_GROUP, inline_icon};

const TITLE: &str = "Tasks";
const DONE: char = '✓';
const NO_BREAK: char = '\u{a0}';
const BETWEEN: &str = "   ";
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
    let doing = session
        .activity
        .as_deref()
        .filter(|_| !session.waits_for_subagents);
    let shown: Vec<Div> = if open {
        let left = session
            .tasks
            .iter()
            .filter(|task| task.state != TaskState::Done)
            .map(|task| line(task, doing, None, cx));
        done_in_one(&session.tasks, cx)
            .into_iter()
            .chain(left)
            .collect()
    } else {
        now_and_next(session, doing, short, cx)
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
            .map(|block| {
                if sheet.annotated() {
                    return block.child(sheet.row(Some(toggle), list));
                }
                let row = h_flex()
                    .w_full()
                    .items_start()
                    .gap(space::S3)
                    .child(
                        div()
                            .flex_none()
                            .ml(-size::ICON_SM - space::S1)
                            .child(toggle),
                    )
                    .child(div().flex_1().min_w_0().child(list));
                block.child(sheet.row(None, row))
            })
            .child(sheet.row(None, ruled))
            .into_any_element(),
    )
}

fn now_and_next(session: &TaskSession, doing: Option<&str>, short: bool, cx: &App) -> Vec<Div> {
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
        line(task, None, more, cx)
    });
    std::iter::once(line(now, doing, None, cx))
        .chain(next)
        .collect()
}

fn said(text: impl Into<SharedString>) -> Div {
    h_flex()
        .h(sheet::ENTRY)
        .type_body()
        .child(div().min_w_0().truncate().child(text.into()))
}

fn done_in_one(tasks: &[SessionTask], cx: &App) -> Option<Div> {
    let theme = cx.theme();
    let sign = HighlightStyle {
        color: Some(theme.primary),
        ..HighlightStyle::default()
    };
    let mut text = String::new();
    let mut signs = Vec::new();
    for task in tasks.iter().filter(|task| task.state == TaskState::Done) {
        if !text.is_empty() {
            text.push_str(BETWEEN);
        }
        text.push_str(&task.title);
        text.push(NO_BREAK);
        let from = text.len();
        text.push(DONE);
        signs.push((from..text.len(), sign));
    }
    (!text.is_empty()).then(|| {
        div()
            .w_full()
            .py(space::S0_5)
            .type_body()
            .text_color(theme.muted_foreground)
            .child(StyledText::new(text).with_highlights(signs))
    })
}

fn line(task: &SessionTask, doing: Option<&str>, more: Option<String>, cx: &App) -> Div {
    let theme = cx.theme();
    let ink = match task.state {
        TaskState::Done => theme.muted_foreground,
        TaskState::InProgress => theme.foreground,
        TaskState::Pending => fill::idle(cx),
    };
    let at_work = task.state == TaskState::InProgress;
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
                .when(at_work && doing.is_some(), |title| {
                    title.flex_none().max_w(relative(layout::TITLE_SHARE))
                })
                .when(at_work, |title| title.font_medium())
                .child(SharedString::from(task.title.clone())),
        )
        .children(more.map(|more| {
            div()
                .flex_none()
                .type_meta()
                .text_color(fill::idle(cx))
                .child(SharedString::from(more))
        }))
        .children(doing.filter(|_| at_work).map(|doing| {
            div()
                .min_w_0()
                .truncate()
                .type_meta()
                .text_color(theme.muted_foreground)
                .child(SharedString::from(doing.to_owned()))
        }))
}
