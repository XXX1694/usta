use std::path::PathBuf;

use ade_bridge::Health;
use ade_core::{AgentKind, ProjectId, SessionId};
use gpui_kit::{AppContext as _, Context};

use super::Cockpit;
use super::agent::Wanted;

impl Cockpit {
    pub(super) fn looks_at_the_hooks_of(&mut self, id: SessionId, cx: &mut Context<Self>) {
        let Some(session) = self.state.session(id).filter(|it| it.slot.is_none()) else {
            return;
        };
        let (kind, project) = (session.agent, session.project_id);
        let Some(project) = project.filter(|_| self.hooks.is_some()) else {
            return;
        };
        let health = self.hook_health(project);
        if matches!(health, Some(Health::Installed | Health::Unreadable)) {
            return;
        }
        match kind {
            AgentKind::Claude => {
                self.health.remove(&project);
                self.look_at_hooks(project, Wanted::Look, cx);
            }
            AgentKind::Shell if !self.grounds.was_left(project) => self.keeps_hooks_up(project, cx),
            AgentKind::Shell | AgentKind::Codex | AgentKind::Acp => {}
        }
    }

    pub(super) fn brings_wiped_hooks_back(
        &self,
        project: ProjectId,
        root: PathBuf,
        cx: &mut Context<Self>,
    ) {
        let is_installed = move |this: &Self| this.hook_health(project) == Some(Health::Installed);
        let Some(installer) = self.hooks.clone().filter(|_| is_installed(self)) else {
            return;
        };
        let look = cx.background_spawn(async move {
            let found = installer.health(&root);
            matches!(found, Health::Missing | Health::Outdated) && root.is_dir()
        });
        cx.spawn(async move |this, cx| {
            if !look.await {
                return;
            }
            this.update(cx, |this, cx| {
                if is_installed(this) {
                    this.keeps_hooks_up(project, cx);
                }
            })
            .ok();
        })
        .detach();
    }
}
