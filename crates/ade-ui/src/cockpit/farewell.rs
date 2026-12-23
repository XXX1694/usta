use std::path::PathBuf;

use ade_bridge::Health;
use ade_core::ProjectId;
use gpui_kit::{AppContext as _, Context};

use super::Cockpit;

impl Cockpit {
    pub fn projects_with_hooks(&self) -> usize {
        self.health
            .values()
            .filter(|health| matches!(health, Health::Installed | Health::Outdated))
            .count()
    }

    pub fn keeps_its_own_status_line(&self, project: ProjectId) -> bool {
        self.grounds.without_our_line(project)
            && self.hook_health(project) == Some(Health::Installed)
    }

    pub fn leave_the_projects(&mut self, cx: &mut Context<Self>) {
        let Some(installer) = self.hooks.clone() else {
            return;
        };
        let projects: Vec<(ProjectId, PathBuf)> = self
            .state
            .projects()
            .iter()
            .map(|project| (project.id, project.root.clone()))
            .collect();
        let left = cx.background_spawn(async move {
            projects
                .into_iter()
                .map(|(project, root)| {
                    let failed = installer.remove(&root).err();
                    if let Some(error) = &failed {
                        tracing::warn!(%error, root = %root.display(), "Claude Code hooks were not removed");
                    }
                    (project, installer.health(&root), failed.is_some())
                })
                .collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let left = left.await;
            this.update(cx, |this, cx| {
                for (project, health, failed) in left {
                    this.health.insert(project, health);
                    this.grounds.owes_nothing(project);
                    if failed {
                        this.report(super::agent::lines_stay(project), cx);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}
