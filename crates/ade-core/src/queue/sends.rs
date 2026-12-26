use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::QueuedTask;
use crate::ids::QueueTaskId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SendWhy {
    Task,
    Mend,
    Reset,
    Repair,
    Said,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SendState {
    #[default]
    Planned,
    Typed,
    Heard,
    ByClaude,
    GaveUp,
}

impl SendState {
    pub fn is_settled(self) -> bool {
        matches!(self, SendState::Heard | SendState::ByClaude)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueSend {
    pub key: String,
    pub task_id: Option<QueueTaskId>,
    pub run: u32,
    pub why: SendWhy,
    pub state: SendState,
    #[serde(default)]
    pub prompt_id: Option<String>,
    pub planned_at: DateTime<Utc>,
    #[serde(default)]
    pub typed_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub heard_at: Option<DateTime<Utc>>,
}

impl QueuedTask {
    pub fn send_key(&self, why: SendWhy) -> Option<String> {
        match why {
            SendWhy::Task => Some(format!("task:{}", self.id)),
            SendWhy::Mend => Some(format!("mend:{}", self.id)),
            SendWhy::Reset => Some(format!("reset:{}:{}", self.id, self.stops)),
            SendWhy::Repair | SendWhy::Said => None,
        }
    }

    pub fn send(&self, why: SendWhy, run: u32, at: DateTime<Utc>) -> Option<QueueSend> {
        Some(QueueSend {
            key: self.send_key(why)?,
            task_id: Some(self.id),
            run,
            why,
            state: SendState::Planned,
            prompt_id: None,
            planned_at: at,
            typed_at: None,
            heard_at: None,
        })
    }
}
