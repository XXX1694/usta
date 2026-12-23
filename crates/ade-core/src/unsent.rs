use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unsent {
    pub text: String,
    pub is_goal: bool,
    pub queued: Vec<String>,
}

impl Unsent {
    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty() && self.queued.is_empty()
    }
}
