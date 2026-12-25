use std::collections::BTreeMap;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};

use crate::forwarder::{Forwarder, STALLED_SECONDS};

const A_DAY: u64 = 24 * 60 * 60;
const MOST_KEPT: usize = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unguarded {
    pub from: DateTime<Utc>,
    pub until: DateTime<Utc>,
}

impl Unguarded {
    fn between(from: u64, until: u64) -> Option<Self> {
        let at = |seconds: u64| DateTime::from_timestamp(i64::try_from(seconds).ok()?, 0);
        Some(Self {
            from: at(from)?,
            until: at(until)?,
        })
    }

    fn told_as_one(self, all: &mut Vec<Self>, apart: TimeDelta) {
        match all.last_mut() {
            Some(last) if self.from - last.until <= apart => {
                last.from = last.from.min(self.from);
                last.until = last.until.max(self.until);
            }
            _ => all.push(self),
        }
    }

    pub(crate) fn joins(self, all: &mut Vec<Self>) {
        self.told_as_one(all, TimeDelta::minutes(1));
        let spare = all.len().saturating_sub(MOST_KEPT);
        all.drain(..spare);
    }
}

#[derive(Default)]
pub(crate) struct Rests {
    until: BTreeMap<u64, u64>,
    told_up_to: u64,
}

fn now() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| since.as_secs())
}

impl Rests {
    fn learn(&mut self, line: &str, now: u64) {
        let mut said = line.split_whitespace().map(str::parse::<u64>);
        let Some(Ok(from)) = said.next() else {
            return;
        };
        if from > now || now - from > A_DAY || from <= self.told_up_to {
            return;
        }
        let longest = from + u64::from(STALLED_SECONDS);
        let answered = said.next().and_then(Result::ok);
        if let Some(answered) = answered {
            self.are_over_at(answered);
        }
        let until = answered.unwrap_or(longest).clamp(from, longest);
        let known = self.until.entry(from).or_insert(until);
        *known = until.min(*known);
    }

    fn are_over_at(&mut self, answered: u64) {
        for (_, until) in self.until.range_mut(..answered) {
            *until = answered.min(*until);
        }
    }

    fn over(&mut self, now: u64) -> Vec<Unguarded> {
        let all = std::mem::take(&mut self.until).into_iter();
        let (over, still) = all.partition(|(_, until)| *until < now);
        self.until = still;
        let over: BTreeMap<u64, u64> = over;
        self.told_up_to = over.keys().copied().fold(self.told_up_to, u64::max);
        let mut told = Vec::new();
        for (from, until) in over {
            if let Some(rest) = Unguarded::between(from, until) {
                rest.told_as_one(&mut told, TimeDelta::zero());
            }
        }
        told
    }

    pub(crate) fn look(&mut self, forwarder: &Forwarder) -> Vec<Unguarded> {
        let (now, taken) = (now(), forwarder.rested().with_extension("rested-read"));
        if fs::rename(forwarder.rested(), &taken).is_ok() {
            let told = fs::read_to_string(&taken).unwrap_or_default();
            told.lines().for_each(|line| self.learn(line, now));
            let _ = fs::remove_file(&taken);
        }
        if let Ok(mark) = fs::read_to_string(forwarder.stalled()) {
            self.learn(&mark, now);
        }
        self.over(now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(rests: &mut Rests, now: u64) -> Vec<(i64, i64)> {
        let over = rests.over(now);
        over.iter()
            .map(|rest| (rest.from.timestamp(), rest.until.timestamp()))
            .collect()
    }

    #[test]
    fn a_rest_is_told_once_it_is_over() {
        let mut rests = Rests::default();
        rests.learn("1000", 1005);
        assert_eq!(told(&mut rests, 1005), []);
        assert_eq!(told(&mut rests, 1031), [(1000, 1030)]);
        rests.learn("1000", 1032);
        assert_eq!(told(&mut rests, 1032), [], "the mark may stay for hours");
    }

    #[test]
    fn an_answer_ends_a_rest_early_and_a_late_one_does_not_make_it_longer() {
        let mut rests = Rests::default();
        rests.learn("1000", 1012);
        rests.learn("1000 1010", 1012);
        assert_eq!(told(&mut rests, 1012), [(1000, 1010)]);
        rests.learn("2000 9000", 9001);
        assert_eq!(told(&mut rests, 9001), [(2000, 2030)]);
    }

    #[test]
    fn an_answer_ends_the_rest_of_every_hook_that_gave_up_before_it() {
        let mut rests = Rests::default();
        for line in ["1000", "1001", "1001 1001", "1006", "1010", "1011"] {
            rests.learn(line, 1012);
        }
        rests.learn("1011 1013", 1013);
        rests.learn("1014", 1015);
        assert_eq!(told(&mut rests, 1015), [(1000, 1001), (1006, 1013)]);
        assert_eq!(told(&mut rests, 1045), [(1014, 1044)], "nobody answered it");
    }

    #[test]
    fn what_no_clock_says_is_not_believed() {
        let mut rests = Rests::default();
        for line in ["", "soon", "99999999999", "1", "-5"] {
            rests.learn(line, 1_000_000);
        }
        assert_eq!(told(&mut rests, 2_000_000), []);
    }

    #[test]
    fn rests_that_follow_each_other_are_one() {
        let mut all = Vec::new();
        for (from, until) in [(1000, 1030), (1040, 1070), (5000, 5030)] {
            Unguarded::between(from, until).unwrap().joins(&mut all);
        }
        let ends: Vec<i64> = all.iter().map(|rest| rest.until.timestamp()).collect();
        assert_eq!(ends, [1070, 5030]);
        for hour in 3..60 {
            let rest = Unguarded::between(hour * 3600, hour * 3600 + 30);
            rest.unwrap().joins(&mut all);
        }
        assert_eq!(all.len(), MOST_KEPT);
    }
}
