use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Standing {
    Me,
    Insider,
    Outsider,
    Bot,
}

impl Standing {
    pub fn is_outside(self) -> bool {
        matches!(self, Standing::Outsider | Standing::Bot)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Author {
    pub login: String,
    pub standing: Standing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub author: Author,
    pub text: String,
    pub hid_something: bool,
    pub url: Option<String>,
    pub at: DateTime<Utc>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thread {
    pub id: String,
    pub path: Option<String>,
    pub line: Option<u32>,
    pub is_outdated: bool,
    pub is_resolved: bool,
    pub notes: Vec<Note>,
}
