use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::ids::{QueueTaskId, SessionId};
use crate::trouble::Cause;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunWhy {
    First,
    Mend,
    Reset,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct QueueRun {
    pub task_id: QueueTaskId,
    pub number: u32,
    pub session_id: SessionId,
    #[serde(default)]
    pub agent_session: Option<String>,
    pub why: RunWhy,
    pub began_at: DateTime<Utc>,
    #[serde(default)]
    pub ended_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub exit: Option<Cause>,
    #[serde(default)]
    pub dollars: Option<f64>,
    #[serde(default)]
    pub five_hour: PlanSpent,
    #[serde(default)]
    pub weekly: PlanSpent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stretch {
    pub began_at: DateTime<Utc>,
    pub ended_at: DateTime<Utc>,
    #[serde(default)]
    pub is_after_a_limit: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanSpent {
    pub from: Option<u8>,
    pub to: Option<u8>,
}

impl QueueRun {
    pub(super) fn stretch(&self, now: DateTime<Utc>) -> Stretch {
        Stretch {
            began_at: self.began_at,
            ended_at: self.ended_at.unwrap_or(now),
            is_after_a_limit: self.why == RunWhy::Reset,
        }
    }

    pub fn begins(
        task_id: QueueTaskId,
        number: u32,
        session_id: SessionId,
        why: RunWhy,
        at: DateTime<Utc>,
    ) -> Self {
        Self {
            task_id,
            number,
            session_id,
            agent_session: None,
            why,
            began_at: at,
            ended_at: None,
            exit: None,
            dollars: None,
            five_hour: PlanSpent::default(),
            weekly: PlanSpent::default(),
        }
    }
}
