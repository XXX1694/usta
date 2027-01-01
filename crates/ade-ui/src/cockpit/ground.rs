use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use ade_bridge::{Health, Step};
use ade_core::{Project, ProjectId};
use ade_project::Ground;
use ade_words as say;
use gpui_kit::{AppContext as _, Context, Task};

use super::Cockpit;
use super::agent::Wanted;
use crate::fault::{Fault, about_ground};
use crate::sight;

const LOOKS_EVERY: Duration = Duration::from_secs(3);
const LATER_EVERY: Duration = Duration::from_secs(15);
const OFTEN: usize = 100;
const PATIENCE: Duration = Duration::from_secs(4);

pub type Looked = Pin<Box<dyn Future<Output = Option<Ground>> + Send>>;
pub type Look = Rc<dyn Fn(PathBuf) -> Looked>;

pub(super) struct Grounds {
    known: HashMap<ProjectId, Ground>,
    owed: HashSet<ProjectId>,
    left: HashSet<ProjectId>,
    with_its_own_line: HashSet<ProjectId>,
    with_a_trace: HashSet<ProjectId>,
    wrote: HashMap<ProjectId, Vec<Step>>,
    told: HashSet<ProjectId>,
    look: Look,
    looking: HashSet<ProjectId>,
    stuck: HashSet<(ProjectId, PathBuf)>,
    seen_as: HashMap<ProjectId, HashSet<(u64, u64)>>,
    again: bool,
    looks: usize,
    _next: Task<()>,
}

impl Default for Grounds {
    fn default() -> Self {
        Self {
            known: HashMap::new(),
            owed: HashSet::new(),
            left: HashSet::new(),
            with_its_own_line: HashSet::new(),
            with_a_trace: HashSet::new(),
            wrote: HashMap::new(),
            told: HashSet::new(),
            look: Rc::new(|root| Box::pin(async move { ade_project::look(&root) })),
            looking: HashSet::new(),
            stuck: HashSet::new(),
            seen_as: HashMap::new(),
            again: false,
            looks: 0,
            _next: Task::ready(()),
        }
    }
}

impl Grounds {
    pub(super) fn has_its_own_line(&self, project: ProjectId) -> bool {
        self.with_its_own_line.contains(&project)
    }

    pub(super) fn owes_nothing(&mut self, project: ProjectId) {
        self.owed.remove(&project);
    }

    pub(super) fn was_left(&self, project: ProjectId) -> bool {
        self.left.contains(&project)
    }

    pub(super) fn note_the_leave(&mut self, project: ProjectId, stays_out: bool) {
        match stays_out {
            true => self.left.insert(project),
            false => self.left.remove(&project),
        };
    }

    pub(super) fn note_what_was_written(&mut self, project: ProjectId, wrote: Vec<Step>) {
        if !wrote.is_empty() && !self.told.contains(&project) {
            self.wrote.insert(project, wrote);
        }
    }

    pub(super) fn has_more_to_tell(&mut self, project: ProjectId) {
        self.told.remove(&project);
    }

    pub(super) fn begins_anew(&mut self, project: ProjectId) {
        self.known.remove(&project);
    }

    pub(super) fn has_a_trace(&self, project: ProjectId) -> bool {
        self.with_a_trace.contains(&project)
    }

    pub(super) fn note_the_trace(&mut self, project: ProjectId, is_there: bool) {
        match is_there {
            true => self.with_a_trace.insert(project),
            false => self.with_a_trace.remove(&project),
        };
    }

    pub(super) fn note_the_line(&mut self, project: ProjectId, is_its_own: bool) {
        match is_its_own {
            true => self.with_its_own_line.insert(project),
            false => self.with_its_own_line.remove(&project),
        };
    }
}

impl Cockpit {
    pub fn ground_of(&self, project: ProjectId) -> Option<&Ground> {
        self.grounds.known.get(&project)
    }

    pub fn was_taken_out_of(&self, project: ProjectId) -> bool {
        self.grounds.was_left(project)
    }

    pub fn projects_taken_out(&self) -> usize {
        let known = self.state.projects().iter();
        known
            .filter(|known| self.grounds.was_left(known.id))
            .count()
    }

    pub fn what_usta_wrote_into(&self, project: ProjectId) -> Option<&[Step]> {
        self.grounds.wrote.get(&project).map(Vec::as_slice)
    }

