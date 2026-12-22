use std::time::Duration;

use crate::compare::Seen;

#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    Passed,
    NotChecked,
    Failed(String),
    Stopped,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Done {
    pub outcome: Outcome,
    pub took: Duration,
    pub seen: Option<Seen>,
    pub on_screen: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Played {
    pub all: bool,
    pub at: usize,
    pub last: Done,
}
