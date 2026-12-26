use ade_core::broke::{Answer, Turn};
use ade_core::{Checkpoint, ProvenChange};

use super::Survey;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotChecked {
    NotStarted,
    TooLong,
    DoesNotBuild,
    Lacks(Vec<String>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Culprit {
    pub turns: Vec<Turn>,
    pub changes: Vec<ProvenChange>,
    pub back_to: Option<Checkpoint>,
    pub not_checked: usize,
    pub runs: usize,
    pub trees: (String, String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Finding {
    Broke(Box<Culprit>),
    Always { since: usize },
    Unsteady { at: usize },
    PassesApart,
    FailsApart,
    NotChecked(Vec<(usize, NotChecked)>),
    BaseNotKnown,
    Stopped,
    Trouble(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BrokeNews {
    Prepares,
    Stands(Survey),
    Runs {
        at: usize,
        done: usize,
        about: usize,
    },
    Heard {
        at: usize,
        answer: Answer,
    },
    Over(Finding),
}
