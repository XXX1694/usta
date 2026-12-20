use std::sync::Arc;

use ade_core::{AgentStatus, Project, TaskSession, time};
use chrono::{DateTime, Utc};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::{ActiveTheme, Sizable, StyledExt, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Entity, SharedString, TestSupportExt, div};

use crate::cockpit::Cockpit;
use crate::format::{age, counted};
use crate::marks::stack_icon;
use crate::status::status_label;
use crate::theme::layout;
use crate::tokens::{Type, glow, radius, size, space};
use crate::widgets::{
    ROW_GROUP, agent_mark, diff_stat, glyph, inline_icon, lit_primary, mono, section_label,
    status_chip, waiting_border,
};
use crate::{ids, new_session, projects};

pub fn home(cockpit: &Entity<Cockpit>, cx: &App) -> AnyElement {
    let view = cockpit.read(cx);
    let state = view.state();
    let now = time::now();
    let pending = state.pending();
    let mut shown = pending.clone();
    if !view.pending_only() {
        shown.extend(state.in_progress());
    }
    let cards: Vec<AnyElement> = shown
        .into_iter()
        .map(|session| card(cockpit, session, state.project_of(session), now, cx))
        .collect();
    let quiet: Vec<AnyElement> = state
        .quiet_projects()
        .into_iter()
        .map(|(project, last)| project_row(cockpit, project, last, now, cx))
        .collect();
    let summary = format!(
        "{} · {} in {}",
        match pending.len() {
            0 => "Nothing is waiting for you".to_owned(),
            count => format!("{count} waiting for you"),
        },
        counted(state.active_sessions().count(), "session"),
        counted(state.projects().len(), "project"),
    );
    let body = v_flex()
        .w_full()
        .max_w(layout::INBOX_WIDTH)
        .mx_auto()
        .px(space::S8)
        .pt(space::S8)
        .pb(space::S12)
        .gap(space::S6)
        .child(header(cockpit, summary, view.pending_only(), cx))
        .child(if cards.is_empty() {
            empty(cockpit, view.pending_only(), cx)
        } else {
            v_flex().gap(space::S2).children(cards)
        })
        .when(!quiet.is_empty(), |body| {
            body.child(
                v_flex()
                    .gap(space::S1)
                    .child(section_label("Projects", cx))
                    .children(quiet),
            )
        });
    div()
        .id(ids::HOME_SCROLL)
        .size_full()
        .child(body)
        .overflow_y_scrollbar()
        .into_any_element()
}

fn header(cockpit: &Entity<Cockpit>, summary: String, pending_only: bool, cx: &App) -> Div {
    let toggle = cockpit.clone();
    let launcher = cockpit.clone();
    h_flex()
        .items_end()
        .justify_between()
        .gap(space::S4)
        .child(
            v_flex()
                .min_w_0()
                .gap(space::S1)
                .child(div().type_heading().font_semibold().child("Home"))
                .child(
                    div()
                        .type_meta()
                        .text_color(cx.theme().muted_foreground)
                        .child(SharedString::from(summary)),
                ),
        )
        .child(
            h_flex()
                .flex_none()
                .gap(space::S4)
                .child(
                    Switch::new(ids::HOME_PENDING)
                        .small()
                        .label("Pending")
                        .checked(pending_only)
                        .on_click(move |checked, _, cx| {
                            toggle.update(cx, |cockpit, cx| {
                                cockpit.set_pending_only(*checked, cx);
                            });
                        }),
                )
                .child(lit_primary(
                    Button::new(ids::HOME_NEW_SESSION)
                        .primary()
                        .small()
                        .label("New session")
                        .on_click(move |_, window, cx| {
                            new_session::open(&launcher, None, window, cx);
                        }),
                    true,
                    cx,
                )),
        )
}

fn empty(cockpit: &Entity<Cockpit>, pending_only: bool, cx: &App) -> Div {
    let show_all = cockpit.clone();
    let start = cockpit.clone();
    let has_projects = !cockpit.read(cx).state().projects().is_empty();
    let sentence = match (pending_only, has_projects) {
        (true, _) => "Nothing is waiting for you.",
        (false, true) => "No sessions are running.",
        (false, false) => "Add a project folder to start a session in it.",
    };
    v_flex()
        .items_center()
        .gap(space::S3)
        .py(space::S12)
        .text_color(cx.theme().muted_foreground)
        .child(sentence)
        .child(if pending_only {
            Button::new(ids::HOME_SHOW_ALL)
                .ghost()
                .small()
                .label("Show all sessions")
                .on_click(move |_, _, cx| {
                    show_all.update(cx, |cockpit, cx| cockpit.set_pending_only(false, cx));
                })
        } else if has_projects {
            Button::new(ids::HOME_START)
                .ghost()
                .small()
                .label("New session")
                .on_click(move |_, window, cx| new_session::open(&start, None, window, cx))
        } else {
            Button::new(ids::HOME_START)
                .ghost()
                .small()
                .label("Add project")
                .on_click(move |_, window, cx| {
                    projects::pick(&start, window, cx, |_, _, _| {});
                })
        })
}

fn card(
    cockpit: &Entity<Cockpit>,
    session: &Arc<TaskSession>,
    project: Option<&Arc<Project>>,
    now: DateTime<Utc>,
    cx: &App,
) -> AnyElement {
    let theme = cx.theme();
    let id = session.id;
    let hover = theme.muted;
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
        .px(space::S4)
        .py(space::S3)
        .gap(space::S1)
        .rounded(radius::LG)
        .border_1()
        .border_color(waiting_border(waiting, cx))
        .bg(theme.background)
        .when(waiting, |card| card.shadow(glow(theme.ring)))
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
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

fn project_row(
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
