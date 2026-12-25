use ade_core::forge::{Followed, Pr, Stands};

use crate::cockpit::HomeKey;
use crate::signal::Sign;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrMood {
    NeedsYou,
    Goes,
    Ready,
    Rests,
}

impl PrMood {
    fn of(pr: &Pr) -> Self {
        match pr.stands() {
            Stands::Conflicts | Stands::Failed(_) | Stands::ChangesAsked(_) => PrMood::NeedsYou,
            Stands::Queued | Stands::Checking { .. } | Stands::NotSaidYet => PrMood::Goes,
            Stands::Ready { .. } => PrMood::Ready,
            Stands::Merged
            | Stands::Closed
            | Stands::NotRun(_)
            | Stands::Draft
            | Stands::Behind
            | Stands::AwaitsReview
            | Stands::Held => PrMood::Rests,
        }
    }

    pub(crate) fn told_by(followed: &Followed) -> Option<Self> {
        followed.seen.as_ref().map(Self::of)
    }

    pub(crate) fn section(self) -> HomeKey {
        match self {
            PrMood::NeedsYou => HomeKey::NeedsYou,
            PrMood::Goes => HomeKey::Working,
            PrMood::Ready => HomeKey::Review,
            PrMood::Rests => HomeKey::Idle,
        }
    }

    pub(crate) fn sign(self) -> Sign {
        match self {
            PrMood::NeedsYou => Sign::NeedsYou,
            PrMood::Goes => Sign::GoesThere,
            PrMood::Ready => Sign::Ready,
            PrMood::Rests => Sign::Answered,
        }
    }
}
