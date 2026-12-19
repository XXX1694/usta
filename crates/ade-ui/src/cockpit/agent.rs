use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ade_bridge::{Health, Installer};
use ade_core::{
    AgentKind, AgentStatus, BusEvent, PermissionMode, ProjectId, SessionId, TaskSession, UserReply,
};
use gpui_kit::{App, AppContext as _, Context, Window};

use super::{CenterView, Cockpit, PanelTab};
use crate::terminals::mode_steps;

const SUBMIT_DELAY: Duration = Duration::from_millis(150);
const SHIFT_TAB: &str = "\u{1b}[Z";
const RESUMING: &str = "Picking up the conversation";

impl Cockpit {
    pub fn use_hooks(&mut self, installer: Installer, cx: &mut Context<Self>) {
        self.hooks = Some(installer);
        self.review_hooks(cx);
    }

    pub fn hook_health(&self, project: ProjectId) -> Option<Health> {
        self.health.get(&project).copied()
    }

    pub fn install_hooks(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        self.reviewed.insert(project);
        self.look_at_hooks(project, true, cx);
    }

    pub(super) fn review_hooks(&mut self, cx: &mut Context<Self>) {
        if self.hooks.is_none() {
            return;
        }
        let known: Vec<ProjectId> = self
            .state
            .projects()
            .iter()
            .map(|project| project.id)
            .collect();
        self.health.retain(|project, _| known.contains(project));
        self.reviewed.retain(|project| known.contains(project));
        for project in known {
            if self.reviewed.insert(project) {
                self.look_at_hooks(project, false, cx);
            }
        }
    }

    fn look_at_hooks(&mut self, project: ProjectId, install: bool, cx: &mut Context<Self>) {
        let Some(installer) = self.hooks.clone() else {
            return;
        };
        let Some(root) = self.state.project(project).map(|known| known.root.clone()) else {
            return;
        };
        let job = cx.background_spawn(async move {
            let found = installer.health(&root);
            if !install && found != Health::Outdated {
                return found;
            }
            if let Err(error) = installer.install(&root) {
                tracing::warn!(%error, root = %root.display(), "Claude Code hooks were not installed");
            }
            installer.health(&root)
        });
        cx.spawn(async move |this, cx| {
            let health = job.await;
            this.update(cx, |this, cx| {
                if this.state.project(project).is_some() {
                    this.health.insert(project, health);
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn drop_hooks(&mut self, root: PathBuf, cx: &mut Context<Self>) {
        let Some(installer) = self.hooks.clone() else {
            return;
        };
        cx.background_spawn(async move {
            if let Err(error) = installer.remove(&root) {
                tracing::warn!(%error, root = %root.display(), "Claude Code hooks were not removed");
            }
        })
        .detach();
    }

    pub fn can_send(&self, cx: &App) -> bool {
        self.selected
            .is_some_and(|session| self.terminals.read(cx).running_agent(session, cx).is_some())
    }

    pub fn send_prompt(&mut self, text: &str, cx: &mut Context<Self>) -> bool {
        let text = text.trim();
        let view = self
            .selected
            .filter(|_| !text.is_empty())
            .and_then(|session| self.terminals.read(cx).running_agent(session, cx));
        let Some(view) = view else {
            return false;
        };
        view.update(cx, |view, cx| view.paste_text(text, cx));
        let pause = cx.background_executor().timer(SUBMIT_DELAY);
        cx.spawn(async move |_, cx| {
            pause.await;
            view.update(cx, |view, cx| view.type_text("\r", cx));
        })
        .detach();
        true
    }

    pub fn switch_mode(&mut self, id: SessionId, mode: PermissionMode, cx: &mut Context<Self>) {
        let Some(current) = self.state.session(id).cloned() else {
            return;
        };
        if current.permission_mode == mode {
            return;
        }
        let claude = self
            .terminals
            .read(cx)
            .running_agent(id, cx)
            .filter(|_| current.agent == AgentKind::Claude);
        if let Some(view) = claude {
            let keys = SHIFT_TAB.repeat(mode_steps(current.permission_mode, mode));
            view.update(cx, |view, cx| view.type_text(&keys, cx));
        }
        self.reply(UserReply::PermissionMode {
            session_id: id,
            mode,
        });
        if self.terminals.read(cx).tabs(id).is_empty() {
            return;
        }
        let mut session = TaskSession::clone(&current);
        session.permission_mode = mode;
        session.touch();
        self.dispatch(BusEvent::Session(Arc::new(session)), cx);
    }

    pub fn can_resume(&self, id: SessionId, cx: &App) -> bool {
        self.state.session(id).is_some_and(|session| {
            session.agent == AgentKind::Claude && session.agent_session.is_some()
        }) && self.terminals.read(cx).running_agent(id, cx).is_none()
    }

    pub fn resume_session(
        &mut self,
        id: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.can_resume(id, cx) {
            return false;
        }
        let Some(mut session) = self
            .state
            .session(id)
            .map(|known| TaskSession::clone(known))
        else {
            return false;
        };
        let Some(conversation) = session.agent_session.clone() else {
            return false;
        };
        self.open_session(id, cx);
        let started = self.terminals.update(cx, |terminals, cx| {
            terminals.resume_agent(&session, &conversation, window, cx)
        });
        if started.is_none() {
            return false;
        }
        session.agent_status = AgentStatus::Idle;
        session.activity = Some(RESUMING.to_owned());
        session.attention = None;
        session.touch();
        self.dispatch(BusEvent::Session(Arc::new(session)), cx);
        self.view = CenterView::Session;
        self.panel_tab = PanelTab::Terminal;
        self.panel_collapsed = false;
        cx.notify();
        true
    }
}
