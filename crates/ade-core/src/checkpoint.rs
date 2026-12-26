use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::ids::SessionId;
use crate::proof::ProvenChange;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Moment {
    #[default]
    Before,
    After,
    Again,
    Saved,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Checkpoint {
    pub id: String,
    pub note: String,
    pub taken_at: DateTime<Utc>,
    #[serde(default)]
    pub left_out: Vec<String>,
    #[serde(default)]
    pub late: bool,
    #[serde(default)]
    pub moment: Moment,
}

impl Checkpoint {
    pub fn is_for_a_person(&self) -> bool {
        matches!(self.moment, Moment::Before | Moment::Saved)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stays {
    TooLarge,
    Ignored,
    OwnRepository,
    NotKept,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mine {
    pub path: String,
    pub agent_too: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Foreseen {
    pub to: String,
    pub seen: String,
    pub change: Vec<String>,
    pub go: Vec<String>,
    pub come_again: Vec<String>,
    pub stay: Vec<(String, Stays)>,
    pub mine: Vec<Mine>,
    #[serde(default)]
    pub counts: Vec<ProvenChange>,
    pub knows_mine: bool,
    pub commits_stay: bool,
}

impl Foreseen {
    pub fn is_nothing(&self) -> bool {
        self.change.is_empty() && self.go.is_empty() && self.come_again.is_empty()
    }

    pub fn is_only_mine(&self) -> bool {
        let mut paths = self.change.iter().chain(&self.go).chain(&self.come_again);
        !self.is_nothing() && paths.all(|path| self.mine.iter().any(|mine| mine.path == *path))
    }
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
    #[serde(default)]
    pub left_mine: Vec<String>,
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
    #[serde(default)]
    pub seen: Option<String>,
    #[serde(default)]
    pub leave: Vec<String>,
}
