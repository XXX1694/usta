use std::sync::Arc;

use ade_core::{AgentStatus, Project, TaskSession};
use chrono::{DateTime, Utc};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, Sizable, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, SharedString, TestSupportExt, Window, div};

use crate::cockpit::Cockpit;
use crate::format::{age, counted};
use crate::ids;
use crate::marks::stack_icon;
use crate::motion::hover_fill;
use crate::status::status_label;
use crate::tokens::{Type, glow, radius, size, space};
use crate::widgets::{
    ROW_GROUP, agent_mark, diff_stat, glyph, inline_icon, mono, status_chip, waiting_border,
};

pub(super) fn card(
    cockpit: &Entity<Cockpit>,
    session: &Arc<TaskSession>,
    project: Option<&Arc<Project>>,
    now: DateTime<Utc>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let id = session.id;
    let muted = cx.theme().muted;
    let (fill, track) = hover_fill(&ids::home_card(id), muted, window, cx);
    let theme = cx.theme();
    let waiting = session.agent_status == AgentStatus::NeedsYou;
    let line = session
        .attention
        .as_deref()
        .filter(|_| waiting)
        .or(session.activity.as_deref())
        .unwrap_or(&session.prompt);
    let progress = session.task_progress();
    let open = cockpit.clone();
    let review = cockpit.clone();
    v_flex()
        .id(ids::home_card(id))
        .w_full()
        .relative()
        .px(space::S4)
        .py(space::S3)
        .gap(space::S1)
        .rounded(radius::LG)
        .border_1()
        .border_color(waiting_border(waiting, cx))
        .bg(theme.background)
        .when(waiting, |card| card.shadow(glow(theme.ring)))
        .cursor_pointer()
        .child(div().absolute().inset_0().rounded(radius::LG).bg(fill))
        .on_hover(track)
        .on_click(move |_, _, cx| open.update(cx, |cockpit, cx| cockpit.open_session(id, cx)))
        .child(
            h_flex()
                .gap(space::S2)
                .child(agent_mark(
                    session.agent,
                    session.agent_status,
                    false,
                    ids::pulse("home", id),
                    cx,
                ))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .font_medium()
                        .child(SharedString::from(session.title.clone())),
                )
                .child(status_chip(session.agent_status, cx))
                .child(
                    div()
                        .flex_none()
                        .type_meta()
                        .text_color(theme.muted_foreground)
                        .child(SharedString::from(age(session.updated_at, now))),
                ),
        )
        .child(
            div()
                .w_full()
                .truncate()
                .text_color(theme.muted_foreground)
                .child(SharedString::from(line.to_owned())),
        )
        .child(
            h_flex()
                .h(size::ROW_SM)
                .gap(space::S3)
                .type_meta()
                .text_color(theme.muted_foreground)
                .children(project.map(|project| SharedString::from(project.name.clone())))
                .when(progress.total > 0, |meta| {
                    meta.child(
                        h_flex()
                            .gap(space::S1)
                            .child(inline_icon(IconName::ListChecks))
                            .child(SharedString::from(format!(
                                "{} / {}",
                                progress.done, progress.total
                            ))),
                    )
                })
                .when(session.diff.files > 0, |meta| {
                    meta.child(diff_stat(
                        session.diff.added,
                        session.diff.removed,
                        false,
                        cx,
                    ))
                })
                .child(div().flex_1())
                .when(
                    session.agent_status == AgentStatus::ReadyForReview,
                    |meta| {
                        meta.child(
                            Button::new(ids::home_review(id))
                                .primary()
                                .small()
                                .label("Review")
                                .on_click(move |_, _, cx| {
                                    review.update(cx, |cockpit, cx| cockpit.review_session(id, cx));
                                }),
                        )
                    },
                ),
        )
        .test_support()
        .into_any_element()
}

pub(super) fn project_row(
    cockpit: &Entity<Cockpit>,
    project: &Arc<Project>,
    last: Option<&Arc<TaskSession>>,
    now: DateTime<Utc>,
    cx: &App,
) -> AnyElement {
    let theme = cx.theme();
    let resumable = last
        .map(|last| last.id)
        .filter(|last| cockpit.read(cx).can_resume(*last, cx));
    let resume = cockpit.clone();
    h_flex()
        .id(ids::home_project(project.id))
        .h(size::ROW_XL)
        .gap(space::S3)
        .border_b_1()
        .border_color(theme.border)
        .group(ROW_GROUP)
        .child(glyph(
            stack_icon(project.stack.as_deref()),
            size::ICON,
            false,
            cx,
        ))
        .child(
            div()
                .flex_none()
                .font_medium()
                .child(SharedString::from(project.name.clone())),
        )
        .children(project.stack.clone().map(|stack| {
            div()
                .flex_none()
                .type_meta()
                .text_color(theme.muted_foreground)
                .child(SharedString::from(stack))
        }))
        .child(div().flex_1())
        .map(|row| match last {
            Some(last) => row
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .type_meta()
                        .text_color(theme.muted_foreground)
                        .child(SharedString::from(last.title.clone())),
                )
                .children(last.branch.clone().map(|branch| {
                    mono(branch, cx)
                        .min_w_0()
                        .truncate()
                        .text_color(theme.muted_foreground)
                }))
                .when(last.diff.files > 0, |row| {
                    row.child(
                        div()
                            .flex_none()
                            .type_meta()
                            .text_color(theme.muted_foreground)
                            .child(SharedString::from(format!(
                                "{} changed",
                                counted(last.diff.files as usize, "file")
                            ))),
                    )
                })
                .child(
                    div()
                        .flex_none()
                        .type_meta()
                        .text_color(theme.muted_foreground)
                        .child(SharedString::from(format!(
                            "{} {} ago",
                            status_label(last.agent_status),
                            age(last.updated_at, now)
                        ))),
                ),
            None => row.child(
                div()
                    .flex_none()
                    .type_meta()
                    .text_color(theme.muted_foreground)
                    .child("No sessions yet"),
            ),
        })
        .children(resumable.map(|last| {
            Button::new(ids::home_resume(last))
                .ghost()
                .small()
                .label("Resume")
                .on_click(move |_, window, cx| {
                    resume.update(cx, |cockpit, cx| {
                        cockpit.resume_session(last, window, cx);
                    });
                })
        }))
        .test_support()
        .into_any_element()
}
