use std::time::{Duration, Instant};

use ade_devices::live::Place;

use crate::tokens::cursor::time;

const WIDE: f32 = 0.5;
const FARTHEST: f32 = 0.8;
const BEND: f32 = 0.07;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Leg {
    from: Place,
    to: Place,
    begins: Instant,
    lasts: Duration,
    slides: bool,
}

#[derive(Clone, Debug)]
pub(super) struct Journey {
    rests: Place,
    legs: Vec<Leg>,
}

fn smooth(share: f32) -> f32 {
    let share = share.clamp(0., 1.);
    share * share * (3. - 2. * share)
}

fn length(from: Place, to: Place) -> f32 {
    ((to.x - from.x) * WIDE).hypot(to.y - from.y)
}

fn travel(from: Place, to: Place) -> Duration {
    let far = (length(from, to) / FARTHEST).min(1.);
    time::NEAR + (time::FAR - time::NEAR).mul_f32(far)
}

impl Leg {
    fn ends(&self) -> Instant {
        self.begins + self.lasts
    }

    fn at(&self, now: Instant) -> Place {
        let passed = now.saturating_duration_since(self.begins).as_secs_f32();
        let share = smooth(passed / self.lasts.as_secs_f32().max(f32::EPSILON));
        let (across, down) = (self.to.x - self.from.x, self.to.y - self.from.y);
        let bend = if self.slides {
            0.
        } else {
            BEND * (share * std::f32::consts::PI).sin()
        };
        Place::new(
            self.from.x + across * share + down * bend,
            self.from.y + down * share - across * bend * WIDE,
        )
    }
}

impl Journey {
    pub(super) fn resting(at: Place) -> Self {
        Self {
            rests: at,
            legs: Vec::new(),
        }
    }

    pub(super) fn at(&self, now: Instant) -> Place {
        self.legs
            .iter()
            .find(|leg| now < leg.ends())
            .map_or(self.rests, |leg| leg.at(now))
    }

    pub(super) fn ends(&self) -> Place {
        self.rests
    }

    pub(super) fn arrives(&self) -> Option<Instant> {
        self.legs.last().map(Leg::ends)
    }

    pub(super) fn slide(&self) -> Option<Instant> {
        self.legs
            .iter()
            .find(|leg| leg.slides)
            .map(|leg| leg.begins)
    }

    pub(super) fn is_moving(&self, now: Instant) -> bool {
        self.arrives().is_some_and(|arrives| now < arrives)
    }

    pub(super) fn go(&mut self, now: Instant, to: Place, calm: bool) {
        let is_on_its_way = self.rests == to && self.legs.last().is_some_and(|leg| !leg.slides);
        if !calm && is_on_its_way && self.is_moving(now) {
            return;
        }
        let from = self.at(now);
        *self = Self::resting(to);
        if !calm && from != to {
            self.legs.push(Leg {
                from,
                to,
                begins: now,
                lasts: travel(from, to),
                slides: false,
            });
        }
    }

    pub(super) fn go_on(&mut self, now: Instant, to: Place, calm: bool) {
        let from = std::mem::replace(&mut self.rests, to);
        if calm || from == to {
            return;
        }
        let begins = self.arrives().map_or(now, |arrives| arrives.max(now)) + time::DWELL;
        self.legs.push(Leg {
            from,
            to,
            begins,
            lasts: travel(from, to).min(time::AHEAD),
            slides: false,
        });
    }

    pub(super) fn swipe(&mut self, now: Instant, from: Place, to: Place, calm: bool) {
        self.go(now, from, calm);
        self.rests = to;
        if !calm {
            self.legs.push(Leg {
                from,
                to,
                begins: self.arrives().unwrap_or(now),
                lasts: time::SLIDE,
                slides: true,
            });
        }
    }

