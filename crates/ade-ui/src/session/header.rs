use ade_core::{AgentStatus, GateStatus, Project, TaskSession};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Pixels, SharedString, TestSupportExt, Window, div};

use super::controls::Room;
use super::{SessionView, composer, run};
use crate::column_head::{self, Rule};
use crate::ids;
use crate::status::{Tone, status_label};
use crate::theme::layout;
use crate::tokens::{Type, size, space};
use crate::widgets::{diff_stat, dot, gate_chip, gate_label, list_mark, status_chip};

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
        let status = session.agent_status;
        let row = column_head::row(&self.cockpit, inset, room == Room::Roomy, window, cx)
            .child(list_mark(
                session.agent,
                status,
                true,
                ids::pulse("header", id),
                cx,
            ))
            .child(
                v_flex()
                    .id(ids::SESSION_NAME)
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .type_running_head()
                            .child(SharedString::from(session.title.clone())),
                    )
                    .when(!place.is_empty(), |name| {
                        name.child(
                            div()
                                .truncate()
                                .type_caption()
                                .text_color(theme.muted_foreground)
                                .child(SharedString::from(place)),
                        )
                    })
                    .tooltip(move |window, cx| Tooltip::new(hint.clone()).build(window, cx))
                    .test_support(),
            )
            .child(
                h_flex()
                    .flex_none()
                    .px(space::S2)
                    .gap(space::S3)
                    .when(session.diff.files > 0 && collapsed, |facts| {
                        let diff = session.diff;
                        facts.child(diff_stat(diff.added, diff.removed, false, cx))
                    })
                    .children(checks(session.gate_status, room, cx))
                    .children(standing(status, room, cx)),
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
            );
        column_head::column_head(ids::SESSION_HEAD, theme.background, Rule::Open, row, cx)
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

fn checks(status: GateStatus, room: Room, cx: &App) -> Option<impl IntoElement + use<>> {
    let worded = room == Room::Roomy;
    let label = gate_label(status);
    gate_chip(status, worded, cx).map(|chip| {
        chip.id(ids::SESSION_CHECKS)
            .when(!worded, |chip| {
                chip.tooltip(move |window, cx| Tooltip::new(label.clone()).build(window, cx))
            })
            .test_support()
    })
}

fn standing(status: AgentStatus, room: Room, cx: &App) -> Option<AnyElement> {
    if status == AgentStatus::Working {
        return None;
    }
    if room > Room::Tight {
        return Some(status_chip(status, cx).into_any_element());
    }
    let mark = div()
        .id(ids::SESSION_STATUS)
        .child(dot(Tone::from(status).color(cx)))
        .tooltip(move |window, cx| Tooltip::new(status_label(status)).build(window, cx))
        .test_support();
    Some(mark.into_any_element())
}
