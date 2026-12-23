use ade_core::{AgentKind, AgentStatus, GateStatus, Project, TaskSession, time};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Pixels, Role, SharedString, TestSupportExt, Window, div};

use super::controls::Room;
use super::{SessionView, composer, run};
use crate::column_head::{self, Rule};
use crate::emblem::emblem;
use crate::ids;
use crate::motion::progress;
use crate::status::{Tone, gate_sign, status_label};
use crate::theme::layout;
use crate::tokens::{Type, motion, sheet, size, space};
use crate::widgets::{diff_stat, dot, gate_label, status_chip, still_mark};

impl SessionView {
    pub(super) fn header(
        &self,
        session: &TaskSession,
        project: Option<&Project>,
        window: &Window,
        cx: &App,
    ) -> impl IntoElement + use<> {
        let theme = cx.theme();
        let view = self.cockpit.read(cx);
        let id = session.id;
        let pinned = view.is_pinned(id);
        let collapsed = !view.panel_shown();
        let corner = if view.sidebar_shown() {
            Pixels::ZERO
        } else {
            layout::CORNER_ROOM
        };
        let wide = self.room.get();
        let room = composer::room(wide - corner - layout::HEAD_TAKES);
        let inset = self.sheet().text_left(wide) - size::ICON - space::S2;
        let pin = self.cockpit.clone();
        let panel = self.cockpit.clone();
        let place = place(session, project);
        let hint = match place.is_empty() {
            true => session.title.clone(),
            false => format!("{}\n{place}", session.title),
        };
        let status = match session.waits_for_time(time::now()) {
            true => AgentStatus::Idle,
            false => session.agent_status,
        };
        let beside = self.sheet().annotated() && view.sidebar_shown();
        let since = self.finished.get(&id).copied();
        let proud = progress(true, since, motion::PRIDE, window, cx);
        let mark = || status_mark(session.agent, status, proud, cx);
        let tight = room == Room::Tight;
        let title = v_flex()
            .id(ids::SESSION_NAME)
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .type_running_head()
                    .map(|title| match tight {
                        true => title.text_ellipsis().line_clamp(2),
                        false => title.truncate(),
                    })
                    .child(SharedString::from(session.title.clone())),
            )
            .when(!place.is_empty() && !tight, |name| {
                name.child(
                    div()
                        .truncate()
                        .type_caption()
                        .text_color(theme.muted_foreground)
                        .child(SharedString::from(place)),
                )
            })
            .tooltip(move |window, cx| Tooltip::new(hint.clone()).build(window, cx))
            .test_support();
        let diff = session.diff;
        let changed = (diff.files > 0 && collapsed)
            .then(|| diff_stat(diff.added, diff.removed, false, cx).px(space::S2));
        let row = if beside {
            let margin = self.sheet().text_left(wide) - sheet::GAP;
            let notes = v_flex()
                .flex_none()
                .w(margin)
                .items_end()
                .child(h_flex().h(size::KEY).child(match status {
                    AgentStatus::Working | AgentStatus::NeedsYou | AgentStatus::ReadyForReview => {
                        mark().into_any_element()
                    }
                    _ => status_dot(status, cx).into_any_element(),
                }))
                .children(checks_sign(session.gate_status, cx));
            column_head::row(&self.cockpit, Pixels::ZERO, true, window, cx)
                .gap(sheet::GAP)
                .child(notes)
                .child(title)
                .children(changed)
        } else {
            column_head::row(&self.cockpit, inset, room == Room::Roomy, window, cx)
                .children((room > Room::Tight || status == AgentStatus::Working).then(mark))
                .child(title)
                .children(changed)
                .child(
                    h_flex()
                        .flex_none()
                        .px(space::S1)
                        .gap(space::S3)
                        .children(checks_sign(session.gate_status, cx))
                        .children(standing(status, room, cx)),
                )
        };
        let quiet = theme.muted_foreground;
        let row = row.child(
            h_flex()
                .flex_none()
                .gap(space::S0_5)
                .children(project.map(|_| run::run_button(&self.cockpit, id, cx).text_color(quiet)))
                .children((!tight).then(|| {
                    Button::new(ids::SESSION_PIN)
                        .ghost()
                        .text_color(quiet)
                        .icon(if pinned {
                            IconName::PinOff
                        } else {
                            IconName::Pin
                        })
                        .tooltip(if pinned { "Unpin" } else { "Pin" })
                        .on_click(move |_, _, cx| {
                            pin.update(cx, |cockpit, cx| cockpit.toggle_pin(id, cx));
                        })
                }))
                .child(
                    Button::new(ids::SESSION_PANEL_TOGGLE)
                        .ghost()
                        .text_color(quiet)
                        .icon(if collapsed {
                            IconName::PanelRightOpen
                        } else {
                            IconName::PanelRightClose
                        })
                        .tooltip(if collapsed {
                            "Show panel"
                        } else {
                            "Hide panel"
                        })
                        .on_click(move |_, _, cx| {
                            panel.update(cx, |cockpit, cx| cockpit.toggle_panel(cx));
                        }),
                ),
        );
        column_head::column_head(ids::SESSION_HEAD, Rule::Open, row, cx)
    }
}

fn place(session: &TaskSession, project: Option<&Project>) -> String {
    [
        project.map(|project| project.name.clone()),
        session.branch.clone(),
        session.slot.map(|slot| format!("worktree {slot}")),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" · ")
}

fn status_mark(
    agent: AgentKind,
    status: AgentStatus,
    proud: f32,
    cx: &App,
) -> impl IntoElement + use<> {
    status_sign(status, still_mark(agent, status, proud, cx))
}

fn status_dot(status: AgentStatus, cx: &App) -> impl IntoElement + use<> {
    status_sign(status, dot(Tone::from(status).color(cx)))
}

fn status_sign(status: AgentStatus, sign: impl IntoElement) -> impl IntoElement {
    let label = status_label(status);
    h_flex()
        .id(ids::SESSION_STATUS)
        .size(size::ICON)
        .justify_center()
        .role(Role::Image)
        .aria_label(label)
        .child(sign)
        .tooltip(move |window, cx| Tooltip::new(label).build(window, cx))
        .test_support()
}

fn checks_sign(status: GateStatus, cx: &App) -> Option<impl IntoElement + use<>> {
    if status == GateStatus::NotRun {
        return None;
    }
    let (icon, tint) = gate_sign(status, cx);
    let ink = tint.unwrap_or(cx.theme().muted_foreground);
    let id = ids::SESSION_CHECKS.into();
    Some(emblem(id, icon, gate_label(status), size::CAPTION_LINE, ink).test_support())
}

fn standing(status: AgentStatus, room: Room, cx: &App) -> Option<AnyElement> {
    if status == AgentStatus::Working {
        return None;
    }
    if room > Room::Tight {
        return Some(status_chip(status, cx).into_any_element());
    }
    Some(status_dot(status, cx).into_any_element())
}
