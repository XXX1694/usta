use ade_core::forge::{Joins, Pr, PrState};
use ade_core::lack::Lack;
use chrono::{DateTime, TimeDelta, Utc};

use super::pace::{Sight, after_a_lack, after_an_answer};
use crate::door::Marks;

const WHOLE_AGAIN: TimeDelta = TimeDelta::minutes(10);
pub(super) const FRESH: TimeDelta = TimeDelta::minutes(1);

#[derive(Default)]
pub(super) struct Watched {
    pub(super) seen: Option<Pr>,
    pub(super) marks: Option<Marks>,
    pub(super) read_at: Option<DateTime<Utc>>,
    pub(super) whole_at: Option<DateTime<Utc>>,
    pub(super) tried_at: Option<DateTime<Utc>>,
    pub(super) lack: Option<Lack>,
    pub(super) lacks: usize,
    pub(super) thinks: usize,
    pub(super) soon: Vec<DateTime<Utc>>,
    pub(super) is_asked: bool,
    pub(super) left: Option<(String, DateTime<Utc>)>,
}

impl Watched {
    pub(super) fn is_over(&self) -> bool {
        self.seen.as_ref().is_some_and(Pr::is_over)
    }

    pub(super) fn waits_for_new_checks(&mut self, head: &str, now: DateTime<Utc>) -> bool {
        let is_older = |pr: &&Pr| !pr.is_over() && !pr.head.starts_with(head);
        let Some(seen) = self.seen.as_ref().filter(is_older) else {
            return false;
        };
        let waits = seen.before_new_checks();
        self.left = Some((seen.head.clone(), now));
        self.seen = Some(waits);
        true
    }

    pub(super) fn is_the_one_before(&self, pr: &Pr, now: DateTime<Utc>) -> bool {
        let left = self.left.as_ref();
        left.is_some_and(|(head, at)| *head == pr.head && !pr.is_over() && now - *at < FRESH)
    }

    pub(super) fn next(&self, now: DateTime<Utc>, sight: Sight) -> Option<DateTime<Utc>> {
        if self.is_asked {
            return None;
        }
        let Some(tried_at) = self.tried_at else {
            return Some(now);
        };
        let usual = match (&self.lack, &self.seen) {
            (Some(lack), _) => after_a_lack(lack, tried_at, self.lacks.saturating_sub(1), sight),
            (None, Some(pr)) => after_an_answer(pr, tried_at, self.thinks, sight),
            (None, None) => tried_at.checked_add_signed(FRESH),
        };
        self.soon.iter().copied().chain(usual).min()
    }

    pub(super) fn known(&self, now: DateTime<Utc>) -> Option<Marks> {
        let is_recent = self.whole_at.is_some_and(|at| now - at < WHOLE_AGAIN);
        let is_settled = self
            .seen
            .as_ref()
            .is_some_and(|pr| pr.state == PrState::Open && pr.joins != Joins::Unknown);
        self.marks.clone().filter(|_| is_recent && is_settled)
    }
}
