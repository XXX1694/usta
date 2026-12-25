use ade_core::Picture;
use chrono::{DateTime, TimeDelta, Utc};

use crate::tokens::team;

const LEAST_SPAN: i64 = 10;
const STEPS: [i64; 13] = [
    5, 10, 30, 60, 120, 300, 600, 900, 1_800, 3_600, 7_200, 21_600, 86_400,
];

#[derive(Clone, Copy)]
pub(super) struct Scale {
    began: DateTime<Utc>,
    whole: TimeDelta,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Lanes {
    pub(super) left: f32,
    pub(super) right: f32,
}

impl Lanes {
    pub(super) fn wide(self) -> f32 {
        (self.right - self.left).max(1.0)
    }

    pub(super) fn at(self, share: f32) -> f32 {
        self.left + self.wide() * share
    }
}

impl Scale {
    pub(super) fn of(picture: &Picture, now: DateTime<Utc>, ends: Option<DateTime<Utc>>) -> Self {
        let ends = ends.or(picture.ended()).unwrap_or(now);
        Self::between(picture.began, ends)
    }

    pub(super) fn between(began: DateTime<Utc>, ends: DateTime<Utc>) -> Self {
        Self {
            began,
            whole: (ends - began).max(TimeDelta::seconds(LEAST_SPAN)),
        }
    }

    pub(super) fn share(&self, at: DateTime<Utc>) -> f32 {
        let part = (at - self.began).num_milliseconds() as f32;
        (part / self.whole.num_milliseconds() as f32).clamp(0.0, 1.0)
    }

    pub(super) fn at(&self, share: f32) -> DateTime<Utc> {
        let millis = self.whole.num_milliseconds() as f32 * share.clamp(0.0, 1.0);
        self.began + TimeDelta::milliseconds(millis as i64)
    }

    pub(super) fn ticks(&self, wide: f32) -> Vec<(f32, TimeDelta)> {
        let whole = self.whole.num_milliseconds() as f32 / 1_000.0;
        let room = |step: &i64| *step as f32 / whole * wide >= team::TICK_ROOM.points();
        let Some(step) = STEPS.into_iter().find(room) else {
            return Vec::new();
        };
        let count = (whole / step as f32) as i64;
        let ticks = (1..=count).map(|at| {
            let length = TimeDelta::seconds(at * step);
            ((at * step) as f32 / whole, length)
        });
        ticks.collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_moment_has_its_place_between_the_edges_and_a_place_its_moment() {
        let began = Utc::now();
        let scale = Scale::between(began, began + TimeDelta::seconds(100));
        assert_eq!(scale.share(began + TimeDelta::seconds(25)), 0.25);
        assert_eq!(scale.share(began - TimeDelta::seconds(5)), 0.0);
        assert_eq!(scale.share(began + TimeDelta::seconds(500)), 1.0);
        assert_eq!(scale.at(0.25), began + TimeDelta::seconds(25));
        assert_eq!(scale.at(7.0), began + TimeDelta::seconds(100));
    }

    #[test]
    fn the_first_seconds_do_not_fill_the_whole_width() {
        let began = Utc::now();
        let scale = Scale::between(began, began + TimeDelta::seconds(1));
        assert!(scale.share(began + TimeDelta::seconds(1)) <= 0.1);
    }

    #[test]
    fn the_ruler_has_whole_steps_with_room_between_them() {
        let began = Utc::now();
        let ticks = |seconds: i64| {
            let scale = Scale::between(began, began + TimeDelta::seconds(seconds));
            let ticks = scale.ticks(430.0).into_iter();
            ticks.map(|(_, at)| at.num_seconds()).collect::<Vec<_>>()
        };
        assert_eq!(ticks(152), [30, 60, 90, 120, 150]);
        assert_eq!(ticks(600), [120, 240, 360, 480, 600]);
        assert_eq!(ticks(7_200).len(), 4);
        assert!(ticks(4).is_empty() || ticks(4)[0] >= 5);
    }
}
