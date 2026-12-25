use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Going {
    pub key: Uuid,
    pub text: String,
    pub since: DateTime<Utc>,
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
}

impl Unsent {
    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty() && self.queued.is_empty() && self.going.is_none()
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
