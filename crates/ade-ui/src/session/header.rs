use ade_core::{Project, TaskSession};
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, Sizable, StyledExt, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{App, Div, SharedString, TestSupportExt, div};

use super::{SessionView, run};
use crate::ids;
use crate::tokens::{Type, size, space};
use crate::widgets::{agent_mark, diff_stat, gate_chip, status_chip};

impl SessionView {
    pub(super) fn header(&self, session: &TaskSession, project: Option<&Project>, cx: &App) -> Div {
        let theme = cx.theme();
        let view = self.cockpit.read(cx);
        let id = session.id;
        let pinned = view.is_pinned(id);
        let collapsed = view.panel_collapsed();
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
                    .min_w_0()
                    .truncate()
                    .font_medium()
                    .child(SharedString::from(session.title.clone())),
            )
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .type_meta()
                    .text_color(theme.muted_foreground)
                    .child(SharedString::from(place)),
            )
            .child(div().flex_1())
            .when(session.diff.files > 0, |header| {
                header.child(diff_stat(
                    session.diff.added,
                    session.diff.removed,
                    true,
                    cx,
                ))
            })
            .children(
                gate_chip(session.gate_status, cx)
                    .map(|chip| chip.id(ids::SESSION_CHECKS).test_support()),
            )
            .child(status_chip(session.agent_status, cx))
            .child(
                h_flex()
                    .flex_none()
                    .gap(space::S0_5)
                    .children(project.map(|_| run::run_button(&self.cockpit, id, cx)))
                    .child(
                        Button::new(ids::SESSION_PIN)
                            .ghost()
                            .small()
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
                            .small()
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
