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

    pub fn install_where_taken_out(&mut self, cx: &mut Context<Self>) {
        let known = self.state.projects().iter().map(|known| known.id);
        let left: Vec<ProjectId> = known.filter(|id| self.grounds.was_left(*id)).collect();
        for project in left {
            self.install_hooks(project, cx);
        }
    }

    fn has_left(&mut self, project: ProjectId, found: &Found, cx: &mut Context<Self>) {
        self.health.insert(project, found.health);
        self.grounds.note_the_trace(project, found.trace);
        self.notes_the_leave(project, found.stays_out, cx);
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
            let left = installer.remove_but(&root, &others);
            installer.forgets_the_leave(&root);
            left.err().map(|error| {
                tracing::warn!(%error, root = %root.display(), "Claude Code hooks were not removed");
                let name = format!("hooks-{}", root.display());
                match Stays::after(&error) {
                    Stays::TheStates(place) => states_stay(name, &place),
                    Stays::WhatIsNotUstas(place, stranger) => {
                        what_is_not_ustas_stays(name, &place, &stranger)
                    }
                    _ => Trouble::new(
                        name,
                        say::cockpit::ustas_lines_stay_in(),
                        say::cockpit::they_do_nothing_without(),
                    ),
                }
            })
        });
        cx.spawn(async move |this, cx| {
            if let Some(failed) = job.await {
                this.update(cx, |this, cx| this.report(failed, cx)).ok();
            }
        })
        .detach();
    }

    pub(super) fn stays_out_of(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        let known = self.state.project(project).cloned();
        if let (Some(known), Some(hooks)) = (known, self.hooks.clone()) {
            self.leave(&known, hooks, cx);
        }
    }

    fn leave(&mut self, project: &Project, installer: Installer, cx: &mut Context<Self>) {
        let (id, name, root) = (project.id, project.name.clone(), project.root.clone());
        let before = self.health.remove(&id);
        self.notes_the_leave(id, true, cx);
        let left = cx.background_spawn(async move {
            let ground = ade_project::look(&root);
            if ground.is_some_and(|ground| ground.is_out_of_reach()) {
                return Left::NotThere;
            }
            let left = installer.goes_out_of(&root);
            let found = Found {
                health: installer.health(&root),
                trace: installer.would_take_something(&root),
                stays_out: installer.was_taken_out_of(&root),
            };
            match left {
                Ok(()) => Left::Whole(found),
                Err(error) => {
                    tracing::warn!(%error, root = %root.display(), "Claude Code hooks were not removed");
                    Left::Lines(found, Stays::after(&error))
                }
            }
        });
        cx.spawn(async move |this, cx| {
            let left = left.await;
            this.update(cx, |this, cx| {
                this.grounds.owes_nothing(id);
                match left {
                    Left::NotThere => {
                        this.notes_the_leave(id, false, cx);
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
                    Left::Whole(found) => this.has_left(id, &found, cx),
                    Left::Lines(found, stays) => {
                        this.has_left(id, &found, cx);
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

struct Found {
    health: Health,
    trace: bool,
    stays_out: bool,
}

enum Left {
    Whole(Found),
    Lines(Found, Stays),
    NotThere,
}

enum Stays {
    At(PathBuf),
    TheStates(PathBuf),
    WhatIsNotUstas(PathBuf, PathBuf),
    BehindAnotherUsta,
    Somewhere,
}

impl Stays {
    fn after(error: &BridgeError) -> Self {
        match (error, error.place()) {
            (BridgeError::Held { .. }, _) => Self::BehindAnotherUsta,
            (BridgeError::StatesStay { path, .. }, _) => Self::TheStates(path.clone()),
            (BridgeError::HoldsMore { path, stranger }, _) => {
                Self::WhatIsNotUstas(path.clone(), stranger.clone())
            }
            (_, Some(place)) => Self::At(place.to_path_buf()),
            (_, None) => Self::Somewhere,
        }
    }
}

fn states_stay(name: String, place: &Path) -> Trouble {
    Trouble::new(
        name,
        say::cockpit::earlier_states_stay(),
        say::cockpit::could_not_delete(home_path(place)),
    )
}

fn what_is_not_ustas_stays(name: String, place: &Path, stranger: &Path) -> Trouble {
    let inside = stranger.strip_prefix(place).unwrap_or(stranger);
    let inside = inside.display().to_string();
    Trouble::new(
        name,
        say::cockpit::earlier_states_stay(),
        say::cockpit::holds_more(home_path(place), inside),
    )
}

fn lines_stay(project: ProjectId, stays: Stays) -> Trouble {
    let why = match stays {
        Stays::At(place) => say::cockpit::could_not_change(home_path(&place)),
        Stays::TheStates(place) => return states_stay(format!("hooks-{project}"), &place),
        Stays::WhatIsNotUstas(place, stranger) => {
            return what_is_not_ustas_stays(format!("hooks-{project}"), &place, &stranger);
        }
        Stays::BehindAnotherUsta => say::cockpit::changes_it_elsewhere().to_owned(),
        Stays::Somewhere => return super::agent::lines_stay(project),
    };
    Trouble::new(
        format!("hooks-{project}"),
        say::cockpit::ustas_lines_stay_in(),
        why,
    )
}
