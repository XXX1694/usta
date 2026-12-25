use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

const CROSSED_ENOUGH: u8 = 2;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HintsSeen {
    seen: BTreeSet<String>,
    crossed: u8,
}

impl HintsSeen {
    pub fn is_over(&self, hint: &str) -> bool {
        self.crossed >= CROSSED_ENOUGH || self.seen.contains(hint)
    }

    pub fn is_fresh(&self) -> bool {
        self.seen.is_empty()
    }

    pub fn did(&mut self, hint: &str) {
        self.seen.insert(hint.to_owned());
        if self.crossed < CROSSED_ENOUGH {
            self.crossed = 0;
        }
    }

    pub fn cross(&mut self, hint: &str) {
        self.seen.insert(hint.to_owned());
        self.crossed = self.crossed.saturating_add(1);
    }
}
