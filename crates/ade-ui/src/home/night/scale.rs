use ade_core::Stretch;
use chrono::{DateTime, TimeDelta, Utc};

use crate::tokens::night;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Part {
    pub(super) from: f32,
    pub(super) to: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Scale {
    pub(super) from: DateTime<Utc>,
    pub(super) to: DateTime<Utc>,
    pub(super) ends_now: bool,
    pub(super) limits: Vec<(DateTime<Utc>, DateTime<Utc>)>,
}

pub(super) fn end(returned_at: DateTime<Utc>, now: DateTime<Utc>) -> (DateTime<Utc>, bool) {
    let is_still_now = now - returned_at <= TimeDelta::minutes(night::STILL_NOW);
    match is_still_now {
        true => (now, true),
        false => (returned_at, false),
    }
}

fn limits_in<'a>(runs: impl Iterator<Item = &'a [Stretch]>) -> Vec<(DateTime<Utc>, DateTime<Utc>)> {
    let waits = runs.flat_map(|runs| {
        let pairs = runs.windows(2).filter(|pair| pair[1].is_after_a_limit);
        pairs.map(|pair| (pair[0].ended_at, pair[1].began_at))
    });
    let mut waits: Vec<_> = waits.filter(|(from, to)| from < to).collect();
    waits.sort_unstable();
    let mut joined: Vec<(DateTime<Utc>, DateTime<Utc>)> = Vec::new();
    for (from, to) in waits {
        match joined.last_mut().filter(|last| from <= last.1) {
            Some(last) => last.1 = last.1.max(to),
            None => joined.push((from, to)),
        }
    }
    joined
}

impl Scale {
    pub(super) fn of(runs: &[&[Stretch]], (to, ends_now): (DateTime<Utc>, bool)) -> Option<Self> {
        let begins = runs.iter().filter_map(|runs| runs.first());
        let from = begins.map(|run| run.began_at).min()?;
        let is_long = to - from >= TimeDelta::minutes(night::LEAST_MINUTES);
        is_long.then(|| Self {
            from,
            to,
            ends_now,
            limits: limits_in(runs.iter().copied()),
        })
    }

    pub(super) fn share(&self, at: DateTime<Utc>) -> f32 {
        let whole = (self.to - self.from).num_seconds() as f32;
        let passed = (at - self.from).num_seconds() as f32;
        (passed / whole).clamp(0., 1.)
    }

    pub(super) fn at(&self, share: f32) -> DateTime<Utc> {
        let passed = (self.to - self.from).num_seconds() as f32 * share.clamp(0., 1.);
        self.from + TimeDelta::seconds(passed as i64)
    }

    pub(super) fn part(&self, from: DateTime<Utc>, to: DateTime<Utc>) -> Part {
        Part {
            from: self.share(from),
            to: self.share(to),
        }
    }

    pub(super) fn limits(&self) -> Vec<Part> {
        let limits = self.limits.iter();
        limits.map(|(from, to)| self.part(*from, *to)).collect()
    }

    pub(super) fn longest_limit(&self) -> Option<(DateTime<Utc>, DateTime<Utc>)> {
        let limits = self.limits.iter().copied();
        limits.max_by_key(|(from, to)| *to - *from)
    }
}

#[cfg(test)]
mod tests {
    use ade_core::time;

    use super::*;

    fn run(from: i64, to: i64, is_after_a_limit: bool, start: DateTime<Utc>) -> Stretch {
        Stretch {
            began_at: start + TimeDelta::minutes(from),
            ended_at: start + TimeDelta::minutes(to),
            is_after_a_limit,
        }
    }

    #[test]
    fn the_night_is_one_scale_from_the_first_task_to_now() {
        let start = time::now();
        let at = |minutes| start + TimeDelta::minutes(minutes);
        let long = [run(10, 20, false, start), run(60, 90, true, start)];
        let other = [run(0, 25, false, start), run(55, 70, true, start)];
        let mended = [run(70, 72, false, start), run(80, 85, false, start)];
        let runs = [&long[..], &other[..], &mended[..]];
        let scale = Scale::of(&runs, (at(100), true)).unwrap();
        assert_eq!((scale.from, scale.to), (at(0), at(100)));
        assert_eq!(scale.share(at(50)), 0.5);
        assert_eq!(scale.share(at(300)), 1.);
        assert_eq!((scale.at(0.5), scale.at(7.)), (at(50), at(100)));
        assert_eq!(scale.limits, [(at(20), at(60))], "one wait, told once");
        assert_eq!(scale.longest_limit(), Some((at(20), at(60))));
        assert_eq!(scale.part(at(10), at(20)), Part { from: 0.1, to: 0.2 });
        assert_eq!(Scale::of(&[], (at(100), true)), None);
        assert_eq!(Scale::of(&runs, (at(5), true)), None, "too short to draw");
    }

    #[test]
    fn an_hour_after_the_return_the_scale_stops_growing() {
        let back = time::now();
        let soon = back + TimeDelta::minutes(20);
        assert_eq!(end(back, soon), (soon, true));
        let late = back + TimeDelta::hours(5);
        assert_eq!(end(back, late), (back, false));
    }
}
