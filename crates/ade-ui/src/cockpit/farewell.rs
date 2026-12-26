use std::sync::Arc;

use ade_bridge::Health;
use ade_core::{Project, ProjectId};
use ade_words as say;
use gpui_kit::{AppContext as _, Context};

use super::{Cockpit, Trouble};

impl Cockpit {
    pub fn projects_with_hooks(&self) -> usize {
        self.health
            .values()
            .filter(|health| matches!(health, Health::Installed | Health::Outdated))
            .count()
    }

    pub fn keeps_its_own_status_line(&self, project: ProjectId) -> bool {
        self.grounds.has_its_own_line(project)
            && self.hook_health(project) == Some(Health::Installed)
    }

    pub fn leave_the_projects(&mut self, cx: &mut Context<Self>) {
        let projects: Vec<Arc<Project>> = self.state.projects().to_vec();
        for project in projects {
            self.leave(&project, cx);
        }
    }

    fn leave(&mut self, project: &Project, cx: &mut Context<Self>) {
        let Some(installer) = self.hooks.clone() else {
            return;
        };
        let (id, name, root) = (project.id, project.name.clone(), project.root.clone());
        let before = self.health.remove(&id);
        self.grounds.leaves(id);
        let left = cx.background_spawn(async move {
            let ground = ade_project::look(&root);
            if ground.is_some_and(|ground| ground.is_out_of_reach()) {
                return Left::NotThere;
            }
            match installer.remove(&root) {
                Ok(()) => Left::Whole(installer.health(&root)),
                Err(error) => {
                    tracing::warn!(%error, root = %root.display(), "Claude Code hooks were not removed");
                    Left::Lines(installer.health(&root))
                }
            }
        });
        cx.spawn(async move |this, cx| {
            let left = left.await;
            this.update(cx, |this, cx| {
                this.grounds.owes_nothing(id);
                match left {
                    Left::NotThere => {
                        if let Some(before) = before {
                            this.health.insert(id, before);
                        }
                        let title = say::cockpit::lines_stay_in(&name);
                        this.report(
                            Trouble::new(
                                format!("hooks-{id}"),
                                title,
                                say::cockpit::its_folder_was_not(),
                            ),
                            cx,
                        );
                    }
                    Left::Whole(health) => {
                        this.health.insert(id, health);
                    }
                    Left::Lines(health) => {
                        this.health.insert(id, health);
                        this.report(super::agent::lines_stay(id), cx);
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }
}

enum Left {
    Whole(Health),
    Lines(Health),
    NotThere,
}
