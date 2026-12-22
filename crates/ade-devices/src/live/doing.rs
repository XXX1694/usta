use std::thread;
use std::time::Duration;

use super::hand::{Act, Phase, Touch};
use super::place::Place;
use super::{Live, Pace, State};
use crate::error::DeviceError;

const PRESSED: Duration = Duration::from_millis(40);
const STROKE_STEPS: u16 = 30;
const STROKE_STEP: Duration = Duration::from_millis(10);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum Handed {
    Done,
    NotNow,
}

impl Live {
    fn has_a_hand(&self) -> bool {
        let feed = &self.view.reins.feed;
        feed.state() == State::Live
            && feed.wish().pace != Pace::Paused
            && feed.source().grip.fingers > 0
    }

    fn carried(&self, act: Act) -> Result<(), DeviceError> {
        self.hand().carry_for_usta(act)
    }

    fn touched(&self, phase: Phase, at: Place) -> Result<(), DeviceError> {
        self.carried(Act::Touch(Touch::one(phase, at)))
    }

    fn put_down(&self, at: Place) -> bool {
        self.has_a_hand() && self.touched(Phase::Down, at).is_ok()
    }

    fn lift(&self, moved: Result<(), DeviceError>, at: Place) -> Result<Handed, DeviceError> {
        let lifted = moved.and_then(|()| self.touched(Phase::Up, at));
        if lifted.is_err() {
            let _ = self.touched(Phase::Cancel, at);
        }
        lifted.map(|()| Handed::Done)
    }

    pub fn tap_for_usta(&self, at: Place) -> Result<Handed, DeviceError> {
        if !self.put_down(at) {
            return Ok(Handed::NotNow);
        }
        thread::sleep(PRESSED);
        self.lift(Ok(()), at)
    }

    pub fn swipe_for_usta(&self, from: Place, to: Place) -> Result<Handed, DeviceError> {
        if !self.put_down(from) {
            return Ok(Handed::NotNow);
        }
        let moved = (1..=STROKE_STEPS).try_for_each(|step| {
            thread::sleep(STROKE_STEP);
            let share = f32::from(step) / f32::from(STROKE_STEPS);
            let along = |from: f32, to: f32| from + (to - from) * share;
            let at = Place::new(along(from.x, to.x), along(from.y, to.y));
            self.touched(Phase::Move, at)
        });
        self.lift(moved, to)
    }

    pub fn type_for_usta(&self, text: &str) -> Result<Handed, DeviceError> {
        if !self.has_a_hand() || !self.view.reins.feed.source().grip.types {
            return Ok(Handed::NotNow);
        }
        self.carried(Act::Text(text.to_owned()))
            .map(|()| Handed::Done)
            .map_err(|error| error.without(text))
    }
}
