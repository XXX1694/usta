use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoalEnd {
    pub at: DateTime<Utc>,
    pub took_seconds: Option<u64>,
    pub is_reached: bool,
}
