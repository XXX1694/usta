use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::check::{Check, Outcome};
use super::pr::Pr;
use super::repo::PrId;
use crate::gist::gist;

pub const MOST_TRIES: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fell {
    pub check: String,
    pub group: String,
    pub trail: String,
}

impl Fell {
    pub fn of(check: &Check, log: &str) -> Option<Self> {
        let trail = gist(log);
        let has_a_reason = check.outcome == Outcome::Failed && !trail.is_empty();
        has_a_reason.then(|| Self {
            check: check.name.clone(),
            group: check.group.clone(),
            trail,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Try {
    pub head: String,
    pub fell: Vec<Fell>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WhyOff {
    ThreeTries,
    SameError,
    NotHeard,
    NoCommit,
    Person,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Wait {
    NotPushed,
    PersonWorks,
    NoAgent,
    Plan(DateTime<Utc>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Rests,
    Sends(Try),
    Waits(Wait),
    Stops(WhyOff),
    Mended(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct Here<'a> {
    pub head: &'a str,
    pub is_sent: bool,
    pub is_agent_there: bool,
    pub is_agent_free: bool,
    pub has_it_answered: bool,
    pub does_a_person_work: bool,
    pub plan_rests_until: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repair {
    pub pr: PrId,
    pub made: Vec<Try>,
    pub counted: usize,
    pub why_off: Option<WhyOff>,
}

fn has_passed(pr: &Pr) -> bool {
    let tally = pr.tally();
    tally.passed > 0 && tally.passed == tally.all()
}

impl Repair {
    pub fn of(pr: PrId) -> Self {
        Self {
            pr,
            made: Vec::new(),
            counted: 0,
            why_off: None,
        }
    }

    pub fn key(&self, head: &str) -> String {
        format!("repair:{}:{head}", self.pr.page())
    }

    pub fn takes(&mut self, made: Try) {
        self.made.push(made);
        self.counted += 1;
    }

    pub fn begins_anew(&mut self) {
        self.counted = 0;
    }

    pub fn is_asked_for_again(&mut self) {
        if self.why_off.take().is_some_and(|why| why != WhyOff::Person) {
            self.counted = 0;
        }
    }

    fn was_sent(&self, head: &str) -> bool {
        self.made.iter().any(|made| made.head == head)
    }

    fn falls_the_same_way(&self, fell: &[Fell]) -> bool {
        let last = self.made.last().filter(|_| self.counted > 0);
        last.is_some_and(|last| fell.iter().any(|fell| last.fell.contains(fell)))
    }

    pub fn next(&self, pr: &Pr, fell: &[Fell], here: &Here) -> Step {
        let is_its_own = pr.id == self.pr && !pr.from_a_fork && !pr.is_over();
        if self.why_off.is_some() || !is_its_own || pr.is_going() {
            return Step::Rests;
        }
        if has_passed(pr) && self.counted > 0 {
            return Step::Mended(self.counted);
        }
        if pr.failed().next().is_none() {
            return Step::Rests;
        }
        let is_pushed = here.head == pr.head;
        if self.was_sent(&pr.head) {
            return match is_pushed {
                _ if !here.is_agent_free => Step::Rests,
                true if here.has_it_answered => Step::Stops(WhyOff::NoCommit),
                false if !here.is_sent => Step::Waits(Wait::NotPushed),
                _ => Step::Rests,
            };
        }
        if fell.is_empty() || !is_pushed {
            return Step::Rests;
        }
        if self.falls_the_same_way(fell) {
            return Step::Stops(WhyOff::SameError);
        }
        if self.counted >= MOST_TRIES {
            return Step::Stops(WhyOff::ThreeTries);
        }
        if here.does_a_person_work {
            return Step::Waits(Wait::PersonWorks);
        }
        if !here.is_agent_there {
            return Step::Waits(Wait::NoAgent);
        }
        if let Some(until) = here.plan_rests_until {
            return Step::Waits(Wait::Plan(until));
        }
        if !here.is_agent_free {
            return Step::Rests;
        }
        Step::Sends(Try {
            head: pr.head.clone(),
            fell: fell.to_vec(),
        })
    }
}
