use std::rc::Rc;
use std::time::{Duration, Instant};

use ade_core::{Picture, Reel, Team};
use chrono::{DateTime, Utc};

use super::scale::Scale;
use crate::motion::opened;
use crate::tokens::motion::OPENS;

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Line {
    from: f32,
    since: Option<Instant>,
}

impl Line {
    pub(super) fn leaves(from: f32, at: Instant) -> Self {
        Self {
            from,
            since: Some(at),
        }
    }

    pub(super) fn towards(self, to: f32, at: Instant) -> f32 {
        let passed = self.since.map(|since| at.saturating_duration_since(since));
        passed.map_or(to, |passed| self.from + (to - self.from) * opened(passed))
    }

    pub(super) fn moves(self, at: Instant) -> bool {
        let rests = self.since.map(|since| since + OPENS);
        rests.is_some_and(|rests| at < rests)
    }
}

pub(super) struct Film {
    pub(super) reel: Reel,
    pub(super) whole: Rc<Picture>,
    scale: Scale,
    stands: Duration,
    sought: Option<f32>,
    plays: Option<Instant>,
}

impl Film {
    pub(super) fn of(team: &Team, whole: Rc<Picture>) -> Self {
        let ends = whole.ended().unwrap_or(whole.at);
        Self {
            reel: Reel::of(team),
            scale: Scale::between(whole.began, ends),
            whole,
            stands: Duration::ZERO,
            sought: None,
            plays: None,
        }
    }

    pub(super) fn plays(&self) -> bool {
        self.plays.is_some()
    }

    pub(super) fn from(&self) -> Duration {
        self.stands
    }

    pub(super) fn scale(&self) -> Scale {
        self.scale
    }

    pub(super) fn at(&self, now: Instant) -> Duration {
        let passed = self
            .plays
            .map_or(Duration::ZERO, |since| now.saturating_duration_since(since));
        (self.stands + passed).min(self.reel.length())
    }

    pub(super) fn share(&self, now: Instant) -> f32 {
        self.sought.unwrap_or_else(|| {
            let at = self.reel.time_at(self.at(now));
            at.map_or(1.0, |at| self.scale.share(at))
        })
    }

    pub(super) fn story(&self, now: Instant) -> DateTime<Utc> {
        self.scale.at(self.share(now))
    }

    pub(super) fn picture(&self, now: Instant) -> Option<Rc<Picture>> {
        match self.share(now) >= 1.0 {
            true => Some(Rc::clone(&self.whole)),
            false => self.reel.picture(self.at(now)).map(Rc::new),
        }
    }

    pub(super) fn is_over(&self, now: Instant) -> bool {
        self.at(now) >= self.reel.length()
    }

    pub(super) fn play(&mut self, now: Instant) {
        if self.is_over(now) {
            self.stands = Duration::ZERO;
        }
        self.sought = None;
        self.plays = Some(now);
    }

    pub(super) fn stand(&mut self, now: Instant) {
        self.stands = self.at(now);
        self.plays = None;
    }

    pub(super) fn begin(&mut self) {
        (self.stands, self.sought, self.plays) = (Duration::ZERO, None, None);
    }

    pub(super) fn seek(&mut self, share: f32) {
        self.stands = self.reel.film_at(self.scale.at(share));
        self.sought = Some(share);
        self.plays = None;
    }

    pub(super) fn step(&mut self, forward: bool, now: Instant) -> bool {
        let at = self.at(now);
        let to = match forward {
            true => self.reel.next_stop(at),
            false => Some(self.reel.stop_before(at).unwrap_or_default()),
        };
        let Some(to) = to else {
            return false;
        };
        (self.stands, self.sought, self.plays) = (to, None, None);
        true
    }
}