    pub(super) fn hurry(&mut self, now: Instant) {
        let here = self.at(now);
        let left: Vec<Leg> = self.legs.drain(..).filter(|leg| now < leg.ends()).collect();
        let mut begins = now;
        for (at, leg) in left.into_iter().enumerate() {
            let from = if at == 0 { here } else { leg.from };
            let lasts = (leg.ends() - begins.max(leg.begins)).min(time::HURRY);
            self.legs.push(Leg {
                from,
                begins,
                lasts,
                ..leg
            });
            begins += lasts;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: Duration = Duration::from_millis(1);
    const HERE: Place = Place { x: 0.8, y: 0.9 };
    const THERE: Place = Place { x: 0.5, y: 0.3 };

    fn near(one: Place, other: Place) -> bool {
        (one.x - other.x).abs() < 1e-3 && (one.y - other.y).abs() < 1e-3
    }

    #[test]
    fn the_path_begins_where_the_cursor_is_and_has_no_jumps() {
        let start = Instant::now();
        let mut journey = Journey::resting(HERE);
        journey.go(start, THERE, false);
        let mut before = HERE;
        let mut steps = Vec::new();
        for frame in 0..40 {
            let now = start + MS * 16 * frame;
            if frame == 6 {
                journey.go(now, Place::new(0.2, 0.7), false);
            }
            let at = journey.at(now);
            steps.push(length(before, at));
            before = at;
        }
        assert!(near(before, Place::new(0.2, 0.7)));
        let longest = steps.iter().copied().fold(0., f32::max);
        assert!(longest < 0.12, "a jump of {longest}");
        assert!(steps[1] < longest / 2., "it starts gently");
    }

    #[test]
    fn a_near_place_is_reached_sooner_and_never_later_than_the_answer_allows() {
        let start = Instant::now();
        let mut journey = Journey::resting(HERE);
        journey.go(start, Place::new(0.8, 0.85), false);
        let near_by = journey.arrives().map(|at| at - start);
        journey.go(start, Place::new(0.1, 0.05), false);
        let far = journey.arrives().map(|at| at - start);
        assert!(near_by < far && far <= Some(time::FAR));
        let answered = start + MS * 40;
        journey.hurry(answered);
        assert!(journey.arrives() <= Some(answered + time::HURRY));
        assert!(near(
            journey.at(answered + time::HURRY),
            Place::new(0.1, 0.05)
        ));
    }

    #[test]
    fn on_its_way_to_the_next_place_it_first_finishes_the_one_it_is_at() {
        let start = Instant::now();
        let next = Place::new(0.5, 0.6);
        let mut journey = Journey::resting(HERE);
        journey.go(start, THERE, false);
        journey.hurry(start + MS * 40);
        journey.go_on(start + MS * 41, next, false);
        let pressed = start + MS * 40 + time::HURRY;
        assert!(near(journey.at(pressed + time::DWELL / 2), THERE));
        let there = pressed + MS + time::DWELL + time::FAR;
        assert!(near(journey.at(there), next));
        let mut still = Journey::resting(HERE);
        still.go_on(start, THERE, true);
        assert!(
            near(still.at(start), THERE),
            "without motion it is simply there"
        );
    }

    #[test]
    fn a_swipe_goes_to_its_start_first_and_keeps_its_way_when_hurried() {
        let start = Instant::now();
        let (from, to) = (Place::new(0.5, 0.8), Place::new(0.5, 0.2));
        let mut journey = Journey::resting(HERE);
        journey.swipe(start, from, to, false);
        let slides = journey.slide().unwrap_or(start);
        assert!(near(journey.at(slides), from));
        assert!((journey.at(slides + time::SLIDE / 2).x - 0.5).abs() < 1e-3);
        journey.hurry(start + MS * 10);
        let slides = journey.slide().unwrap_or(start);
        assert!(near(journey.at(slides), from));
        let ends = journey.arrives().unwrap_or(start);
        assert!(ends <= start + MS * 10 + time::HURRY * 2);
        assert!(near(journey.at(ends), to));
    }

    #[test]
    fn under_reduced_motion_nothing_travels() {
        let start = Instant::now();
        let mut journey = Journey::resting(HERE);
        journey.go(start, THERE, true);
        assert!(near(journey.at(start), THERE) && !journey.is_moving(start));
        journey.swipe(start, HERE, THERE, true);
        assert!(near(journey.at(start), THERE) && !journey.is_moving(start));
    }
}
