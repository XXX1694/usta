use ade_bridge::Health;
use ade_core::{AgentKind, AgentStatus, TaskSession};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, SharedString, TestSupportExt, div};

use crate::cockpit::{Cockpit, Link, Standing};
use crate::ids;
use crate::tokens::{Type, space};
use crate::widgets::thinking;

const IN_TERMINAL: &str = "This session runs in the Terminal tab.";
const NOTHING_LEFT: &str = "This session left no messages.";
const WORKTREE_TAKEN: &str =
    "Another session works in this worktree now. This one can be resumed when that one is done.";
const WORKTREE_GONE: &str =
    "This session's worktree was removed. Its branch is still in the repository.";
const NO_HOOKS: &str =
    "Claude Code hooks are not installed in this project, so nothing shows here.";
const BROKEN_SETTINGS: &str =
    "Usta cannot read .claude/settings.local.json in this project, so nothing shows here.";
const STARTING: &str = "Waiting for Claude Code to start.";
const CONNECTED: &str = "Claude Code is connected. Write a message below.";
const SILENT: &str =
    "No events from Claude Code yet. If it is asking something, answer in the terminal.";
const RESUMABLE: &str = "This conversation can be picked up where it stopped.";
const THINKING: &str = "Thinking";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Terminal,
    Hooks,
    Resume,
}

fn state(cockpit: &Cockpit, session: &TaskSession, cx: &App) -> (&'static str, Option<Action>) {
    let running = cockpit
        .terminals()
        .read(cx)
        .running_agent(session.id, cx)
        .is_some();
    if !running {
        return match cockpit.can_resume(session.id, cx) {
            true => (RESUMABLE, Some(Action::Resume)),
            false if session.is_active() => (IN_TERMINAL, Some(Action::Terminal)),
            false => match cockpit.slot_standing(session) {
                Some(Standing::Taken) => (WORKTREE_TAKEN, None),
                Some(Standing::Gone) => (WORKTREE_GONE, None),
                _ => (NOTHING_LEFT, None),
            },
        };
    }
    if session.agent != AgentKind::Claude {
        return (IN_TERMINAL, Some(Action::Terminal));
    }
    let health = session
        .project_id
        .and_then(|project| cockpit.hook_health(project));
    match health {
        Some(Health::Missing | Health::Outdated) => (NO_HOOKS, Some(Action::Hooks)),
        Some(Health::Unreadable) => (BROKEN_SETTINGS, Some(Action::Terminal)),
        _ => match cockpit.agent_link(session) {
            Link::Heard => (CONNECTED, Some(Action::Terminal)),
            Link::Starting => (STARTING, Some(Action::Terminal)),
            Link::Silent => (SILENT, Some(Action::Terminal)),
        },
    }
}

pub(super) fn silent_bar(
    cockpit: &Entity<Cockpit>,
    session: &TaskSession,
    cx: &App,
) -> Option<AnyElement> {
    let view = cockpit.read(cx);
    let running = view.terminals().read(cx).running_agent(session.id, cx);
    let silent = session.agent == AgentKind::Claude
        && running.is_some()
        && view.agent_link(session) == Link::Silent;
    if !silent {
        return None;
    }
    let cockpit = cockpit.clone();
    Some(
        h_flex()
            .id(ids::SESSION_SILENT)
            .px(space::S1)
            .gap(space::S2)
            .type_meta()
            .text_color(cx.theme().muted_foreground)
            .child(div().flex_1().child(SILENT))
            .child(
                Button::new(ids::SESSION_SILENT_TERMINAL)
                    .ghost()
                    .small()
                    .label("Open terminal")
                    .on_click(move |_, window, cx| {
                        cockpit.update(cx, |cockpit, cx| cockpit.open_terminal(window, cx));
                    }),
            )
            .test_support()
            .into_any_element(),
    )
}

pub(super) fn resume_bar(
    cockpit: &Entity<Cockpit>,
    session: &TaskSession,
    cx: &App,
) -> Option<AnyElement> {
    if !cockpit.read(cx).can_resume(session.id, cx) {
        return None;
    }
    let id = session.id;
    let cockpit = cockpit.clone();
    Some(
        h_flex()
            .px(space::S1)
            .gap(space::S2)
            .type_meta()
            .text_color(cx.theme().muted_foreground)
            .child(div().flex_1().child(RESUMABLE))
            .child(
                Button::new(ids::SESSION_RESUME)
                    .ghost()
                    .small()
                    .label("Resume")
                    .on_click(move |_, window, cx| {
                        cockpit.update(cx, |cockpit, cx| {
                            cockpit.resume_session(id, window, cx);
                        });
                    }),
            )
            .into_any_element(),
    )
}

pub(super) fn blank(cockpit: &Entity<Cockpit>, session: &TaskSession, cx: &App) -> AnyElement {
    let (sentence, action) = state(cockpit.read(cx), session, cx);
    let id = session.id;
    let project = session.project_id;
    let cockpit = cockpit.clone();
    v_flex()
        .id(ids::SESSION_BLANK)
        .flex_1()
        .min_h_0()
        .items_center()
        .justify_center()
        .gap(space::S3)
        .text_color(cx.theme().muted_foreground)
        .child(sentence)
        .children(action.map(|action| {
            let (button, label) = match action {
                Action::Terminal => (ids::SESSION_OPEN_TERMINAL, "Open the terminal"),
                Action::Hooks => (ids::SESSION_INSTALL_HOOKS, "Install hooks"),
                Action::Resume => (ids::SESSION_RESUME, "Resume"),
            };
            Button::new(button)
                .ghost()
                .small()
                .label(label)
                .on_click(move |_, window, cx| {
                    cockpit.update(cx, |cockpit, cx| match action {
                        Action::Terminal => cockpit.open_terminal(window, cx),
                        Action::Hooks => {
                            if let Some(project) = project {
                                cockpit.install_hooks(project, cx);
                            }
                        }
                        Action::Resume => {
                            cockpit.resume_session(id, window, cx);
                        }
                    });
                })
        }))
        .test_support()
        .into_any_element()
}

pub(super) fn thinking_bar(session: &TaskSession, cx: &App) -> Option<AnyElement> {
    (session.agent_status == AgentStatus::Working).then(|| {
        h_flex()
            .id(ids::SESSION_THINKING)
            .px(space::S2)
            .gap(space::S2)
            .type_meta()
            .text_color(cx.theme().muted_foreground)
            .child(thinking(ids::thinking(session.id), cx))
            .child(
                div().min_w_0().truncate().child(SharedString::from(
                    session
                        .activity
                        .clone()
                        .unwrap_or_else(|| THINKING.to_owned()),
                )),
            )
            .test_support()
            .into_any_element()
    })
}
