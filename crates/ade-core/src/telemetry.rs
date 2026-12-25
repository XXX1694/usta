use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskState {
    #[default]
    Pending,
    InProgress,
    Done,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionTask {
    pub title: String,
    pub state: TaskState,
    #[serde(default)]
    pub is_current: bool,
}

impl SessionTask {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            state: TaskState::Pending,
            is_current: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskProgress {
    pub done: usize,
    pub total: usize,
}

impl TaskProgress {
    pub fn percent(self) -> u8 {
        percent(self.done as u64, self.total as u64)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextUsage {
    pub used_tokens: u64,
    pub window_tokens: u64,
}

impl ContextUsage {
    pub fn percent(self) -> u8 {
        percent(self.used_tokens, self.window_tokens)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanUsage {
    pub five_hour_percent: Option<u8>,
    pub weekly_percent: Option<u8>,
    #[serde(default)]
    pub five_hour_resets_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub weekly_resets_at: Option<DateTime<Utc>>,
}

fn percent(part: u64, whole: u64) -> u8 {
    if whole == 0 {
        return 0;
    }
    let scaled = u128::from(part) * 100 / u128::from(whole);
    u8::try_from(scaled.min(100)).unwrap_or(100)
}
