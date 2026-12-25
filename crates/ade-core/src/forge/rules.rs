use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Merging {
    Merge,
    Squash,
    Rebase,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rules {
    pub ways: Vec<Merging>,
    pub usual: Merging,
    pub may_merge: bool,
    pub base: String,
    pub deletes_branch: bool,
    pub is_fork: bool,
}

impl Rules {
    pub fn way(&self, last: Option<Merging>) -> Option<Merging> {
        let is_allowed = |way: &Merging| self.ways.contains(way);
        last.filter(is_allowed)
            .or(Some(self.usual).filter(is_allowed))
            .or_else(|| self.ways.first().copied())
    }
}
