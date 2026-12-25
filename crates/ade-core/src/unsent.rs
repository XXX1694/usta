use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::ids::EventId;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Going {
    pub key: Uuid,
    pub text: String,
    pub since: DateTime<Utc>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Changing {
    pub message: EventId,
    pub said_at: DateTime<Utc>,
    pub before: String,
    pub was_a_goal: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unsent {
    pub text: String,
    pub is_goal: bool,
    pub queued: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_held: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub going: Option<Going>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changing: Option<Changing>,
}

impl Unsent {
    pub fn is_empty(&self) -> bool {
        let is_silent = self.text.trim().is_empty() && self.queued.is_empty();
        is_silent && self.going.is_none() && self.changing.is_none()
    }

    pub fn may_go_on(&self) -> bool {
        !self.is_held && !self.queued.is_empty() && self.going.is_none()
    }

    pub fn sets_off(&mut self, at: DateTime<Utc>) -> Option<Going> {
        if !self.may_go_on() {
            return None;
        }
        self.going = Some(Going {
            key: Uuid::now_v7(),
            text: self.queued.remove(0),
            since: at,
        });
        self.going.clone()
    }

    pub fn turns_back(&mut self) {
        if let Some(going) = self.going.take() {
            self.queued.insert(0, going.text);
        }
    }
}
