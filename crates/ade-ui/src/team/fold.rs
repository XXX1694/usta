use std::time::Duration;

use crate::motion::{Edge, opened};
use crate::tokens::ease_out;
use crate::tokens::motion::WORDS_COME;
use crate::tokens::team::LINE_COMES;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Fold {
    Open(Edge),
    Stands,
    Folds(Edge),
}

pub(super) const FOLDED: Edge = Edge {
    opened: 1.0,
    words: 0.0,
};

pub(super) fn folding(since: Duration) -> Edge {
    Edge {
        opened: opened(since),
        words: Edge::leaving(since).words,
    }
}

impl Fold {
    pub(super) fn share(self) -> f32 {
        match self {
            Fold::Open(edge) => 1.0 - edge.opened,
            Fold::Stands => 0.0,
            Fold::Folds(edge) => edge.opened,
        }
    }

    pub(super) fn words(self) -> f32 {
        match self {
            Fold::Open(edge) | Fold::Folds(edge) => edge.words,
            Fold::Stands => 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Came {
    pub(super) opened: f32,
    pub(super) line: f32,
    pub(super) words: f32,
}

impl Came {
    pub(super) const WHOLE: Self = Self {
        opened: 1.0,
        line: 1.0,
        words: 1.0,
    };

    pub(super) fn after(passed: Duration) -> Self {
        let share = |passed: Duration, whole: Duration| {
            (passed.as_secs_f32() / whole.as_secs_f32()).min(1.0)
        };
        Self {
            opened: opened(passed),
            line: ease_out(share(passed, LINE_COMES)),
            words: share(passed.saturating_sub(LINE_COMES), WORDS_COME),
        }
    }

    #[cfg(test)]
    pub(super) fn moves(self) -> bool {
        self != Self::WHOLE
    }
}
