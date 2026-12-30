use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

const TIME_TO_SWITCH_IT_OFF: i64 = 10 * 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Day,
    Week,
    Month,
    First,
}

impl Mark {
    pub const ALL: [Self; 4] = [Self::Day, Self::Week, Self::Month, Self::First];

    pub fn file(self) -> &'static str {
        match self {
            Self::Day => "day.txt",
            Self::Week => "week.txt",
            Self::Month => "month.txt",
            Self::First => "first.txt",
        }
    }

    fn stamp(self, now: DateTime<Utc>) -> String {
        let shape = match self {
            Self::Day | Self::First => "%Y-%m-%d",
            Self::Week => "%G-W%V",
            Self::Month => "%Y-%m",
        };
        now.format(shape).to_string()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Counted {
    pub told_at: Option<i64>,
    pub day: Option<String>,
    pub week: Option<String>,
    pub month: Option<String>,
    pub first: Option<String>,
    pub version: Option<String>,
}

impl Counted {
    pub fn owes(&self, now: DateTime<Utc>) -> Vec<Mark> {
        let since = self.told_at.map(|told| now.timestamp() - told);
        let had_time = since.is_some_and(|since| !(0..TIME_TO_SWITCH_IT_OFF).contains(&since));
        if !had_time || !self.lacks(Mark::Day, now) {
            return Vec::new();
        }
        let marks = Mark::ALL.into_iter();
        marks.filter(|mark| self.lacks(*mark, now)).collect()
    }

    pub fn owes_the_version(&self, tag: &str, now: DateTime<Utc>) -> bool {
        let since = self.told_at.map(|told| now.timestamp() - told);
        let had_time = since.is_some_and(|since| !(0..TIME_TO_SWITCH_IT_OFF).contains(&since));
        had_time && self.version.as_deref() != Some(tag)
    }

    pub fn note(&mut self, mark: Mark, now: DateTime<Utc>) {
        let stamp = Some(mark.stamp(now));
        match mark {
            Mark::Day => self.day = stamp,
            Mark::Week => self.week = stamp,
            Mark::Month => self.month = stamp,
            Mark::First => self.first = stamp,
        }
    }

    pub fn note_the_version(&mut self, tag: String) {
        self.version = Some(tag);
    }

    fn lacks(&self, mark: Mark, now: DateTime<Utc>) -> bool {
        let is_kept = |kept: &Option<String>| kept.as_ref() == Some(&mark.stamp(now));
        match mark {
            Mark::Day => !is_kept(&self.day),
            Mark::Week => !is_kept(&self.week),
            Mark::Month => !is_kept(&self.month),
            Mark::First => self.first.is_none(),
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;

    use super::*;

    fn at(text: &str) -> DateTime<Utc> {
        text.parse().unwrap()
    }

    fn told_at(now: DateTime<Utc>) -> Counted {
        Counted {
            told_at: Some(now.timestamp()),
            ..Counted::default()
        }
    }

    #[test]
    fn nobody_is_counted_before_it_was_said_and_ten_minutes_after() {
        let now = at("2026-12-26T09:00:00Z");
        assert!(Counted::default().owes(now).is_empty());
        let counted = told_at(now);
        assert!(counted.owes(now + TimeDelta::minutes(9)).is_empty());
        assert_eq!(counted.owes(now + TimeDelta::minutes(10)), Mark::ALL);
    }

    #[test]
    fn a_year_of_use_is_each_day_each_week_and_each_month_once() {
        let first = at("2027-01-01T00:00:00Z");
        let mut counted = told_at(first - TimeDelta::days(1));
        let mut added = Vec::new();
        for hour in 0..365 * 24 {
            let now = first + TimeDelta::hours(hour);
            for mark in counted.owes(now) {
                counted.note(mark, now);
                added.push(mark);
            }
        }
        let count = |mark| added.iter().filter(|added| **added == mark).count();
        assert_eq!(Mark::ALL.map(count), [365, 53, 12, 1]);
    }

    #[test]
    fn what_did_not_come_through_is_owed_again_the_next_day() {
        let now = at("2026-12-26T09:00:00Z");
        let mut counted = told_at(now - TimeDelta::days(1));
        counted.note(Mark::Day, now);
        assert!(counted.owes(now + TimeDelta::hours(14)).is_empty());
        assert_eq!(counted.owes(now + TimeDelta::hours(15)), Mark::ALL);
    }

    #[test]
    fn a_week_begins_on_monday_and_goes_over_the_new_year() {
        let thursday = at("2026-12-31T12:00:00Z");
        let mut counted = told_at(thursday - TimeDelta::days(1));
        for mark in Mark::ALL {
            counted.note(mark, thursday);
        }
        let after = |days| counted.owes(thursday + TimeDelta::days(days));
        assert_eq!(after(1), [Mark::Day, Mark::Month]);
        assert_eq!(after(3), [Mark::Day, Mark::Month]);
        assert_eq!(after(4), [Mark::Day, Mark::Week, Mark::Month]);
    }

    #[test]
    fn a_version_is_owed_once_per_tag_after_the_time_to_switch_it_off() {
        let now = at("2026-12-26T09:00:00Z");
        assert!(!Counted::default().owes_the_version("0.12.0-beta.39", now));
        let counted = told_at(now);
        assert!(!counted.owes_the_version("0.12.0-beta.39", now + TimeDelta::minutes(9)));
        assert!(counted.owes_the_version("0.12.0-beta.39", now + TimeDelta::minutes(10)));
        let mut counted = counted;
        counted.note_the_version("0.12.0-beta.39".into());
        assert!(!counted.owes_the_version("0.12.0-beta.39", now + TimeDelta::minutes(10)));
        assert!(counted.owes_the_version("0.13.0-beta.40", now + TimeDelta::minutes(10)));
    }
}
