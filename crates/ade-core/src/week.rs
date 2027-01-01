use std::fmt;

use chrono::{DateTime, Datelike, Days, NaiveDate, TimeDelta, TimeZone, Utc};
use serde::{Deserialize, Serialize};

use crate::night;

pub const KEPT_WEEKS: u64 = 8;
pub const ASKS_EVERY: TimeDelta = TimeDelta::days(7);
pub const LONGEST_ANSWER: usize = 4_000;
pub const KEPT_ANSWERS: usize = 52;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Opened {
    Queue,
    Preview,
    Editor,
    Phone,
    Board,
    Voice,
    Variants,
    Changes,
    Terminal,
    Team,
    Commits,
    Files,
    Services,
    Palette,
}

impl Opened {
    pub const ALL: [Self; 14] = [
        Self::Queue,
        Self::Preview,
        Self::Editor,
        Self::Phone,
        Self::Board,
        Self::Voice,
        Self::Variants,
        Self::Changes,
        Self::Terminal,
        Self::Team,
        Self::Commits,
        Self::Files,
        Self::Services,
        Self::Palette,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Week(NaiveDate);

impl Week {
    pub fn of<Z: TimeZone>(at: DateTime<Utc>, zone: &Z) -> Self {
        Self::holding(at.with_timezone(zone).date_naive())
    }

    pub fn holding(day: NaiveDate) -> Self {
        let since_monday = u64::from(day.weekday().num_days_from_monday());
        Self(day - Days::new(since_monday))
    }

    pub fn first_day(self) -> NaiveDate {
        self.0
    }

    pub fn last_day(self) -> NaiveDate {
        self.0 + Days::new(6)
    }

    #[must_use]
    pub fn earlier(self, weeks: u64) -> Self {
        Self(self.0 - Days::new(7 * weeks))
    }

    pub fn oldest_kept(self) -> Self {
        self.earlier(KEPT_WEEKS - 1)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Times {
    pub week: Week,
    pub what: Opened,
    pub times: u32,
}

pub fn by_week(all: &[Times], this: Week) -> Vec<(Week, Vec<(Opened, u32)>)> {
    let is_kept = |week: &Week| *week >= this.oldest_kept();
    let mut weeks: Vec<Week> = all.iter().map(|one| one.week).filter(is_kept).collect();
    weeks.sort_unstable_by(|one, other| other.cmp(one));
    weeks.dedup();
    let of = |week: Week| {
        let in_it = all.iter().filter(|one| one.week == week && one.times > 0);
        let mut counted: Vec<(Opened, u32)> = in_it.map(|one| (one.what, one.times)).collect();
        counted.sort_unstable_by(|one, other| other.1.cmp(&one.1).then(one.0.cmp(&other.0)));
        (week, counted)
    };
    let told = weeks.into_iter().map(of);
    told.filter(|(_, counted)| !counted.is_empty()).collect()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Asked {
    pub began: Option<DateTime<Utc>>,
    pub last: Option<DateTime<Utc>>,
}

impl Asked {
    pub fn is_due<Z: TimeZone>(&self, now: DateTime<Utc>, zone: &Z, somebody_works: bool) -> bool {
        let is_within = |since: DateTime<Utc>| now - since < ASKS_EVERY;
        let is_at_home = self.began.is_some_and(|began| !is_within(began));
        let was_asked = self.last.is_some_and(is_within);
        is_at_home && !was_asked && !somebody_works && !night::is_deep(now, zone)
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Said(String);

impl Said {
    pub fn in_the_clear(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Said {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let letters = self.0.chars().count();
        let mut told = out.debug_map();
        told.entry(&format_args!("letters"), &letters);
        told.finish()
    }
}

impl From<String> for Said {
    fn from(words: String) -> Self {
        Self(words)
    }
}

impl From<&str> for Said {
    fn from(words: &str) -> Self {
        Self(words.to_owned())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    pub at: DateTime<Utc>,
    pub words: Said,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "what", rename_all = "snake_case")]
pub enum WeekAsk {
    Opened { week: Week, opened: Opened },
    ForgetOpened,
    Began { at: DateTime<Utc> },
    Answered { at: DateTime<Utc>, words: Said },
    PutOff { at: DateTime<Utc> },
    ForgetAnswer { at: DateTime<Utc> },
    ForgetAnswers,
}

impl WeekAsk {
    pub fn forgets(&self) -> bool {
        matches!(
            self,
            Self::ForgetOpened | Self::ForgetAnswer { .. } | Self::ForgetAnswers
        )
    }
}
