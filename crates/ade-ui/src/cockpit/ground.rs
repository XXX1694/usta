use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use ade_bridge::Health;
use ade_core::{BusEvent, Project, ProjectId, TaskSession};
use ade_project::Ground;
use gpui_kit::{AppContext as _, Context, Task};

use super::Cockpit;
use crate::fault::{Fault, about_ground};
use crate::sight;

const LOOKS_EVERY: Duration = Duration::from_secs(3);
const LATER_EVERY: Duration = Duration::from_secs(15);
const OFTEN: usize = 100;
const PATIENCE: Duration = Duration::from_secs(4);
const NO_ANSWER: &str = "It did not answer in four seconds.";

pub type Looked = Pin<Box<dyn Future<Output = Option<Ground>> + Send>>;
pub type Look = Rc<dyn Fn(PathBuf) -> Looked>;

pub(super) struct Grounds {
    known: HashMap<ProjectId, Ground>,
    owed: HashSet<ProjectId>,
    without_our_line: HashSet<ProjectId>,
    look: Look,
    looking: HashSet<ProjectId>,
    stuck: HashSet<ProjectId>,
    again: bool,
    looks: usize,
    _next: Task<()>,
}

impl Default for Grounds {
    fn default() -> Self {
        Self {
            known: HashMap::new(),
            owed: HashSet::new(),
            without_our_line: HashSet::new(),
            look: Rc::new(|root| Box::pin(async move { ade_project::look(&root) })),
            looking: HashSet::new(),
            stuck: HashSet::new(),
            again: false,
            looks: 0,
            _next: Task::ready(()),
        }
    }
}

impl Grounds {
    pub(super) fn without_our_line(&self, project: ProjectId) -> bool {
        self.without_our_line.contains(&project)
    }

    pub(super) fn owes_nothing(&mut self, project: ProjectId) {
        self.owed.remove(&project);
    }

    pub(super) fn note_our_line(&mut self, project: ProjectId, is_ours: bool) {
        match is_ours {
            true => self.without_our_line.remove(&project),
            false => self.without_our_line.insert(project),
        };
    }
}

impl Cockpit {
    pub fn ground_of(&self, project: ProjectId) -> Option<&Ground> {
        self.grounds.known.get(&project)
    }

    pub fn is_out_of_reach(&self, project: ProjectId) -> bool {
        self.ground_of(project).is_some_and(Ground::is_out_of_reach)
    }

    pub fn fault_of_project(&self, project: ProjectId) -> Option<Fault> {
        let root = &self.state.project(project)?.root;
        Some(about_ground(self.ground_of(project)?, project, root))
    }

    pub(super) fn owe_hooks(&mut self, project: ProjectId, health: Health) {
        match health {
            Health::Installed => self.grounds.owed.remove(&project),
            Health::Unreadable => self.grounds.owed.insert(project),
            Health::Missing | Health::Outdated => false,
        };
    }

    pub(super) fn hooks_failed(&mut self, project: ProjectId) {
        self.grounds.owed.insert(project);
    }

    pub fn learn_ground(
        &mut self,
        project: ProjectId,
        found: Option<Ground>,
        cx: &mut Context<Self>,
    ) {
        self.learn_grounds(vec![(project, found)], cx);
    }

    pub fn look_with(&mut self, look: Look) {
        self.grounds.look = look;
    }

    pub fn look_at_the_ground(&mut self, cx: &mut Context<Self>) {
        if self.hooks.is_none() {
            return;
        }
        if !self.grounds.looking.is_empty() {
            self.grounds.again = true;
            return;
        }
        let projects: Vec<(ProjectId, PathBuf)> = self
            .state
            .projects()
            .iter()
            .map(|project| (project.id, project.root.clone()))
            .collect();
        let is_known = |known: &ProjectId| projects.iter().any(|(project, _)| project == known);
        self.grounds.known.retain(|known, _| is_known(known));
        self.grounds.stuck.retain(is_known);
        self.grounds._next = Task::ready(());
        let stuck = self.grounds.stuck.clone();
        let asked: Vec<(ProjectId, PathBuf)> = projects
            .into_iter()
            .filter(|(project, _)| !stuck.contains(project))
            .collect();
        self.grounds.looking = asked.iter().map(|(project, _)| *project).collect();
        if asked.is_empty() {
            return self.look_again_later(cx);
        }
        for (project, root) in asked {
            self.look_at_one(project, root, cx);
        }
    }

    fn look_at_one(&mut self, project: ProjectId, root: PathBuf, cx: &mut Context<Self>) {
        let mut looked = cx.background_spawn((self.grounds.look)(root.clone()));
        cx.spawn(async move |this, cx| {
            let limit = cx.background_executor().timer(PATIENCE);
            let in_time = tokio::select! {
                ground = &mut looked => Some(ground),
                () = limit => None,
            };
            if let Some(ground) = in_time {
                this.update(cx, |this, cx| this.has_looked(project, &root, ground, cx))
                    .ok();
                return;
            }
            let went_on = this.update(cx, |this, cx| {
                this.grounds.stuck.insert(project);
                let silent = Ground::Silent(NO_ANSWER.to_owned());
                this.has_looked(project, &root, Some(silent), cx);
            });
            if went_on.is_err() {
                return;
            }
            let ground = looked.await;
            this.update(cx, |this, cx| {
                this.grounds.stuck.remove(&project);
                this.has_looked(project, &root, ground, cx);
            })
            .ok();
        })
        .detach();
    }

