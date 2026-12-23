use ade_bridge::Health;
use ade_core::{AgentKind, TaskSession};
use gpui_kit::component::button::Button;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Entity, TestSupportExt, div};

use crate::cockpit::{Cockpit, Link, Standing};
use crate::first_tasks;
use crate::ids;
use crate::tokens::{Type, space, width};
use crate::words::Words as _;

const IN_TERMINAL: &str = "Runs in the terminal";
const NOTHING_LEFT: &str = "No messages";
const WORKTREE_TAKEN: &str = "Another session holds the worktree. Resume when it is done.";
const WORKTREE_GONE: &str = "The worktree was removed, its branch is still there";
const NO_HOOKS: &str = "Claude Code hooks are not installed";
const BROKEN_SETTINGS: &str = "Nothing shows until .claude/settings.local.json is fixed";
const STARTING: &str = "Claude Code is starting";
const CONNECTED: &str = "Claude Code is ready";
const SILENT: &str = "Claude Code is silent, it may be asking in the terminal";
const RESUMABLE: &str = "Session ended";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Terminal,
    Hooks,
    Resume,
}

fn state(cockpit: &Cockpit, session: &TaskSession, cx: &App) -> (&'static str, Option<Action>) {
    if !cockpit.has_agent(session.id, cx) {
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
            Link::Heard => (CONNECTED, None),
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
            .w_full()
            .gap(space::S2)
            .type_meta()
            .text_color(cx.theme().muted_foreground)
            .child(div().flex_1().child(SILENT))
            .child(
                Button::new(ids::SESSION_SILENT_TERMINAL)
                    .label("Open terminal")
                    .word(cx.theme().foreground, cx)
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
            .w_full()
            .gap(space::S2)
            .type_meta()
            .text_color(cx.theme().muted_foreground)
            .child(div().flex_1().child(RESUMABLE))
            .child(
                Button::new(ids::SESSION_RESUME)
                    .label("Resume")
                    .word(cx.theme().foreground, cx)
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
    let can_begin = matches!(sentence, STARTING | CONNECTED);
    let examples = can_begin
        .then(|| first_tasks::examples(cockpit, session, cx))
        .flatten();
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
        .type_prose()
        .text_color(cx.theme().muted_foreground)
        .child(div().max_w(width::SAMPLE).text_center().child(sentence))
        .children(examples)
        .children(action.map(|action| {
            let (button, label) = match action {
                Action::Terminal => (ids::SESSION_OPEN_TERMINAL, "Open terminal"),
                Action::Hooks => (ids::SESSION_INSTALL_HOOKS, "Install hooks"),
                Action::Resume => (ids::SESSION_RESUME, "Resume"),
            };
            Button::new(button)
                .label(label)
                .offered(cx.theme().foreground, cx)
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
