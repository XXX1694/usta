use ade_core::{SessionId, time};
use chrono::{DateTime, Days, Local, NaiveDateTime, NaiveTime, TimeDelta, Utc};
use gpui_kit::Context;

use super::Cockpit;

const LONG: TimeDelta = TimeDelta::minutes(10);
const A_NIGHT: TimeDelta = TimeDelta::hours(4);
const DEEP_NIGHT: u32 = 3;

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

    pub fn ended_at(&self) -> DateTime<Utc> {
        self.to
    }

    pub fn is_a_night(&self) -> bool {
        let (from, to) = (
            self.from.with_timezone(&Local),
            self.to.with_timezone(&Local),
        );
        let deep = NaiveTime::from_hms_opt(DEEP_NIGHT, 0, 0).unwrap_or_default();
        let left = from.date_naive();
        let nights = [left, left + Days::new(1)].map(|day| day.and_time(deep));
        let is_covered =
            |night: &NaiveDateTime| (from.naive_local()..=to.naive_local()).contains(night);
        self.to - self.from >= A_NIGHT && nights.iter().any(is_covered)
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
        self.somebody_looks_at_the_prs(cx);
        self.looks_where_claude_was_opened(None, cx);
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

#[cfg(test)]
mod tests {
    use chrono::{Local, TimeDelta, TimeZone, Utc};

    use super::Absence;

    fn is_a_night(hour: u32, minute: u32, lasted: TimeDelta) -> bool {
        let from = Local
            .with_ymd_and_hms(2026, 6, 10, hour, minute, 0)
            .unwrap();
        let from = from.with_timezone(&Utc);
        let to = from + lasted;
        Absence { from, to }.is_a_night()
    }

    #[test]
    fn a_night_is_found_wherever_it_lies_in_the_absence() {
        assert!(is_a_night(23, 0, TimeDelta::hours(9)));
        assert!(is_a_night(1, 0, TimeDelta::hours(7)));
        assert!(is_a_night(23, 0, TimeDelta::minutes(25 * 60 + 15)));
        assert!(is_a_night(23, 0, TimeDelta::days(3)));
    }

    #[test]
    fn a_day_and_an_evening_are_no_night() {
        assert!(!is_a_night(9, 0, TimeDelta::hours(9)));
        assert!(!is_a_night(18, 0, TimeDelta::hours(6)));
        assert!(!is_a_night(1, 0, TimeDelta::hours(3)));
    }
}
