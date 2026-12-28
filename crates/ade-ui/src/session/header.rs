use ade_core::{
    AgentKind, AgentStatus, GateStatus, Project, SessionId, TaskSession, Tone as Proven, time,
};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Pixels, Role, SharedString, TestSupportExt, Window, div};

use super::controls::Room;
use super::{SessionView, composer, run};
use crate::bar;
use crate::cockpit::Cockpit;
use crate::column_head::{self, Rule};
use crate::figures::quiet_stat;
use crate::forge::PrMood;
use crate::ids;
use crate::phone;
use crate::pill::{Says, pill};
use crate::pulse::in_time;
use crate::session_sign::dots_of;
use crate::status::{name_of, status_label};
use crate::theme::layout;
use crate::tokens::{Type, motion, sheet, size, space, workline};
use crate::variants::strip;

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
        let whole = whole_place(session, project);
        let hint = match whole.is_empty() {
            true => session.shown_title().to_owned(),
            false => format!("{}\n{whole}", session.shown_title()),
        };
        let place = place(session, project);
        let status = match session.waits_for_time(time::now()) {
            true => AgentStatus::Idle,
            false => session.rests_as(),
        };
        let is_alone = !view.sidebar_shown() && !bar::is_shown(view, cx);
        let status = match status == AgentStatus::ReadyForReview && has_fallen(session, view) {
            true => AgentStatus::GateFailed,
            false if view.asks_at_rest(id) => AgentStatus::Idle,
            false => status,
        };
        let beside = self.sheet().annotated() && view.sidebar_shown();
        let tight = room <= Room::Tight;
        let hangs = view.sidebar_shown();
        let own = h_flex()
            .id(ids::SESSION_SIGN)
            .flex_none()
            .size(size::ICON)
            .h(size::META_LINE + space::S0_5)
            .justify_center()
            .child(own_sign(id, status == AgentStatus::Working, cx))
            .when(hangs, |own| {
                own.absolute().top_0().left(-(size::ICON + space::S3))
            })
            .test_support();
        let name = div()
            .min_w_0()
            .type_running_head()
            .truncate()
            .child(SharedString::from(session.shown_title().to_owned()));
        let title = v_flex()
            .id(ids::SESSION_NAME)
            .relative()
            .flex_1()
            .min_w_0()
            .when(self.may_have_a_line(session, cx), |name| {
                name.pb(workline::UNDER_THE_NAME)
            })
            .child(h_flex().min_w_0().gap(space::S2).child(own).child(name))
            .when(!place.is_empty(), |name| {
                name.child(
                    div()
                        .truncate()
                        .when(!hangs, |place| place.pl(size::ICON + space::S2))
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
            column_head::row(&self.cockpit, Pixels::ZERO, true, window, cx)
                .gap(sheet::GAP)
                .child(div().flex_none().w(margin))
                .child(title)
                .children(changed)
        } else {
            column_head::row(&self.cockpit, inset, room == Room::Roomy, window, cx)
                .child(title)
                .children(changed)
                .children(said(status, id).filter(|_| is_alone).map(|says| {
                    h_flex()
                        .flex_none()
                        .px(space::S1)
                        .child(state(status, says, cx))
                }))
        };
        let quiet = theme.muted_foreground;
        let row = row.children(strip::way_back(&self.cockpit, id, cx));
        let row = row.child(
            h_flex()
                .flex_none()
                .gap(space::S0_5)
                .children(project.map(|_| run::run_button(&self.cockpit, id, cx).text_color(quiet)))
                .children(phone::sign(&self.cockpit, id, tight, window, cx))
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
        let rule = match self.has_a_line(id, cx) {
            true => Rule::Ruled,
            false => Rule::Open,
        };
        column_head::column_head(ids::SESSION_HEAD, rule, row, cx)
    }
}

fn has_fallen(session: &TaskSession, cockpit: &Cockpit) -> bool {
    let evidence = cockpit.evidence_of(session);
    let is_broken = evidence.is_some_and(|evidence| evidence.tone == Proven::Failed);
    let pr = cockpit.pr_told(session.id);
    let waits = pr.is_some_and(|(mood, _)| mood == PrMood::NeedsYou);
    session.gate_status == GateStatus::Failed || is_broken || waits
}

fn own_sign(session: SessionId, runs: bool, cx: &App) -> AnyElement {
    let dots = dots_of(session);
    if !runs || cx.reduce_motion() {
        return dots.sign(None).into_any_element();
    }
    in_time(motion::SIGN_RUNS, move |at| {
        dots.sign(Some(at)).into_any_element()
    })
    .into_any_element()
}

fn said(status: AgentStatus, session: SessionId) -> Option<Says> {
    match status {
        AgentStatus::Working => Some(Says::Works(session)),
        AgentStatus::NeedsYou => Some(Says::Waits),
        AgentStatus::ReadyForReview => Some(Says::Passed),
        AgentStatus::GateFailed | AgentStatus::Failed => Some(Says::Failed),
        AgentStatus::Idle | AgentStatus::Done => None,
    }
}

fn place(session: &TaskSession, project: Option<&Project>) -> String {
    joined([
        project.map(|project| project.name.clone()),
        other_agent(session),
        session.slot.map(say::session::worktree),
    ])
}

pub(super) fn whole_place(session: &TaskSession, project: Option<&Project>) -> String {
    joined([
        project.map(|project| project.name.clone()),
        other_agent(session),
        session.branch.clone(),
        session.slot.map(say::session::worktree),
    ])
}

fn other_agent(session: &TaskSession) -> Option<String> {
    let is_another = session.agent != AgentKind::Claude;
    is_another.then(|| name_of(session).to_owned())
}

fn joined<const MANY: usize>(parts: [Option<String>; MANY]) -> String {
    let parts: Vec<String> = parts.into_iter().flatten().collect();
    parts.join(" · ")
}

fn state(status: AgentStatus, says: Says, cx: &App) -> impl IntoElement + use<> {
    let label = status_label(status);
    pill(ids::SESSION_STATUS, label, says, cx)
        .role(Role::Image)
        .aria_label(label)
        .test_support()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn another_agent_is_named_before_what_a_narrow_head_cuts() {
        let mut session = TaskSession::new("Split", "Split it", "/work/harbor");
        let project = Project::new("harbor", "/work/harbor");
        session.slot = Some(3);
        assert_eq!(place(&session, Some(&project)), "harbor · worktree 3");
        session.agent = AgentKind::Codex;
        assert_eq!(
            place(&session, Some(&project)),
            "harbor · Codex · worktree 3"
        );
    }
}