    fn has_looked(
        &mut self,
        project: ProjectId,
        root: &Path,
        ground: Option<Ground>,
        cx: &mut Context<Self>,
    ) {
        self.grounds.looking.remove(&project);
        let stands_there = |known: &Arc<Project>| known.root == root;
        if self.state.project(project).is_some_and(stands_there) {
            self.learn_grounds(vec![(project, ground)], cx);
        }
        if !self.grounds.looking.is_empty() {
            return;
        }
        if std::mem::take(&mut self.grounds.again) {
            self.look_at_the_ground(cx);
        } else {
            self.look_again_later(cx);
        }
    }

    fn look_again_later(&mut self, cx: &mut Context<Self>) {
        let waits = self.grounds.known.values().any(Ground::keeps_usta_deaf);
        if !waits {
            self.grounds.looks = 0;
            return;
        }
        self.grounds.looks += 1;
        let pause = match self.grounds.looks {
            looks if looks <= OFTEN => LOOKS_EVERY,
            _ => LATER_EVERY,
        };
        self.grounds._next = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(pause).await;
            cx.update(sight::returns).await;
            this.update(cx, |this, cx| this.look_at_the_ground(cx)).ok();
        });
    }

    fn learn_grounds(&mut self, found: Vec<(ProjectId, Option<Ground>)>, cx: &mut Context<Self>) {
        for (project, ground) in found {
            if self.state.project(project).is_none() || self.ground_of(project) == ground.as_ref() {
                continue;
            }
            let was_away = self.is_out_of_reach(project);
            let was_deaf = self.ground_of(project).is_some_and(Ground::keeps_usta_deaf);
            let is_deaf = ground.as_ref().is_some_and(Ground::keeps_usta_deaf);
            match ground {
                Some(ground) => self.grounds.known.insert(project, ground),
                None => self.grounds.known.remove(&project),
            };
            if was_away && !self.is_out_of_reach(project) {
                self.track_anew(project, cx);
            }
            if was_deaf && !is_deaf {
                self.ground_is_firm(project, cx);
            }
            cx.notify();
        }
    }

    fn ground_is_firm(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        self.reviewed.insert(project);
        let owes = self.grounds.owed.remove(&project);
        self.look_at_hooks(project, owes, cx);
        self.refresh_setup(project, cx);
        self.follow_git(&[], cx);
    }

    pub fn rehouse(&mut self, moved: ProjectId, found: Project, cx: &mut Context<Self>) -> bool {
        let Some(known) = self.state.project(moved).cloned() else {
            return false;
        };
        let taken = self.state.project_at(&found.root);
        if taken.is_some_and(|other| other.id != moved) {
            return false;
        }
        let (old, new) = (known.root.clone(), found.root.clone());
        let mut project = Project::clone(&known);
        if named_after(&project, &old) {
            project.name = found.name;
        }
        project.root = found.root;
        project.stack = found.stack;
        project.surfaces = found.surfaces;
        project.touch();
        self.dispatch(BusEvent::Project(Arc::new(project)), cx);
        self.take_sessions_along(moved, &old, &new, cx);
        self.grounds.known.remove(&moved);
        self.reviewed.insert(moved);
        self.install_hooks(moved, cx);
        self.refresh_setup(moved, cx);
        self.follow_git(&[], cx);
        cx.notify();
        true
    }

    fn take_sessions_along(
        &mut self,
        project: ProjectId,
        old: &Path,
        new: &Path,
        cx: &mut Context<Self>,
    ) {
        let along: Vec<TaskSession> = self
            .state
            .sessions()
            .iter()
            .filter(|session| session.project_id == Some(project) && session.project_root == old)
            .map(|session| TaskSession::clone(session))
            .collect();
        for mut session in along {
            session.project_root = new.to_owned();
            self.dispatch(BusEvent::Session(Arc::new(session)), cx);
        }
        let store = self.store.clone();
        let pool = self.worktrees_home();
        let (old, new) = (old.to_owned(), new.to_owned());
        cx.background_spawn(async move {
            if let Some(store) = store
                && let Err(error) = store.rehouse_sessions(project, &old, &new)
            {
                tracing::warn!(%error, "older sessions still name the old folder");
            }
            if let Some(pool) = pool
                && let Err(error) = ade_git::rehouse(&new, &pool)
            {
                tracing::warn!(%error, "the worktrees did not find the moved project");
            }
        })
        .detach();
    }
}

fn named_after(project: &Project, root: &Path) -> bool {
    root.file_name()
        .is_some_and(|name| name.to_string_lossy() == project.name)
}