    pub fn has_seen_what_usta_wrote_into(&mut self, project: ProjectId, cx: &mut Context<Self>) {
        if self.grounds.wrote.remove(&project).is_none() {
            return;
        }
        self.grounds.told.insert(project);
        let root = self.state.project(project).map(|known| known.root.clone());
        if let (Some(installer), Some(root)) = (self.hooks.clone(), root) {
            let told = cx.background_spawn(async move {
                if let Err(error) = installer.has_told(&root) {
                    tracing::warn!(%error, root = %root.display(), "what Usta wrote into a project will be told once more");
                }
            });
            told.detach();
        }
        cx.notify();
    }

    pub fn is_out_of_reach(&self, project: ProjectId) -> bool {
        self.ground_of(project).is_some_and(Ground::is_out_of_reach)
    }

    pub(crate) fn root_in_reach(&self, project: ProjectId) -> Option<PathBuf> {
        let known = self.state.project(project)?;
        (!self.is_out_of_reach(project)).then(|| known.root.clone())
    }

    pub fn fault_of_project(&self, project: ProjectId) -> Option<Fault> {
        let root = &self.state.project(project)?.root;
        let ground = self.ground_of(project)?;
        let is_heard = self.hook_health(project) == Some(Health::Installed);
        if is_heard && ground.leaves_the_settings_alone() {
            return None;
        }
        Some(about_ground(ground, project, root))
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
        self.grounds.stuck.retain(|(known, _)| is_known(known));
        self.grounds.seen_as.retain(|known, _| is_known(known));
        self.grounds.left.retain(is_known);
        self.grounds.wrote.retain(|known, _| is_known(known));
        self.grounds.told.retain(is_known);
        self.grounds._next = Task::ready(());
        let stuck = self.grounds.stuck.clone();
        let asked: Vec<(ProjectId, PathBuf)> = projects
            .into_iter()
            .filter(|asked| !stuck.contains(asked))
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
        let (look, place) = ((self.grounds.look)(root.clone()), root.clone());
        let mut looked = cx.background_spawn(async move {
            let ground = look.await;
            let is_there = !ground.as_ref().is_some_and(Ground::is_out_of_reach);
            let identity = is_there.then(|| ade_project::identity(&place)).flatten();
            (ground, identity)
        });
        cx.spawn(async move |this, cx| {
            let limit = cx.background_executor().timer(PATIENCE);
            let in_time = tokio::select! {
                seen = &mut looked => Some(seen),
                () = limit => None,
            };
            if let Some((ground, identity)) = in_time {
                this.update(cx, |this, cx| {
                    this.remember(project, identity);
                    this.has_looked(project, &root, ground, cx);
                })
                .ok();
                return;
            }
            let went_on = this.update(cx, |this, cx| {
                this.grounds.stuck.insert((project, root.clone()));
                let silent = Ground::Silent(say::cockpit::it_did_not_answer().to_owned());
                this.has_looked(project, &root, Some(silent), cx);
            });
            if went_on.is_err() {
                return;
            }
            let (ground, identity) = looked.await;
            this.update(cx, |this, cx| {
                this.grounds.stuck.remove(&(project, root.clone()));
                this.remember(project, identity);
                this.has_looked(project, &root, ground, cx);
            })
            .ok();
        })
        .detach();
    }

    fn remember(&mut self, project: ProjectId, identity: Option<(u64, u64)>) {
        if let Some(identity) = identity {
            let seen_as = self.grounds.seen_as.entry(project).or_default();
            seen_as.insert(identity);
        }
    }

    pub(crate) fn was_seen_as(&self, project: ProjectId, identity: Option<(u64, u64)>) -> bool {
        let seen_as = self.grounds.seen_as.get(&project);
        identity.is_some_and(|found| seen_as.is_some_and(|known| known.contains(&found)))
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
            let is_firm = !ground.as_ref().is_some_and(Ground::keeps_usta_deaf);
            self.learn_grounds(vec![(project, ground)], cx);
            if is_firm {
                self.brings_wiped_hooks_back(project, root.to_owned(), cx);
            }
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
        let mut known = self.grounds.known.values();
        if !waits && !known.any(Ground::leaves_the_settings_alone) {
            self.grounds.looks = 0;
            return;
        }
        self.grounds.looks += 1;
        let pause = match self.grounds.looks {
            looks if waits && looks <= OFTEN => LOOKS_EVERY,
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
        let wanted = match self.grounds.owed.remove(&project) {
            true => Wanted::Unasked,
            false => Wanted::Look,
        };
        self.look_at_hooks(project, wanted, cx);
        self.refresh_setup(project, cx);
        self.follow_git(&[], cx);
    }
}
