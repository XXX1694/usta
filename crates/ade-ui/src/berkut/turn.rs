use std::time::{Duration, Instant};

use ade_core::Toil;

const HOLDS: Duration = Duration::from_millis(400);
const GOES: Duration = Duration::from_millis(60);
const COMES: Duration = Duration::from_millis(120);
const FILLS: Duration = Duration::from_millis(430);
const SHUTS: Duration = Duration::from_millis(80);
const SHUT: Duration = Duration::from_millis(40);
const OPENS: Duration = Duration::from_millis(120);

fn share(part: Duration, whole: Duration) -> f32 {
    (part.as_secs_f32() / whole.as_secs_f32()).clamp(0.0, 1.0)
}

fn eased(share: f32) -> f32 {
    1.0 - (1.0 - share).powi(3)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown {
    pub toil: Toil,
    pub seen: f32,
    pub done: f32,
}

impl Shown {
    pub fn of(toil: Toil) -> Self {
        Self {
            toil,
            seen: 1.0,
            done: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Filling {
    from: f32,
    to: f32,
    since: Instant,
}

impl Filling {
    fn at(&self, now: Instant) -> f32 {
        let gone = share(now.saturating_duration_since(self.since), FILLS);
        self.from + (self.to - self.from) * eased(gone)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Turn {
    toil: Toil,
    since: Instant,
    before: Option<Shown>,
    filling: Filling,
}

impl Turn {
    pub fn new(toil: Toil, done: f32, now: Instant) -> Self {
        Self {
            toil,
            since: now,
            before: None,
            filling: Filling {
                from: done,
                to: done,
                since: now,
            },
        }
    }

    pub fn sees(&mut self, toil: Toil, done: f32, now: Instant) {
        let held = now.saturating_duration_since(self.since);
        if toil != self.toil && held >= HOLDS {
            let before = self.shown(now);
            *self = Self::new(toil, done, now);
            self.before = Some(before);
        } else if toil == self.toil && done != self.filling.to {
            self.filling = Filling {
                from: self.filling.at(now),
                to: done,
                since: now,
            };
        }
    }

    pub fn follows(&mut self, toil: Toil, done: f32, now: Instant, is_calm: bool) -> Shown {
        match is_calm {
            true => *self = Self::new(toil, done, now),
            false => self.sees(toil, done, now),
        }
        self.shown(now)
    }

    pub fn shown(&self, now: Instant) -> Shown {
        let gone = now.saturating_duration_since(self.since);
        if let Some(before) = self.before.filter(|_| gone < GOES) {
            return Shown {
                seen: before.seen * (1.0 - share(gone, GOES)),
                ..before
            };
        }
        let come = match self.before {
            Some(_) => share(gone - GOES, COMES),
            None => 1.0,
        };
        Shown {
            toil: self.toil,
            seen: come,
            done: self.filling.at(now),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Blink(Instant);

impl Blink {
    pub fn new(now: Instant) -> Self {
        Self(now)
    }

    pub fn lid(self, now: Instant) -> Option<f32> {
        let gone = now.saturating_duration_since(self.0);
        if gone >= SHUTS + SHUT + OPENS {
            return None;
        }
        let shuts = share(gone, SHUTS);
        let opens = share(gone.saturating_sub(SHUTS + SHUT), OPENS);
        Some(shuts - opens)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(start: Instant, millis: u64) -> Instant {
        start + Duration::from_millis(millis)
    }

    #[test]
    fn a_new_sign_comes_when_the_old_one_has_gone() {
        let start = Instant::now();
        let mut turn = Turn::new(Toil::Reads, 0.0, start);
        assert_eq!(turn.shown(start), Shown::of(Toil::Reads));
        let at = after(start, 500);
        turn.sees(Toil::Writes, 0.0, at);
        let leaving = turn.shown(after(at, 30));
        assert_eq!(leaving.toil, Toil::Reads);
        assert!((leaving.seen - 0.5).abs() < 0.01, "{leaving:?}");
        let coming = turn.shown(after(at, 120));
        assert_eq!(coming.toil, Toil::Writes);
        assert!((coming.seen - 0.5).abs() < 0.01, "{coming:?}");
        assert_eq!(turn.shown(after(at, 180)), Shown::of(Toil::Writes));
    }

    #[test]
    fn without_motion_the_sign_is_never_a_step_behind() {
        let start = Instant::now();
        let mut turn = Turn::new(Toil::Reads, 0.0, start);
        let at = after(start, 500);
        assert_eq!(
            turn.follows(Toil::Writes, 0.0, at, true),
            Shown::of(Toil::Writes)
        );
        let checks = turn.follows(Toil::Checks, 0.5, after(at, 10), true);
        assert_eq!((checks.toil, checks.done), (Toil::Checks, 0.5));
        let moving = turn.follows(Toil::Reads, 0.0, after(at, 600), false);
        assert_eq!(
            moving.toil,
            Toil::Checks,
            "with motion the old one goes first"
        );
    }

    #[test]
    fn short_steps_do_not_make_the_sign_flicker() {
        let start = Instant::now();
        let mut turn = Turn::new(Toil::Reads, 0.0, start);
        turn.sees(Toil::Writes, 0.0, after(start, 100));
        assert_eq!(turn.shown(after(start, 200)).toil, Toil::Reads);
        turn.sees(Toil::Reads, 0.0, after(start, 300));
        turn.sees(Toil::Writes, 0.0, after(start, 400));
        assert_eq!(turn.shown(after(start, 700)).toil, Toil::Writes);
    }

    #[test]
    fn the_head_fills_with_every_check_that_passed() {
        let start = Instant::now();
        let mut turn = Turn::new(Toil::Checks, 0.0, start);
        turn.sees(Toil::Checks, 0.5, start);
        let half_way = turn.shown(after(start, 200)).done;
        assert!(half_way > 0.2 && half_way < 0.5, "{half_way}");
        assert_eq!(turn.shown(after(start, 430)).done, 0.5);
    }

    #[test]
    fn the_eye_blinks_once_and_stays_open() {
        let start = Instant::now();
        let blink = Blink::new(start);
        assert_eq!(blink.lid(start), Some(0.0));
        assert_eq!(blink.lid(after(start, 100)), Some(1.0));
        let opening = blink.lid(after(start, 180)).unwrap();
        assert!((opening - 0.5).abs() < 0.01, "{opening}");
        assert_eq!(blink.lid(after(start, 240)), None);
    }
}
