use ade_core::{AgentStatus, Project, TaskSession};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, SharedString, TestSupportExt, div};

use super::controls::Room;
use super::{SessionView, composer, run};
use crate::ids;
use crate::tokens::{Type, size, space, width};
use crate::widgets::{agent_mark, diff_stat, gate_chip, gate_label, status_chip};

impl SessionView {
    pub(super) fn header(&self, session: &TaskSession, project: Option<&Project>, cx: &App) -> Div {
        let theme = cx.theme();
        let view = self.cockpit.read(cx);
        let id = session.id;
        let pinned = view.is_pinned(id);
        let collapsed = !view.panel_shown();
        let room = composer::room(self.composer_width.get());
        let pin = self.cockpit.clone();
        let panel = self.cockpit.clone();
        let place = [
            project.map(|project| project.name.clone()),
            session.branch.clone(),
            session.slot.map(|slot| format!("worktree {slot}")),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ");
        h_flex()
            .flex_none()
            .h(size::BAR)
            .pl(space::S6)
            .pr(space::S3)
            .gap(space::S3)
            .border_b_1()
            .border_color(theme.border)
            .child(agent_mark(
                session.agent,
                session.agent_status,
                true,
                ids::pulse("header", id),
                cx,
            ))
            .child(
                div()
                    .min_w(if room == Room::Tight {
                        width::LABEL
                    } else {
                        width::NAME
                    })
                    .truncate()
                    .font_medium()
                    .child(SharedString::from(session.title.clone())),
            )
            .when(room > Room::Tight, |header| {
                header.child(
                    div()
                        .min_w_0()
                        .truncate()
                        .type_meta()
                        .text_color(theme.muted_foreground)
                        .child(SharedString::from(place.clone())),
                )
            })
            .child(div().flex_1())
            .when(session.diff.files > 0 && room > Room::Tight, |header| {
                header.child(diff_stat(
                    session.diff.added,
                    session.diff.removed,
                    true,
                    cx,
                ))
            })
            .children(
                gate_chip(session.gate_status, room == Room::Roomy, cx).map(|chip| {
                    let label = gate_label(session.gate_status);
                    chip.id(ids::SESSION_CHECKS)
                        .when(room < Room::Roomy, |chip| {
                            chip.tooltip(move |window, cx| {
                                Tooltip::new(label.clone()).build(window, cx)
                            })
                        })
                        .test_support()
                }),
            )
            .when(
                room > Room::Tight || session.agent_status != AgentStatus::Working,
                |header| header.child(status_chip(session.agent_status, cx)),
            )
            .child(
                h_flex()
                    .flex_none()
                    .gap(space::S0_5)
                    .children(project.map(|_| run::run_button(&self.cockpit, id, cx)))
                    .child(
                        Button::new(ids::SESSION_PIN)
                            .ghost()
                            .icon(if pinned {
                                IconName::PinOff
                            } else {
                                IconName::Pin
                            })
                            .tooltip(if pinned { "Unpin" } else { "Pin" })
                            .on_click(move |_, _, cx| {
                                pin.update(cx, |cockpit, cx| cockpit.toggle_pin(id, cx));
                            }),
                    )
                    .child(
                        Button::new(ids::SESSION_PANEL_TOGGLE)
                            .ghost()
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
            )
    }
}
