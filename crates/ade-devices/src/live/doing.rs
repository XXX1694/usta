use std::thread;
use std::time::Duration;

use super::hand::{Act, Button, Phase, Touch};
use super::keys::{Key, Press};
use super::place::{Area, Place};
use super::whose::is_the_persons;
use super::{Live, Pace, State};
use crate::device;
use crate::error::DeviceError;

const FIELD_TAKES: Duration = Duration::from_millis(60);
const FIELD_TAKES_AT_MOST: Duration = Duration::from_millis(300);
const STROKE_STEPS: u16 = 30;
const STROKE_STEP: Duration = Duration::from_millis(10);

fn asked_by(key: device::Key) -> Act {
    match key {
        device::Key::Enter => Act::Press(Press::plain(Key::Enter)),
        device::Key::Tab => Act::Press(Press::plain(Key::Tab)),
        device::Key::Escape => Act::Press(Press::plain(Key::Escape)),
        device::Key::Backspace => Act::Press(Press::plain(Key::Backspace)),
        device::Key::Back => Act::Button(Button::Back),
        device::Key::Home => Act::Button(Button::Home),
    }
}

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

    fn put_down(&self, at: Place) -> Result<bool, DeviceError> {
        if !self.has_a_hand() {
            return Ok(false);
        }
        match self.touched(Phase::Down, at) {
            Err(error) if is_the_persons(&error) => Err(error),
            pressed => Ok(pressed.is_ok()),
        }
    }

    fn lift(&self, moved: Result<(), DeviceError>, at: Place) -> Result<Handed, DeviceError> {
        let lifted = moved.and_then(|()| self.touched(Phase::Up, at));
        if lifted.is_err() {
            let _ = self.touched(Phase::Cancel, at);
        }
        lifted.map(|()| Handed::Done)
    }

    pub fn tap_for_usta(&self, at: Place, held: Duration) -> Result<Handed, DeviceError> {
        if !self.put_down(at)? {
            return Ok(Handed::NotNow);
        }
        thread::sleep(held);
        self.lift(Ok(()), at)
    }

    pub fn tap_a_field_for_usta(&self, area: Area, held: Duration) -> Result<Handed, DeviceError> {
        let mut attention = self.attend();
        attention.before_the_act();
        let handed = self.tap_for_usta(area.center(), held)?;
        if handed == Handed::Done {
            attention.until_it_reacts(FIELD_TAKES, FIELD_TAKES_AT_MOST);
        }
        Ok(handed)
    }

    pub fn until_a_field_takes<T>(
        &self,
        tap: impl FnOnce() -> Result<T, DeviceError>,
    ) -> Result<T, DeviceError> {
        let mut attention = self.attend();
        attention.before_the_act();
        let tapped = tap()?;
        if attention.sees() {
            attention.until_it_reacts(FIELD_TAKES, FIELD_TAKES_AT_MOST);
        }
        Ok(tapped)
    }

    pub fn key_for_usta(&self, key: device::Key) -> Result<Handed, DeviceError> {
        let act = asked_by(key);
        let grip = self.view.reins.feed.source().grip;
        let has_it = match &act {
            Act::Button(button) => grip.buttons.contains(button),
            _ => grip.types,
        };
        if !self.has_a_hand() || !has_it {
            return Ok(Handed::NotNow);
        }
        self.carried(act).map(|()| Handed::Done)
    }

    pub fn swipe_for_usta(&self, from: Place, to: Place) -> Result<Handed, DeviceError> {
        if !self.put_down(from)? {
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

    pub fn types_for_usta_now(&self) -> bool {
        self.has_a_hand() && self.view.reins.feed.source().grip.types
    }

    pub fn type_for_usta(&self, text: &str) -> Result<Handed, DeviceError> {
        if !self.types_for_usta_now() {
            return Ok(Handed::NotNow);
        }
        self.carried(Act::Text(text.to_owned()))
            .map(|()| Handed::Done)
            .map_err(|error| error.without(text))
    }
}
