use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ade_bridge::{Health, Installer};
use ade_core::{AgentKind, AgentStatus, BusEvent, ProjectId, SessionId, TaskSession};
use gpui_kit::{App, AppContext as _, Context, Entity, Window};

use super::{CenterView, Cockpit, PanelTab, Trouble};
use crate::terminal::TerminalView;

const SUBMIT_DELAY: Duration = Duration::from_millis(150);
const NOT_SENT: &str = "The message was not sent";
const PRESS_ENTER: &str =
    "The agent started asking something. Answer it, then press Enter in the terminal.";
const NOT_INSTALLED: &str = "Claude Code hooks were not installed";
const NOT_REMOVED: &str = "Claude Code hooks were not removed";
const HOOK_FILE: &str = ".claude/settings.local.json";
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
                return (found, None);
            }
            let failed = installer.install(&root).err().map(|error| {
                tracing::warn!(%error, root = %root.display(), "Claude Code hooks were not installed");
                Trouble::new(
                    format!("hooks-{}", root.display()),
                    NOT_INSTALLED,
                    format!("Fix {HOOK_FILE}, then Install hooks again. {error}"),
                )
            });
            (installer.health(&root), failed)
        });
        cx.spawn(async move |this, cx| {
            let (health, failed) = job.await;
            this.update(cx, |this, cx| {
                if let Some(failed) = failed {
                    this.report(failed, cx);
                }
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
        let job = cx.background_spawn(async move {
            installer.remove(&root).err().map(|error| {
                tracing::warn!(%error, root = %root.display(), "Claude Code hooks were not removed");
                Trouble::new(
                    format!("hooks-{}", root.display()),
                    NOT_REMOVED,
                    format!(
                        "Remove the Usta entries from {} yourself. {error}",
                        Installer::settings_path(&root).display()
                    ),
                )
            })
        });
        cx.spawn(async move |this, cx| {
            if let Some(failed) = job.await {
                this.update(cx, |this, cx| this.report(failed, cx)).ok();
            }
        })
        .detach();
    }

    pub fn send_prompt(&mut self, text: &str, cx: &mut Context<Self>) -> bool {
        self.selected
            .is_some_and(|session| self.send_prompt_to(session, text, cx))
    }

    pub fn send_prompt_to(
        &mut self,
        session: SessionId,
        text: &str,
        cx: &mut Context<Self>,
    ) -> bool {
        let text = text.trim();
        let ready = !text.is_empty() && self.send_block_for(session, cx).is_none();
        if ready && self.stand_in_hears(session, text) {
            return true;
        }
        let view = ready
            .then(|| self.terminals.read(cx).running_agent(session, cx))
            .flatten();
        let Some(view) = view else {
            return false;
        };
        view.update(cx, |view, cx| view.paste_text(text, cx));
        let pause = cx.background_executor().timer(SUBMIT_DELAY);
        cx.spawn(async move |this, cx| {
            pause.await;
            this.update(cx, |this, cx| this.submit_pasted(session, view, cx))
                .ok();
        })
        .detach();
        true
    }

    fn submit_pasted(
        &mut self,
        session: SessionId,
        view: Entity<TerminalView>,
        cx: &mut Context<Self>,
    ) {
        let same_agent = self.terminals.read(cx).running_agent(session, cx).as_ref() == Some(&view);
        if same_agent && self.send_block_for(session, cx).is_none() {
            view.update(cx, |view, cx| view.type_text("\r", cx));
        } else {
            self.report(
                Trouble::new(format!("unsent-{session}"), NOT_SENT, PRESS_ENTER),
                cx,
            );
        }
    }

    pub fn can_resume(&self, id: SessionId, cx: &App) -> bool {
        self.state.session(id).is_some_and(|session| {
            session.agent == AgentKind::Claude
                && session.agent_session.is_some()
                && self.can_return_to_its_worktree(session)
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
        let in_slot = self
            .state
            .session(id)
            .is_some_and(|session| session.slot.is_some());
        if in_slot {
            self.resume_in_slot(id, window, cx)
        } else {
            self.resume_now(id, true, window, cx)
        }
    }

    pub(super) fn resume_now(
        &mut self,
        id: SessionId,
        front: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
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
        if front {
            self.open_session(id, cx);
        } else {
            self.load_history(id, cx);
        }
        let started = self.terminals.update(cx, |terminals, cx| {
            if session.slot.is_some() {
                terminals.share_caches(id);
            }
            terminals.resume_agent(&session, &conversation, front, window, cx)
        });
        if started.is_none() {
            return false;
        }
        session.agent_status = AgentStatus::Idle;
        session.activity = Some(RESUMING.to_owned());
        session.attention = None;
        session.touch();
        self.dispatch(BusEvent::Session(Arc::new(session)), cx);
        if front {
            self.view = CenterView::Session;
            self.panel_tab = PanelTab::Terminal;
            self.reveal_panel();
        }
        cx.notify();
        true
    }
}
