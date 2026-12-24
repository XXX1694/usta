use std::collections::VecDeque;
use std::time::Instant;

use ade_devices::live::Place;

use super::marks::Mark;
use super::pace::{Next, share};
use crate::tokens::cursor::{size, time};

#[derive(Clone, Debug, Default)]
pub(super) struct Steps {
    places: VecDeque<(Place, Instant)>,
    begun: Option<Instant>,
    quick: bool,
}

impl Steps {
    pub(super) fn begin(&mut self, now: Instant) {
        let last = self.begun.replace(now);
        self.quick = last.is_some_and(|last| now.duration_since(last) < time::QUICK);
        if !self.quick {
            self.places.clear();
        }
    }

    pub(super) fn are_quick(&self) -> bool {
        self.quick
    }

    pub(super) fn press(&mut self, at: Place, when: Instant) {
        let again = self.places.back_mut().filter(|(place, _)| *place == at);
        if let Some((_, pressed)) = again {
            *pressed = when;
            return;
        }
        if self.places.len() > size::STEPS.len() {
            self.places.pop_front();
        }
        self.places.push_back((at, when));
    }

    pub(super) fn marks(&self, now: Instant, calm: bool, next: &mut Next) -> Vec<(Mark, f32)> {
        let Some((_, last)) = self.places.back().filter(|_| self.places.len() > 1) else {
            return Vec::new();
        };
        let goes = *last + time::STEPS;
        *next = next.change(now, goes, false);
        let left = if calm {
            f32::from(now < goes)
        } else {
            *next = next.change(now, goes + time::FADE, now >= goes);
            1. - share(now, goes, time::FADE)
        };
        if left <= 0. {
            return Vec::new();
        }
        let pairs = self.places.iter().zip(self.places.iter().skip(1)).rev();
        pairs
            .zip(size::STEPS)
            .map(|(((at, _), (to, _)), faint)| (Mark::Step { at: *at, to: *to }, faint * left))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    const MS: Duration = Duration::from_millis(1);

    fn place(number: u8) -> Place {
        Place::new(0.1 * f32::from(number), 0.5)
    }

    fn walked(from: Instant, count: u8, every: Duration) -> (Steps, Instant) {
        let mut steps = Steps::default();
        let mut now = from;
        for number in 0..count {
            now = from + every * u32::from(number);
            steps.begin(now);
            steps.press(place(number), now);
        }
        (steps, now)
    }

    #[test]
    fn the_last_three_places_stay_as_a_trail_that_grows_fainter_and_goes() {
        let (steps, now) = walked(Instant::now(), 7, MS * 200);
        assert!(steps.are_quick());
        let mut next = Next::Never;
        let marks = steps.marks(now, false, &mut next);
        let shown: Vec<(Mark, f32)> = (0..3_u8)
            .map(|back| {
                let step = Mark::Step {
                    at: place(5 - back),
                    to: place(6 - back),
                };
                (step, size::STEPS[usize::from(back)])
            })
            .collect();
        assert_eq!(marks, shown);
        assert_eq!(next, Next::At(now + time::STEPS));
        let gone = now + time::STEPS + time::FADE;
        assert!(steps.marks(gone, false, &mut Next::Never).is_empty());
    }

    #[test]
    fn single_presses_leave_no_trail_and_the_same_place_is_no_step() {
        let (steps, now) = walked(Instant::now(), 4, Duration::from_secs(3));
        assert!(!steps.are_quick());
        assert!(steps.marks(now, false, &mut Next::Never).is_empty());
        let mut same = Steps::default();
        for number in 0..4 {
            let now = now + MS * 100 * number;
            same.begin(now);
            same.press(place(1), now);
        }
        assert!(same.marks(now, false, &mut Next::Never).is_empty());
    }
}
