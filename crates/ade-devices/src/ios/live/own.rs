use std::io::Write;
use std::sync::Arc;

use super::typing::{PASTE, pressed, typed};
use super::way::Turns;
use super::wire::Asked;
use crate::error::DeviceError;
use crate::ios::clipboard::Clipboard;
use crate::live::{Act, Pace, Phase, Side, Touch, Turn};

const TYPED_AT_MOST: usize = 200;

pub(super) type Layout = Arc<dyn Fn() -> bool + Send + Sync>;

pub(super) struct OwnHand<W> {
    pipe: W,
    turns: Turns,
    clipboard: Clipboard,
    has_latin_keys: Layout,
    keys: Option<bool>,
    during: Turn,
    held: Turn,
    seen: Turn,
    turns_over: bool,
}

impl<W: Write> OwnHand<W> {
    pub(super) fn over(
        pipe: W,
        turns: Turns,
        clipboard: Clipboard,
        has_latin_keys: Layout,
        turns_over: bool,
    ) -> Self {
        let now = turns.now();
        Self {
            pipe,
            turns,
            clipboard,
            has_latin_keys,
            keys: None,
            during: now,
            held: now,
            seen: now,
            turns_over,
        }
    }

    pub(super) fn pace(&mut self, pace: Pace) -> Result<(), DeviceError> {
        self.ask(&[Asked::Pace(pace)])
    }

    pub(super) fn carry(&mut self, act: Act) -> Result<(), DeviceError> {
        match act {
            Act::Touch(touch) => self.touch(touch),
            Act::Text(text) => self.text(&text),
            Act::Press(press) => match pressed(press) {
                Some(asked) => self.ask(&asked),
                None => Ok(()),
            },
            Act::Button(button) => self.ask(&[Asked::Button(button)]),
            Act::Turn(side) => self.turn(side),
            Act::Hover(_) | Act::Wheel(_) => Ok(()),
        }
    }

    fn touch(&mut self, touch: Touch) -> Result<(), DeviceError> {
        if touch.phase == Phase::Down {
            self.during = self.turns.now();
        }
        let native = |at| self.during.native(at);
        let touch = Touch {
            phase: touch.phase,
            first: native(touch.first),
            second: touch.second.map(native),
        };
        self.ask(&[Asked::Touch(touch)])
    }

    fn text(&mut self, text: &str) -> Result<(), DeviceError> {
        let has_keys = *self.keys.get_or_insert_with(|| (self.has_latin_keys)());
        let short = has_keys && text.chars().count() <= TYPED_AT_MOST;
        if let Some(asked) = typed(text).filter(|_| short) {
            return self.ask(&asked);
        }
        let Some(asked) = pressed(PASTE) else {
            return Ok(());
        };
        let clipboard = self.clipboard.clone();
        clipboard.paste(text, || self.ask(&asked))
    }

    fn turn(&mut self, side: Side) -> Result<(), DeviceError> {
        let seen = self.turns.now();
        if seen != self.seen {
            self.seen = seen;
            self.held = seen;
        }
        self.held = beside(self.held, side, self.turns_over);
        self.ask(&[Asked::Turn(held_as(self.held))])
    }

    fn ask(&mut self, asked: &[Asked]) -> Result<(), DeviceError> {
        let bytes: Vec<u8> = asked.iter().flat_map(|one| one.bytes()).collect();
        self.pipe.write_all(&bytes)?;
        self.pipe.flush()?;
        Ok(())
    }
}

pub(super) fn turn_of(orientation: u32) -> Option<Turn> {
    match orientation {
        1 => Some(Turn::Upright),
        2 => Some(Turn::Half),
        3 => Some(Turn::Quarter),
        4 => Some(Turn::ThreeQuarters),
        _ => None,
    }
}

fn held_as(turn: Turn) -> u32 {
    match turn {
        Turn::Upright => 1,
        Turn::Half => 2,
        Turn::ThreeQuarters => 3,
        Turn::Quarter => 4,
    }
}

