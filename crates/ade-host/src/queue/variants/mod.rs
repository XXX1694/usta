mod copies;
mod judge;
mod keep;
mod meter;
mod orders;
mod pictures;
mod rounds;
mod server;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use ade_core::{
    Course, Folder, GroupHeld, GroupState, Judging, PlanSeen, ProjectId, QueueTaskId, QueuedTask,
    SessionId, Size, TaskSession, Touched, VariantChecks, VariantGroup, VariantGroupId,
    VariantPicture,
};
use ade_git::{CommitId, Keepsake, Retired};
use chrono::{DateTime, Utc};
use tokio::task::JoinHandle;

use crate::awake::Need;
use meter::Meter;

pub(crate) struct Weight {
    size: Option<Size>,
    touched: Touched,
    dollars: Option<f64>,
}

pub(crate) struct Back {
    slot: u8,
    root: PathBuf,
}

pub(crate) enum News {
    Copies(VariantGroupId, Result<(), GroupHeld>),
    Weighed(VariantGroupId, u8, Weight),
    Judging(VariantGroupId, Option<Judging>),
    Checked(VariantGroupId, u8, VariantChecks),
    Pictured(VariantGroupId, u8, VariantPicture),
    IsJudged(VariantGroupId),
    Kept(VariantGroupId, u8, Result<Option<Keepsake>, String>),
    Retired(VariantGroupId, u8, Result<Retired, String>),
    TakenAway(VariantGroupId, u8, Result<Keepsake, String>),
    CameBack(VariantGroupId, u8, Result<Back, String>),
    Forgotten(VariantGroupId, u8),
    IsFree(VariantGroupId, u8),
}

type Place = (VariantGroupId, u8);

struct Judge {
    group: VariantGroupId,
    works: JoinHandle<()>,
}

impl Drop for Judge {
    fn drop(&mut self) {
        self.works.abort();
    }
}

#[derive(Default)]
pub(crate) struct Variants {
    groups: Vec<VariantGroup>,
    was_here: HashSet<VariantGroupId>,
    changed: HashSet<VariantGroupId>,
    taking: HashSet<VariantGroupId>,
    again_at: HashMap<VariantGroupId, DateTime<Utc>>,
    weighing: HashSet<Place>,
    busy: HashSet<Place>,
    judge: Option<Judge>,
    meter: Meter,
}

impl Variants {
    pub(super) fn that_were_here(groups: Vec<VariantGroup>) -> Self {
        Self {
            was_here: groups.iter().map(|group| group.id).collect(),
            groups,
            ..Self::default()
        }
    }

    fn group(&self, id: VariantGroupId) -> Option<&VariantGroup> {
        self.groups.iter().find(|group| group.id == id)
    }

    fn of_task(&self, task: QueueTaskId) -> Option<&VariantGroup> {
        let mut groups = self.groups.iter();
        groups.find(|group| group.of_task(task).is_some())
    }

    fn changes(&mut self, id: VariantGroupId, change: impl FnOnce(&mut VariantGroup)) {
        if let Some(group) = self.groups.iter_mut().find(|group| group.id == id) {
            change(group);
            self.changed.insert(id);
        }
    }

    pub(super) fn session_of(&self, task: QueueTaskId) -> Option<SessionId> {
        let variant = self.of_task(task)?.of_task(task)?;
        Some(variant.session)
    }

    pub(super) fn holds(&self) -> impl Iterator<Item = SessionId> {
        self.groups.iter().flat_map(VariantGroup::holds)
    }

    pub(super) fn sees(&mut self, task: &QueuedTask) {
        let Some(id) = self.of_task(task.id).map(|group| group.id) else {
            return;
        };
        self.changes(id, |group| {
            let own = group.variants.iter_mut().find(|own| own.task == task.id);
            if let Some(own) = own {
                let course: Course = own.course.clone();
                own.course = course.goes(task.step, task.changed_at);
                own.proof.reason.clone_from(&task.reason);
            }
        });
    }

    pub(super) fn hears_a_proof_of(&mut self, session: SessionId) {
        let mut groups = self.groups.iter();
        let group = groups.find(|group| group.of_session(session).is_some());
        if let Some(id) = group.map(|group| group.id) {
            self.changed.insert(id);
        }
    }

    pub(super) fn base_of(&self, task: QueueTaskId) -> Option<CommitId> {
        CommitId::parse(&self.of_task(task)?.base)
    }

    pub(super) fn project_is_gone(&mut self, project: ProjectId) {
        self.groups.retain(|group| group.project_id != project);
    }

    pub(super) fn session_is_gone(&mut self, session: SessionId) {
        let is_the_chosen = |group: &&VariantGroup| {
            let own = group.of_session(session);
            own.is_some_and(|own| Some(own.no) == group.chosen)
        };
        let id = self.groups.iter().find(is_the_chosen).map(|group| group.id);
        if let Some(id) = id {
            self.changes(id, |group| group.state = GroupState::Gone);
        }
    }

    fn measures(&mut self, session: &TaskSession, plan: &[PlanSeen]) -> Vec<ade_core::PlanStep> {
        self.meter.hears(session, plan, ade_core::time::now())
    }

    pub(super) fn need(&self) -> Need {
        match self.is_at_work() {
            true => Need::Works,
            false => Need::Nothing,
        }
    }

    pub(super) fn is_at_work(&self) -> bool {
        self.judge.is_some() || !self.taking.is_empty() || !self.busy.is_empty()
    }
}

fn is_here(folder: &Folder) -> bool {
    *folder == Folder::Here
}

#[cfg(test)]
mod tests;
