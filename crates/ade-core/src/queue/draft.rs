use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::{QueuedTask, TaskAfter, TaskCheck, TaskIssue, TaskPlace};
use crate::ids::{ProjectId, QueueTaskId};
use crate::model::{Effort, ModelChoice};
use crate::session::PermissionMode;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueDraft {
    pub project_id: ProjectId,
    pub text: String,
    #[serde(default)]
    pub place: TaskPlace,
    #[serde(default)]
    pub check: TaskCheck,
    #[serde(default)]
    pub after: TaskAfter,
    #[serde(default)]
    pub model: ModelChoice,
    #[serde(default)]
    pub effort: Effort,
    #[serde(default)]
    pub mode: PermissionMode,
    #[serde(default)]
    pub phone: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue: Option<Box<TaskIssue>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
#[serde(rename_all = "snake_case")]
pub enum DraftRefused {
    #[error("a task needs words")]
    Empty,
    #[error("the check needs a command")]
    NoCheck,
    #[error("the task before it is not in the queue")]
    Unknown,
    #[error("the task before it belongs to another project")]
    OtherProject,
    #[error("the same copy needs the task that made it to go before")]
    NotAfterItsCopy,
    #[error("the tasks would wait for each other")]
    Circle,
    #[error("another task waits for this one")]
    Awaited,
    #[error("the task has already begun")]
    Begun,
    #[error("a task is tried in two to four ways")]
    HowManyVariants,
    #[error("what to do differently is too long")]
    LongHint,
    #[error("a plan cannot be compared, variants have to do the work")]
    NoPlansInVariants,
    #[error("variants live in copies, and a copy needs a commit")]
    NothingToCopy,
    #[error("this variant cannot be taken now")]
    NotToBeTaken,
    #[error("a schedule is kept for long and cannot hold a key")]
    HoldsAKey,
    #[error("the last run of this schedule still goes")]
    StillGoes,
    #[error("it was not written down")]
    NotKept,
    #[error("the host is of an earlier version and does not understand it")]
    HostIsEarlier,
}

impl QueueDraft {
    pub fn new(project_id: ProjectId, text: impl Into<String>) -> Self {
        Self {
            project_id,
            text: text.into(),
            place: TaskPlace::default(),
            check: TaskCheck::default(),
            after: TaskAfter::default(),
            model: ModelChoice::default(),
            effort: Effort::default(),
            mode: PermissionMode::default(),
            phone: None,
            issue: None,
        }
    }

    pub fn fits(&self, id: Option<QueueTaskId>, tasks: &[QueuedTask]) -> Result<(), DraftRefused> {
        if self.text.trim().is_empty() {
            return Err(DraftRefused::Empty);
        }
        if matches!(&self.check, TaskCheck::Own(command) if command.trim().is_empty()) {
            return Err(DraftRefused::NoCheck);
        }
        let by_id: HashMap<QueueTaskId, &QueuedTask> =
            tasks.iter().map(|task| (task.id, task)).collect();
        let own = id.and_then(|id| by_id.get(&id));
        if own.is_some_and(|own| !own.step.may_be_changed()) {
            return Err(DraftRefused::Begun);
        }
        let before = match self.after {
            TaskAfter::Task(before, _) => Some(before),
            TaskAfter::Now | TaskAfter::Time(_) => None,
        };
        if let TaskPlace::SameCopy(owner) = self.place {
            if before != Some(owner) {
                return Err(DraftRefused::NotAfterItsCopy);
            }
            let is_other = |owner: &&QueuedTask| owner.project_id != self.project_id;
            if by_id.get(&owner).is_some_and(is_other) {
                return Err(DraftRefused::OtherProject);
            }
        }
        let Some(before) = before else {
            return Ok(());
        };
        if !by_id.contains_key(&before) {
            return Err(DraftRefused::Unknown);
        }
        let mut at = Some(before);
        for _ in 0..=tasks.len() {
            let Some(next) = at else {
                return Ok(());
            };
            if Some(next) == id {
                return Err(DraftRefused::Circle);
            }
            at = by_id.get(&next).and_then(|task| task.waits_for());
        }
        Err(DraftRefused::Circle)
    }
}

pub fn may_be_removed(id: QueueTaskId, tasks: &[QueuedTask]) -> Result<(), DraftRefused> {
    let own = tasks.iter().find(|task| task.id == id);
    if own.is_some_and(|own| !own.step.may_be_changed() && !own.step.is_over()) {
        return Err(DraftRefused::Begun);
    }
    let awaits = |task: &QueuedTask| task.waits_for() == Some(id) && !task.step.is_over();
    match tasks.iter().any(awaits) {
        true => Err(DraftRefused::Awaited),
        false => Ok(()),
    }
}
