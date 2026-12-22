use std::sync::Arc;

use ade_core::{AgentStatus, Project, TaskSession};
use chrono::{DateTime, Utc};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, SharedString, TestSupportExt, Window, div};

use super::fold::Steps;
use crate::brands::stack_tile;
use crate::cockpit::Cockpit;
use crate::fill;
use crate::format::{age, counted};
use crate::ids;
use crate::motion::hover_fill;
use crate::status::status_label;
use crate::surface::Card as _;
use crate::tokens::{Type, radius, size, space, width};
use crate::widgets::{ROW_GROUP, agent_mark, diff_stat, mono, status_chip};

pub(super) fn card(
    cockpit: &Entity<Cockpit>,
    session: &Arc<TaskSession>,
    project: Option<&Arc<Project>>,
    now: DateTime<Utc>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let id = session.id;
    let hover = fill::hover(cx);
    let (shown, track) = hover_fill(&ids::home_card(id), hover, window, cx);
    let steps = Steps::of(session, window, cx);
    let steps_toggle =
        (session.task_progress().total > 0).then(|| steps.toggle(session, window, cx));
    let steps_body = steps.body(session, window, cx);
    let theme = cx.theme();
    let waiting = session.agent_status == AgentStatus::NeedsYou;
    let line = session
        .attention
        .as_deref()
        .filter(|_| waiting)
        .or(session.activity.as_deref())
        .unwrap_or(&session.prompt);
    let open = cockpit.clone();
    let review = cockpit.clone();
    v_flex()
        .id(ids::home_card(id))
        .w_full()
        .relative()
        .gap(space::CARD_GAP)
        .waiting_card(waiting, cx)
        .cursor_pointer()
        .child(div().absolute().inset_0().rounded(radius::LG).bg(shown))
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
                .children(project.map(|project| {
                    div()
                        .min_w_0()
                        .truncate()
                        .child(SharedString::from(project.name.clone()))
                }))
                .children(steps_toggle)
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
                                .label("Review")
                                .on_click(move |_, _, cx| {
                                    review.update(cx, |cockpit, cx| cockpit.review_session(id, cx));
                                }),
                        )
                    },
                ),
        )
        .children(steps_body)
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
    let bright = theme.foreground;
    let read = last.map(|last| (cockpit.clone(), last.id));
    h_flex()
        .id(ids::home_project(project.id))
        .when_some(read, |row, (cockpit, last)| {
            row.cursor_pointer().on_click(move |_, _, cx| {
                cockpit.update(cx, |cockpit, cx| cockpit.open_session(last, cx));
            })
        })
        .h(size::ROW_XL)
        .gap(space::S3)
        .border_b_1()
        .border_color(theme.border)
        .group(ROW_GROUP)
        .child(stack_tile(
            project.stack.as_deref(),
            size::TILE_SM,
            size::ICON,
            cx,
        ))
        .child(
            div()
                .min_w_0()
                .max_w(width::NAME)
                .truncate()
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
                        .group_hover(ROW_GROUP, move |title| title.text_color(bright))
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