fn beside(turn: Turn, side: Side, turns_over: bool) -> Turn {
    let to_the_left = |turn| match turn {
        Turn::Upright => Turn::Quarter,
        Turn::Quarter => Turn::Half,
        Turn::Half => Turn::ThreeQuarters,
        Turn::ThreeQuarters => Turn::Upright,
    };
    let steps = match side {
        Side::Left => 1,
        Side::Right => 3,
    };
    let next = (0..steps).fold(turn, |turn, _| to_the_left(turn));
    if next == Turn::Half && !turns_over {
        return (0..steps).fold(next, |turn, _| to_the_left(turn));
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::{Button, Place};
    use crate::program::Program;

    fn hand(turns: &Turns, latin: bool, turns_over: bool) -> OwnHand<Vec<u8>> {
        let clipboard = Clipboard::of(Program::at("/usr/bin/false"), "udid");
        OwnHand::over(
            Vec::new(),
            turns.clone(),
            clipboard,
            Arc::new(move || latin),
            turns_over,
        )
    }

    fn asked(hand: &OwnHand<Vec<u8>>) -> Vec<Asked> {
        let mut from = hand.pipe.as_slice();
        let mut all = Vec::new();
        while let Ok(Some(one)) = Asked::read(&mut from) {
            all.push(one);
        }
        all
    }

    fn down(x: f32, y: f32) -> Act {
        Act::Touch(Touch::one(Phase::Down, Place::new(x, y)))
    }

    #[test]
    fn places_go_back_to_the_panel_for_every_turn() -> Result<(), DeviceError> {
        let expected = [
            (Turn::Upright, Place::new(0.25, 0.125)),
            (Turn::Quarter, Place::new(0.125, 0.75)),
            (Turn::Half, Place::new(0.75, 0.875)),
            (Turn::ThreeQuarters, Place::new(0.875, 0.25)),
        ];
        for (turn, native) in expected {
            let turns = Turns::default();
            turns.set(turn);
            let mut hand = hand(&turns, true, false);
            hand.carry(down(0.25, 0.125))?;
            assert_eq!(
                asked(&hand),
                [Asked::Touch(Touch::one(Phase::Down, native))],
                "{turn:?}"
            );
        }
        Ok(())
    }

    #[test]
    fn a_touch_keeps_the_turn_it_began_with() -> Result<(), DeviceError> {
        let turns = Turns::default();
        let mut hand = hand(&turns, true, false);
        hand.carry(down(0.25, 0.125))?;
        turns.set(Turn::Quarter);
        let up = Touch::one(Phase::Up, Place::new(0.25, 0.125));
        hand.carry(Act::Touch(up))?;
        assert_eq!(asked(&hand).last(), Some(&Asked::Touch(up)));
        Ok(())
    }

    #[test]
    fn keys_buttons_and_the_pace_go_through_the_pipe() -> Result<(), DeviceError> {
        let mut hand = hand(&Turns::default(), true, false);
        hand.carry(Act::Text("a".to_owned()))?;
        hand.carry(Act::Button(Button::Lock))?;
        hand.pace(Pace::Low)?;
        assert_eq!(
            asked(&hand),
            [
                Asked::Key {
                    usage: 4,
                    down: true
                },
                Asked::Key {
                    usage: 4,
                    down: false
                },
                Asked::Button(Button::Lock),
                Asked::Pace(Pace::Low),
            ]
        );
        Ok(())
    }

    #[test]
    fn text_is_pasted_when_the_simulator_has_other_keys() {
        for (latin, text) in [(false, "abc"), (true, "Привет")] {
            let mut hand = hand(&Turns::default(), latin, false);
            assert!(hand.carry(Act::Text(text.to_owned())).is_err());
            assert_eq!(asked(&hand), [], "{text} was typed");
        }
    }

    #[test]
    fn a_phone_turns_past_upside_down_and_a_tablet_does_not() -> Result<(), DeviceError> {
        let round = |turns_over, side, steps| -> Result<Vec<Asked>, DeviceError> {
            let mut hand = hand(&Turns::default(), true, turns_over);
            for _ in 0..steps {
                hand.carry(Act::Turn(side))?;
            }
            Ok(asked(&hand))
        };
        let turns =
            |ways: &[u32]| -> Vec<Asked> { ways.iter().copied().map(Asked::Turn).collect() };
        assert_eq!(round(false, Side::Left, 3)?, turns(&[4, 3, 1]));
        assert_eq!(round(false, Side::Right, 3)?, turns(&[3, 4, 1]));
        assert_eq!(round(true, Side::Left, 4)?, turns(&[4, 2, 3, 1]));
        assert_eq!(round(true, Side::Right, 4)?, turns(&[3, 2, 4, 1]));
        Ok(())
    }

    #[test]
    fn the_numbers_of_the_simulator_and_of_the_device_differ_when_sideways() {
        assert_eq!(turn_of(3), Some(Turn::Quarter));
        assert_eq!(held_as(Turn::Quarter), 4);
        assert_eq!(turn_of(4), Some(Turn::ThreeQuarters));
        assert_eq!(held_as(Turn::ThreeQuarters), 3);
        assert_eq!(turn_of(0), None);
    }
}
