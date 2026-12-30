use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{OnSchedule, QueueDraft, QueueReason, QueueStep, TaskIssue};
use crate::ids::{ProjectId, QueueTaskId, SessionId};
use crate::model::{Effort, ModelChoice};
use crate::session::PermissionMode;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "of", rename_all = "snake_case")]
pub enum TaskPlace {
    #[default]
    NewCopy,
    SameCopy(QueueTaskId),
    Main,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "of", rename_all = "snake_case")]
pub enum TaskCheck {
    Project,
    Own(String),
    #[default]
    None,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AfterRule {
    #[default]
    Good,
    Any,
}

impl AfterRule {
    pub fn is_met_by(self, ended: QueueStep) -> bool {
        ended.is_over() && (self == AfterRule::Any || ended == QueueStep::Done)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "of", rename_all = "snake_case")]
pub enum TaskAfter {
    #[default]
    Now,
    Task(QueueTaskId, AfterRule),
    Time(DateTime<Utc>),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueuedTask {
    pub id: QueueTaskId,
    pub position: u32,
    pub project_id: ProjectId,
    pub text: String,
    #[serde(default)]
    pub place: TaskPlace,
    #[serde(default)]
    pub check: TaskCheck,
    #[serde(default)]
    pub after: TaskAfter,
    pub model: ModelChoice,
    pub effort: Effort,
    pub mode: PermissionMode,
    #[serde(default)]
    pub phone: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue: Option<Box<TaskIssue>>,
    pub step: QueueStep,
    #[serde(default)]
    pub reason: Option<QueueReason>,
    #[serde(default)]
    pub session_id: Option<SessionId>,
    #[serde(default)]
    pub again_of: Option<QueueTaskId>,
    #[serde(default)]
    pub call: Option<OnSchedule>,
    #[serde(default)]
    pub continue_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub stops: u32,
    #[serde(default)]
    pub mended: bool,
    #[serde(default)]
    pub resets: u32,
    pub created_at: DateTime<Utc>,
    pub changed_at: DateTime<Utc>,
    #[serde(default)]
    pub started_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub ended_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub seen_at: Option<DateTime<Utc>>,
}

impl QueuedTask {
    pub fn new(draft: QueueDraft, position: u32, at: DateTime<Utc>) -> Self {
        Self {
            id: QueueTaskId::new(),
            position,
            project_id: draft.project_id,
            text: draft.text,
            place: draft.place,
            check: draft.check,
            after: draft.after,
            model: draft.model,
            effort: draft.effort,
            mode: draft.mode,
            phone: draft.phone,
            issue: draft.issue,
            step: QueueStep::Waiting,
            reason: None,
            session_id: None,
            again_of: None,
            call: None,
            continue_at: None,
            stops: 0,
            mended: false,
            resets: 0,
            created_at: at,
            changed_at: at,
            started_at: None,
            ended_at: None,
            seen_at: None,
        }
    }

    pub fn draft(&self) -> QueueDraft {
        QueueDraft {
            project_id: self.project_id,
            text: self.text.clone(),
            place: self.place,
            check: self.check.clone(),
            after: self.after,
            model: self.model,
            effort: self.effort,
            mode: self.mode,
            phone: self.phone,
            issue: self.issue.clone(),
        }
    }

    pub fn changed(mut self, draft: QueueDraft, at: DateTime<Utc>) -> Self {
        let fresh = Self::new(draft, self.position, at);
        self.changed_at = at;
        Self {
            id: self.id,
            again_of: self.again_of,
            call: self.call,
            created_at: self.created_at,
            ..fresh
        }
    }

    pub fn once_more(&self, position: u32, at: DateTime<Utc>) -> Option<Self> {
        let may = matches!(
            self.step,
            QueueStep::Failed | QueueStep::Stopped | QueueStep::Skipped
        );
        may.then(|| Self {
            again_of: Some(self.id),
            call: self.call,
            ..Self::new(self.draft(), position, at)
        })
    }

    pub fn was_interrupted(&self) -> bool {
        self.step == QueueStep::Asked && self.reason == Some(QueueReason::Person)
    }

    pub fn holds_its_copy(&self) -> bool {
        !self.step.is_over() || self.seen_at.is_none()
    }

    pub fn got_a_copy(&self) -> bool {
        let came_that_far = match (self.step, &self.reason) {
            (QueueStep::Waiting | QueueStep::Preparing | QueueStep::Skipped, _) => false,
            (QueueStep::Failed, Some(why)) => !why.came_before_the_copy(),
            _ => true,
        };
        self.place == TaskPlace::NewCopy && self.session_id.is_some() && came_that_far
    }

    pub fn waits_for(&self) -> Option<QueueTaskId> {
        match (self.after, self.place) {
            (TaskAfter::Task(id, _), _) | (_, TaskPlace::SameCopy(id)) => Some(id),
            _ => None,
        }
    }
}
