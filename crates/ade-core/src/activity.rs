use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};

use crate::ids::{ActivityId, SessionId};
use crate::time;

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum DetailLevel {
    Task,
    #[default]
    Activity,
    Raw,
}

impl DetailLevel {
    pub const ALL: [DetailLevel; 3] = [DetailLevel::Task, DetailLevel::Activity, DetailLevel::Raw];

    pub fn label(self) -> &'static str {
        match self {
            DetailLevel::Task => "Tasks",
            DetailLevel::Activity => "Activity",
            DetailLevel::Raw => "Raw",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivityState {
    #[default]
    Running,
    Done,
    Failed,
    NeedsYou,
}

impl ActivityState {
    pub fn label(self) -> &'static str {
        match self {
            ActivityState::Running => "Running",
            ActivityState::Done => "Done",
            ActivityState::Failed => "Failed",
            ActivityState::NeedsYou => "Needs you",
        }
    }

    pub fn is_open(self) -> bool {
        matches!(self, ActivityState::Running | ActivityState::NeedsYou)
    }
}

#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityItem {
    pub id: ActivityId,
    pub session_id: SessionId,
    pub role: String,
    pub text: String,
    pub state: ActivityState,
    pub started_at: DateTime<Utc>,
    pub finished_at: Option<DateTime<Utc>>,
}

impl ActivityItem {
    pub fn new(session_id: SessionId, role: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            id: ActivityId::new(),
            session_id,
            role: role.into(),
            text: text.into(),
            state: ActivityState::Running,
            started_at: time::now(),
            finished_at: None,
        }
    }

    pub fn with_id(mut self, id: ActivityId) -> Self {
        self.id = id;
        self
    }

    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }

    pub fn with_state(mut self, state: ActivityState) -> Self {
        self.set_state(state);
        self
    }

    pub fn with_timestamps(
        mut self,
        started_at: DateTime<Utc>,
        finished_at: Option<DateTime<Utc>>,
    ) -> Self {
        self.started_at = started_at;
        self.finished_at = finished_at;
        self
    }

    pub fn set_state(&mut self, state: ActivityState) {
        self.state = state;
        self.finished_at = if state.is_open() {
            None
        } else {
            Some(self.finished_at.unwrap_or_else(time::now))
        };
    }

    pub fn line(&self) -> String {
        format!("{} · {}", self.role, self.text)
    }

    pub fn duration(&self) -> Option<TimeDelta> {
        self.finished_at
            .map(|finished_at| finished_at - self.started_at)
    }
}
