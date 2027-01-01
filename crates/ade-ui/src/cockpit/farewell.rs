mod told;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_bridge::{BridgeError, Health, Installer};
use ade_core::{AgentKind, Project, ProjectId, TaskSession};
use ade_words as say;
use gpui_kit::{App, AppContext as _, Context, Task};

pub use self::told::Farewell;
use super::{Cockpit, Trouble};
use crate::format::home_path;

impl Cockpit {
    pub fn projects_with_hooks(&self) -> usize {
        self.health
            .values()
            .filter(|health| matches!(health, Health::Installed | Health::Outdated))
            .count()
    }

    pub fn projects_to_leave(&self) -> usize {
        let has_lines = |health| matches!(health, Health::Installed | Health::Outdated);
        let all = self.state.projects().iter().map(|project| project.id);
        all.filter(|id| {
            self.hook_health(*id).is_some_and(has_lines) || self.grounds.has_a_trace(*id)
        })
        .count()
    }

    pub fn keeps_its_own_status_line(&self, project: ProjectId) -> bool {
        self.grounds.has_its_own_line(project)
            && self.hook_health(project) == Some(Health::Installed)
    }

    pub fn what_leaving_does(&self, cx: &App) -> Task<Farewell> {
        let Some(installer) = self.hooks.clone() else {
            return Task::ready(Farewell::default());
        };
        let roots = self.roots_but(None);
        let sessions = self.claudes_at_work();
        cx.background_spawn(async move {
            let plans = installer.would_remove_all(&roots);
            let told = plans.into_iter().map(|plan| Farewell::of(plan, &roots));
            Farewell {
                sessions,
                ..told.sum()
            }
        })
    }

    pub fn what_removing_does(&self, project: ProjectId, cx: &App) -> Task<Farewell> {
        let root = self.state.project(project).map(|known| known.root.clone());
        let (Some(installer), Some(root)) = (self.hooks.clone(), root) else {
            return Task::ready(Farewell::default());
        };
        let others = self.roots_but(Some(&root));
        cx.background_spawn(
            async move { Farewell::of(installer.would_remove_but(&root, &others), &[]) },
        )
    }

    fn claudes_at_work(&self) -> usize {
        let sessions = self.state.sessions().iter();
        let is_one = |session: &&Arc<TaskSession>| {
            let is_known = session
                .project_id
                .is_some_and(|id| self.state.project(id).is_some());
            is_known && session.agent == AgentKind::Claude && session.is_active()
        };
        sessions.filter(is_one).count()
    }

    fn roots_but(&self, left: Option<&Path>) -> Vec<PathBuf> {
        let roots = self.state.projects().iter().map(|known| &known.root);
        let others = roots.filter(|root| left != Some(root.as_path()));
        others.cloned().collect()
    }

    pub fn look_at_the_traces(&mut self, cx: &mut Context<Self>) {
        self.looks_at_the_traces(true, cx);
    }

    pub(super) fn sees_what_is_left_of_usta(&mut self, cx: &mut Context<Self>) {
        self.looks_at_the_traces(false, cx);
    }

