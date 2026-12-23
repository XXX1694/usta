use ade_core::Picture;
use chrono::{DateTime, TimeDelta, Utc};

use super::eye::Eye;

const TICKS: [i64; 10] = [5, 10, 30, 60, 120, 300, 600, 1_800, 3_600, 7_200];
const MOST_TICKS: i64 = 5;
const LEAST_SPAN: i64 = 10;

#[derive(Clone, Copy)]
pub(super) struct Scale {
    began: DateTime<Utc>,
    pub(super) whole: TimeDelta,
}

impl Scale {
    pub(super) fn of(picture: &Picture, eye: &Eye<'_>) -> Self {
        let ends = eye
            .ends
            .unwrap_or_else(|| picture.ended().unwrap_or(eye.at));
        Self {
            began: picture.began,
            whole: (ends - picture.began).max(TimeDelta::seconds(LEAST_SPAN)),
        }
    }

    pub(super) fn share(&self, at: DateTime<Utc>) -> f32 {
        let part = (at - self.began).num_milliseconds() as f32;
        (part / self.whole.num_milliseconds() as f32).clamp(0.0, 1.0)
    }

    fn step(&self) -> i64 {
        let seconds = self.whole.num_seconds();
        let fits = |step: &&i64| seconds / **step <= MOST_TICKS;
        TICKS.iter().find(fits).copied().unwrap_or(seconds.max(1))
    }

    pub(super) fn ticks(&self) -> impl Iterator<Item = TimeDelta> + use<> {
        let (step, seconds) = (self.step(), self.whole.num_seconds());
        (0..=seconds / step).map(move |at| TimeDelta::seconds(at * step))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_axis_has_few_round_marks_however_long_the_work_was() {
        let began = Utc::now();
        for (seconds, step) in [(10, 5), (45, 10), (146, 30), (600, 120), (9_000, 1_800)] {
            let scale = Scale {
                began,
                whole: TimeDelta::seconds(seconds),
            };
            assert_eq!(scale.step(), step, "{seconds} s");
            assert!(scale.ticks().count() <= 7);
        }
    }

    #[test]
    fn a_moment_has_its_place_between_the_edges() {
        let began = Utc::now();
        let scale = Scale {
            began,
            whole: TimeDelta::seconds(100),
        };
        assert_eq!(scale.share(began + TimeDelta::seconds(25)), 0.25);
        assert_eq!(scale.share(began - TimeDelta::seconds(5)), 0.0);
        assert_eq!(scale.share(began + TimeDelta::seconds(500)), 1.0);
    }
}
