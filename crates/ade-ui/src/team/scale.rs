use ade_core::Picture;
use chrono::{DateTime, TimeDelta, Utc};

use super::eye::Eye;

const LEAST_SPAN: i64 = 10;

#[derive(Clone, Copy)]
pub(super) struct Scale {
    began: DateTime<Utc>,
    whole: TimeDelta,
}

impl Scale {
    pub(super) fn of(picture: &Picture, eye: &Eye<'_>) -> Self {
        let ends = eye
            .ends
            .unwrap_or_else(|| picture.ended().unwrap_or(eye.at));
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
}
