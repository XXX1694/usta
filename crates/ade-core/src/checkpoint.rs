use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::ids::SessionId;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Checkpoint {
    pub id: String,
    pub note: String,
    pub taken_at: DateTime<Utc>,
    #[serde(default)]
    pub left_out: Vec<String>,
    #[serde(default)]
    pub late: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WentBack {
    pub to: String,
    pub saved: Checkpoint,
    pub written: Vec<String>,
    pub removed: Vec<String>,
    pub kept: Vec<String>,
    #[serde(default)]
    pub failed: Vec<String>,
    pub commits_stay: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CheckpointNews {
    Taken(Checkpoint),
    NotTaken { reason: String },
    WentBack(WentBack),
    Refused { reason: String },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoBack {
    pub session_id: SessionId,
    pub checkpoint: String,
}