    fn looks_at_the_traces(&mut self, and_the_health: bool, cx: &mut Context<Self>) {
        let Some(installer) = self.hooks.clone() else {
            return;
        };
        let projects = self.state.projects().iter();
        let in_reach = projects.filter(|project| !self.is_out_of_reach(project.id));
        let asked: Vec<(ProjectId, PathBuf)> = in_reach
            .map(|project| (project.id, project.root.clone()))
            .collect();
        let looked = cx.background_spawn(async move {
            let seen = |(id, root): (ProjectId, PathBuf)| {
                (
                    id,
                    installer.health(&root),
                    installer.would_take_something(&root),
                )
            };
            asked.into_iter().map(seen).collect::<Vec<_>>()
        });
        cx.spawn(async move |this, cx| {
            let seen = looked.await;
            this.update(cx, |this, cx| {
                for (id, health, trace) in seen {
                    if and_the_health {
                        this.health.insert(id, health);
                    }
                    this.grounds.note_the_trace(id, trace);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub fn leave_the_projects(&mut self, cx: &mut Context<Self>) {
        self.leaves_with(self.hooks.clone(), cx);
    }

    pub fn leave_the_projects_and_unmarked_lines(&mut self, cx: &mut Context<Self>) {
        let hooks = self.hooks.clone();
        self.leaves_with(hooks.map(Installer::also_takes_unmarked_lines), cx);
    }

    fn leaves_with(&mut self, hooks: Option<Installer>, cx: &mut Context<Self>) {
        let projects: Vec<Arc<Project>> = self.state.projects().to_vec();
        for (project, hooks) in projects.into_iter().zip(std::iter::repeat(hooks)) {
            if let Some(hooks) = hooks {
                self.leave(&project, hooks, cx);
            }
        }
    }

    pub(super) fn drop_hooks(
        &mut self,
        root: PathBuf,
        hooks: Option<Installer>,
        cx: &mut Context<Self>,
    ) {
        let Some(installer) = hooks else {
            return;
        };
        let others = self.roots_but(Some(&root));
        let job = cx.background_spawn(async move {
            installer.remove_but(&root, &others).err().map(|error| {
                tracing::warn!(%error, root = %root.display(), "Claude Code hooks were not removed");
                Trouble::new(format!("hooks-{}", root.display()), say::cockpit::ustas_lines_stay_in(), say::cockpit::they_do_nothing_without())
            })
        });
        cx.spawn(async move |this, cx| {
            if let Some(failed) = job.await {
                this.update(cx, |this, cx| this.report(failed, cx)).ok();
            }
        })
        .detach();
    }

    fn leave(&mut self, project: &Project, installer: Installer, cx: &mut Context<Self>) {
        let (id, name, root) = (project.id, project.name.clone(), project.root.clone());
        let before = self.health.remove(&id);
        self.grounds.leaves(id);
        let left = cx.background_spawn(async move {
            let ground = ade_project::look(&root);
            if ground.is_some_and(|ground| ground.is_out_of_reach()) {
                return Left::NotThere;
            }
            let left = installer.remove(&root);
            let (health, trace) = (installer.health(&root), installer.would_take_something(&root));
            match left {
                Ok(()) => Left::Whole(health, trace),
                Err(error) => {
                    tracing::warn!(%error, root = %root.display(), "Claude Code hooks were not removed");
                    Left::Lines(health, trace, Stays::after(&error))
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
                    Left::Whole(health, trace) => {
                        this.health.insert(id, health);
                        this.grounds.note_the_trace(id, trace);
                    }
                    Left::Lines(health, trace, stays) => {
                        this.health.insert(id, health);
                        this.grounds.note_the_trace(id, trace);
                        this.report(lines_stay(id, stays), cx);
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
    Whole(Health, bool),
    Lines(Health, bool, Stays),
    NotThere,
}

enum Stays {
    At(PathBuf),
    BehindAnotherUsta,
    Somewhere,
}

impl Stays {
    fn after(error: &BridgeError) -> Self {
        match (error, error.place()) {
            (BridgeError::Held { .. }, _) => Self::BehindAnotherUsta,
            (_, Some(place)) => Self::At(place.to_path_buf()),
            (_, None) => Self::Somewhere,
        }
    }
}

fn lines_stay(project: ProjectId, stays: Stays) -> Trouble {
    let why = match stays {
        Stays::At(place) => say::cockpit::could_not_change(home_path(&place)),
        Stays::BehindAnotherUsta => say::cockpit::changes_it_elsewhere().to_owned(),
        Stays::Somewhere => return super::agent::lines_stay(project),
    };
    Trouble::new(
        format!("hooks-{project}"),
        say::cockpit::ustas_lines_stay_in(),
        why,
    )
}
