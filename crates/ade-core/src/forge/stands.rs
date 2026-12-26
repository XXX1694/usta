use super::check::{Outcome, Tally};
use super::pr::{Gate, Joins, Pr, PrState, Review};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Proven {
    All,
    Cancelled { passed: usize, cancelled: usize },
    Partly { passed: usize, all: usize },
    Nothing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stands {
    Merged,
    Closed,
    Queued,
    Conflicts,
    Failed(Vec<String>),
    NotRun(Vec<String>),
    ChangesAsked(Vec<String>),
    Checking { done: usize, all: usize },
    NotSaidYet,
    Draft,
    Behind,
    AwaitsReview,
    Held,
    Ready { proven: Proven, may_merge: bool },
}

fn proven(tally: &Tally) -> Proven {
    let (passed, all) = (tally.passed, tally.all());
    match tally {
        _ if all == 0 => Proven::Nothing,
        _ if passed == all => Proven::All,
        Tally { others: 0, .. } => Proven::Cancelled {
            passed,
            cancelled: tally.cancelled,
        },
        _ => Proven::Partly { passed, all },
    }
}

impl Pr {
    pub fn before_new_checks(&self) -> Self {
        Self {
            joins: Joins::Unknown,
            gate: Gate::Unknown,
            checks: Vec::new(),
            ..self.clone()
        }
    }

    fn names_of(&self, outcome: &Outcome) -> Vec<String> {
        let such = self.checks.iter().filter(|it| it.outcome == *outcome);
        such.map(|check| check.name.clone()).collect()
    }

    pub fn stands(&self) -> Stands {
        match self.state {
            PrState::Merged => return Stands::Merged,
            PrState::Closed => return Stands::Closed,
            PrState::Queued => return Stands::Queued,
            PrState::Open => {}
        }
        if self.joins == Joins::Conflicts {
            return Stands::Conflicts;
        }
        let failed = self.names_of(&Outcome::Failed);
        if !failed.is_empty() {
            return Stands::Failed(failed);
        }
        let not_run = self.names_of(&Outcome::NotRun);
        if !not_run.is_empty() {
            return Stands::NotRun(not_run);
        }
        if self.review == Review::ChangesRequested {
            return Stands::ChangesAsked(self.asked_by.clone());
        }
        let tally = self.tally();
        if tally.going > 0 {
            return Stands::Checking {
                done: tally.done(),
                all: tally.all(),
            };
        }
        if self.joins == Joins::Unknown || self.gate == Gate::Unknown {
            return Stands::NotSaidYet;
        }
        if self.is_draft {
            return Stands::Draft;
        }
        if self.gate == Gate::Behind {
            return Stands::Behind;
        }
        if self.review == Review::Awaited {
            return Stands::AwaitsReview;
        }
        let proven = proven(&tally);
        match self.gate {
            Gate::Blocked => Stands::Held,
            Gate::OpenWithFailures if proven == Proven::All => Stands::NotSaidYet,
            gate => Stands::Ready {
                proven,
                may_merge: gate == Gate::Open,
            },
        }
    }
}
