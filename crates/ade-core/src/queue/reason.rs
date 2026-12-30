use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::QueueStep;
use crate::ids::QueueTaskId;
use crate::trouble::{Cause, Limit};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "why", content = "of", rename_all = "snake_case")]
pub enum QueueReason {
    AfterTask(QueueTaskId),
    AfterTime(DateTime<Utc>),
    Places,
    FolderBusy,
    Paused,
    Late,
    HostWasDown,
    Battery,
    AskedMany,
    Reserve,
    BeforeNotGood,
    Copy(String),
    FolderGone,
    Setup(String),
    NoSpace,
    Hooks(String),
    Trust,
    SignIn,
    NotHeard,
    Permission,
    Question,
    Plan,
    Terminal,
    FiveHour,
    Weekly,
    Model(String),
    Unnamed,
    AsksInWords,
    Checks(String),
    ChecksNotRun(String),
    Fault(Cause),
    Person,
    CrashAgain(Cause),
    Circles(String),
    Silent,
    LimitAgain,
    Missed(u32),
    StillGoes(u32),
}

impl QueueReason {
    pub fn of_a_limit(limit: &Limit) -> Option<Self> {
        match limit {
            Limit::FiveHour => Some(QueueReason::FiveHour),
            Limit::Weekly => Some(QueueReason::Weekly),
            Limit::Model(name) => Some(QueueReason::Model(name.clone())),
            Limit::Unnamed => Some(QueueReason::Unnamed),
            Limit::Spend => None,
        }
    }

    pub(super) fn is_of_the_preparation(&self) -> bool {
        matches!(
            self,
            QueueReason::Copy(_)
                | QueueReason::FolderGone
                | QueueReason::Setup(_)
                | QueueReason::NoSpace
                | QueueReason::Hooks(_)
        )
    }

    pub(super) fn came_before_the_copy(&self) -> bool {
        self.is_of_the_preparation() && !matches!(self, QueueReason::Setup(_))
    }

    pub fn may_be_given(&self, step: QueueStep) -> bool {
        use QueueReason as Why;
        match step {
            QueueStep::Waiting => matches!(
                self,
                Why::AfterTask(_)
                    | Why::AfterTime(_)
                    | Why::Places
                    | Why::FolderBusy
                    | Why::Paused
                    | Why::Late
                    | Why::HostWasDown
                    | Why::Battery
                    | Why::AskedMany
                    | Why::NoSpace
                    | Why::Reserve
                    | Why::Fault(Cause::Offline)
            ),
            QueueStep::Asked => matches!(
                self,
                Why::Trust
                    | Why::SignIn
                    | Why::Permission
                    | Why::Question
                    | Why::Plan
                    | Why::Terminal
                    | Why::Person
            ),
            QueueStep::Limited => matches!(
                self,
                Why::FiveHour
                    | Why::Weekly
                    | Why::Model(_)
                    | Why::Unnamed
                    | Why::Reserve
                    | Why::Paused
                    | Why::Fault(Cause::Offline | Cause::ServerFault | Cause::Overloaded)
            ),
            QueueStep::Done => matches!(self, Why::AsksInWords),
            QueueStep::Failed => matches!(
                self,
                Why::Copy(_)
                    | Why::FolderGone
                    | Why::Setup(_)
                    | Why::NoSpace
                    | Why::Hooks(_)
                    | Why::NotHeard
                    | Why::Checks(_)
                    | Why::ChecksNotRun(_)
                    | Why::Fault(_)
            ),
            QueueStep::Stopped => matches!(
                self,
                Why::Person | Why::CrashAgain(_) | Why::Circles(_) | Why::Silent | Why::LimitAgain
            ),
            QueueStep::Skipped => matches!(
                self,
                Why::BeforeNotGood | Why::Missed(_) | Why::StillGoes(_)
            ),
            QueueStep::Preparing
            | QueueStep::Starting
            | QueueStep::Working
            | QueueStep::Checking => false,
        }
    }
}
