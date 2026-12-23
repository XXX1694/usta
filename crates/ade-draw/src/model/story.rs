use serde::{Deserialize, Serialize};

use super::Kind;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Actor {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<Kind>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "step", rename_all = "snake_case")]
pub enum Step {
    Message {
        from: usize,
        to: usize,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        text: String,
        #[serde(default)]
        reply: bool,
        #[serde(default)]
        matters: bool,
    },
    Note {
        from: usize,
        to: usize,
        text: String,
    },
    Open {
        word: String,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        text: String,
    },
    Else {
        #[serde(default, skip_serializing_if = "String::is_empty")]
        text: String,
    },
    Close,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sequence {
    pub actors: Vec<Actor>,
    pub steps: Vec<Step>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Moment {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub when: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub section: String,
    #[serde(default)]
    pub matters: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Timeline {
    pub moments: Vec<Moment>,
}
