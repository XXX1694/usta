use chrono::{DateTime, TimeDelta, Utc};

use super::span::{Stretch, idle_while, joined};
use crate::ids::EventId;

const SIDE_BY_SIDE: TimeDelta = TimeDelta::seconds(2);

#[derive(Clone, Copy, Debug, PartialEq)]
struct Act {
    id: EventId,
    holds: bool,
    stretch: Stretch,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Acts(Vec<Act>);

impl Acts {
    pub(super) fn begins(&mut self, id: EventId, holds: bool, at: DateTime<Utc>) {
        self.0.push(Act {
            id,
            holds,
            stretch: Stretch {
                from: at,
                until: None,
            },
        });
    }

    pub(super) fn finishes(&mut self, id: EventId, at: DateTime<Utc>) {
        if let Some(act) = self.0.iter_mut().rev().find(|act| act.id == id) {
            act.stretch.until = Some(at);
        }
    }

    pub(super) fn went_on_after(&self, at: DateTime<Utc>) -> bool {
        self.0.iter().any(|act| act.stretch.from > at)
    }

    pub(super) fn left_behind(&self, from: DateTime<Utc>) -> Option<DateTime<Utc>> {
        let later = self.0.iter().map(|act| act.stretch.from);
        later.filter(|later| *later > from + SIDE_BY_SIDE).min()
    }

    fn told(&self, act: &Act) -> Stretch {
        let from = act.stretch.from;
        let next = self.left_behind(from).filter(|_| !act.holds);
        let until = match (act.stretch.until, next) {
            (Some(until), Some(next)) => Some(until.min(next)),
            (until, next) => until.or(next),
        };
        Stretch { from, until }
    }

    pub(super) fn waits_while(
        &self,
        others: Vec<Stretch>,
        began: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Vec<Stretch> {
        let others = joined(others, now);
        let whole = |holds: bool| {
            let own = self.0.iter().filter(|act| act.holds == holds);
            joined(own.map(|act| self.told(act)).collect(), now)
        };
        let mut waits = idle_while(&others, &whole(false), began, now);
        waits.extend(whole(true));
        joined(waits, now)
    }
}
