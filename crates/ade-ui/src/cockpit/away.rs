use ade_core::{SessionId, time};
use chrono::{DateTime, TimeDelta, Utc};
use gpui_kit::Context;

use super::Cockpit;

const LONG: TimeDelta = TimeDelta::minutes(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Absence {
    from: DateTime<Utc>,
    to: DateTime<Utc>,
}

impl Absence {
    fn since(from: DateTime<Utc>) -> Option<Self> {
        let to = time::now();
        (to - from >= LONG).then_some(Self { from, to })
    }

    pub fn covers(&self, at: DateTime<Utc>) -> bool {
        (self.from..=self.to).contains(&at)
    }

    pub fn seconds(&self) -> u64 {
        u64::try_from((self.to - self.from).num_seconds()).unwrap_or(0)
    }
}

#[derive(Default)]
pub(super) struct Away {
    left_at: Option<DateTime<Utc>>,
    absence: Option<Absence>,
}

impl Cockpit {
    pub fn absence(&self) -> Option<Absence> {
        self.away.absence
    }

    pub fn leaves(&mut self, cx: &Context<Self>) -> DateTime<Utc> {
        self.nobody_looks_at_the_prs(cx);
        *self.away.left_at.get_or_insert_with(time::now)
    }

    pub fn comes_back(&mut self, cx: &mut Context<Self>) {
        self.somebody_looks_at_the_prs();
        let absence = self.away.left_at.take().and_then(Absence::since);
        if absence.is_some() {
            self.away.absence = absence;
            cx.notify();
        }
        let in_sight = [self.shown_session(), self.beside_shown()];
        for id in in_sight.into_iter().flatten() {
            self.sees(&[id], cx);
        }
    }

    pub fn was_closed_at(&mut self, millis: Option<i64>) {
        let left = millis.and_then(DateTime::from_timestamp_millis);
        self.away.absence = left.and_then(Absence::since);
    }

    pub fn sees(&mut self, sessions: &[SessionId], cx: &mut Context<Self>) {
        for id in sessions {
            let known = self.state.session(*id);
            if known.is_some_and(|session| session.has_news()) {
                self.remark(*id, |session| session.is_seen(), cx);
            }
        }
    }
}
