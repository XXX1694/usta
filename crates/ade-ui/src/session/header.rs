use ade_core::{AgentStatus, GateStatus, Project, TaskSession, time};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Pixels, Role, SharedString, TestSupportExt, Window, div};

use super::controls::Room;
use super::{SessionView, composer, run};
use crate::cockpit::Cockpit;
use crate::column_head::{self, Rule};
use crate::emblem::emblem;
use crate::figures::quiet_stat;
use crate::ids;
use crate::signal;
use crate::status::gate_label;
use crate::status::{Tone, gate_sign, status_label};
use crate::theme::layout;
use crate::tokens::{Type, sheet, size, space};
use crate::variants::strip;
use crate::widgets::dot;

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
            layout::CORNER_ROOM.px()
        };
        let wide = self.room.get();
        let room = composer::room(wide - corner - layout::HEAD_TAKES);
        let inset = self.sheet().text_left(wide) - size::ICON - space::S2;
        let pin = self.cockpit.clone();
        let panel = self.cockpit.clone();
        let place = place(session, project);
        let hint = match place.is_empty() {
            true => session.shown_title().to_owned(),
            false => format!("{}\n{place}", session.shown_title()),
        };
        let status = match session.waits_for_time(time::now()) {
            true => AgentStatus::Idle,
            false => session.agent_status,
        };
        let beside = self.sheet().annotated() && view.sidebar_shown();
        let tight = room <= Room::Tight;
        let title = v_flex()
            .id(ids::SESSION_NAME)
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .type_running_head()
                    .truncate()
                    .child(SharedString::from(session.shown_title().to_owned())),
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
            .test_support();
        let diff = session.diff;
        let changed = (diff.files > 0 && collapsed).then(|| {
            quiet_stat(&ids::session_figures(id), diff.added, diff.removed, cx).px(space::S2)
        });
        let row = if beside {
            let margin = self.sheet().text_left(wide) - sheet::GAP;
            let notes = v_flex()
                .flex_none()
                .w(margin)
                .items_end()
                .children(sign_of_the_work(session, view, cx));
            column_head::row(&self.cockpit, Pixels::ZERO, true, window, cx)
                .gap(sheet::GAP)
                .child(notes)
                .child(title)
                .children(changed)
        } else {
            column_head::row(&self.cockpit, inset, room == Room::Roomy, window, cx)
                .child(title)
                .children(changed)
                .child(
                    h_flex()
                        .flex_none()
                        .px(space::S1)
                        .gap(space::S3)
                        .children(sign_of_the_work(session, view, cx))
                        .children(
                            (!view.sidebar_shown() && tells(status))
                                .then(|| status_dot(status, cx)),
                        ),
                )
        };
        let quiet = theme.muted_foreground;
        let row = row.children(strip::way_back(&self.cockpit, id, cx));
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
                        .tooltip(if pinned {
                            say::session::unpin()
                        } else {
                            say::session::pin()
                        })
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
                            say::session::show_panel()
                        } else {
                            say::session::hide_panel()
                        })
                        .on_click(move |_, _, cx| {
                            panel.update(cx, |cockpit, cx| cockpit.toggle_panel(cx));
                        }),
                ),
        );
        column_head::column_head(ids::SESSION_HEAD, Rule::Open, row, cx)
    }
}

fn tells(status: AgentStatus) -> bool {
    matches!(
        status,
        AgentStatus::GateFailed | AgentStatus::Failed | AgentStatus::ReadyForReview
    )
}

pub(super) fn place(session: &TaskSession, project: Option<&Project>) -> String {
    [
        project.map(|project| project.name.clone()),
        session.branch.clone(),
        session.slot.map(say::session::worktree),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" · ")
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

fn sign_of_the_work(session: &TaskSession, view: &Cockpit, cx: &App) -> Option<AnyElement> {
    if view.pr_told(session.id).is_none() {
        return checks_sign(session, cx).map(IntoElement::into_any_element);
    }
    let line = signal::of(session, view, time::now());
    let sign = h_flex()
        .id(ids::SESSION_CHECKS)
        .size(size::ICON)
        .justify_center()
        .role(Role::Image)
        .aria_label(signal::spoken(session, &line))
        .child(signal::sign(session.agent, line.sign, false, cx))
        .test_support();
    Some(sign.into_any_element())
}

fn checks_sign(session: &TaskSession, cx: &App) -> Option<impl IntoElement + use<>> {
    let status = session.gate_status;
    let is_old = status == GateStatus::Passed && session.agent_status == AgentStatus::Working;
    if status == GateStatus::NotRun || is_old {
        return None;
    }
    let (icon, tint) = gate_sign(status, cx);
    let ink = tint.unwrap_or(cx.theme().muted_foreground);
    let id = ids::SESSION_CHECKS.into();
    Some(emblem(id, icon, gate_label(status), size::KEY.px(), ink).test_support())
}
