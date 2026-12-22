use std::io::Read;

use super::super::fault::Fault;
use super::super::wire::Asked;
use crate::live::{Phase, Touch};

pub(super) trait Body {
    fn act(&mut self, asked: Asked) -> Result<(), Fault>;
}

#[derive(Default)]
struct Fingers {
    down: Option<Touch>,
    keys: Vec<u32>,
}

impl Fingers {
    fn follow(&mut self, asked: Asked) -> bool {
        match asked {
            Asked::Touch(touch) => match touch.phase {
                Phase::Down => self.down = Some(touch),
                Phase::Move if self.down.is_none() => return false,
                Phase::Move => self.down = Some(touch),
                Phase::Up | Phase::Cancel => self.down = None,
            },
            Asked::Key { usage, down } => {
                self.keys.retain(|held| *held != usage);
                if down {
                    self.keys.push(usage);
                }
            }
            _ => {}
        }
        true
    }

    fn lifted(&mut self) -> Vec<Asked> {
        let touch = self.down.take().map(|touch| {
            Asked::Touch(Touch {
                phase: Phase::Cancel,
                ..touch
            })
        });
        let keys = self.keys.drain(..).rev();
        let keys = keys.map(|usage| Asked::Key { usage, down: false });
        touch.into_iter().chain(keys).collect()
    }
}

pub(super) fn listen(mut from: impl Read, body: &mut impl Body) {
    let mut fingers = Fingers::default();
    while let Ok(asked) = Asked::read(&mut from) {
        let Some(asked) = asked else {
            continue;
        };
        if fingers.follow(asked) {
            carried(body, asked);
        }
    }
    for lift in fingers.lifted() {
        carried(body, lift);
    }
}

fn carried(body: &mut impl Body, asked: Asked) {
    if let Err(fault) = body.act(asked) {
        eprintln!("usta: {fault}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::{Button, Place};

    #[derive(Default)]
    struct Notes(Vec<Asked>);

    impl Body for Notes {
        fn act(&mut self, asked: Asked) -> Result<(), Fault> {
            self.0.push(asked);
            Err(Fault::NotReady("a body that always complains".to_owned()))
        }
    }

    fn heard(asked: &[Asked]) -> Vec<Asked> {
        let bytes: Vec<u8> = asked.iter().flat_map(|one| one.bytes()).collect();
        let mut notes = Notes::default();
        listen(bytes.as_slice(), &mut notes);
        notes.0
    }

    fn one(phase: Phase, y: f32) -> Asked {
        Asked::Touch(Touch::one(phase, Place::new(0.5, y)))
    }

    #[test]
    fn the_end_of_the_pipe_lifts_the_finger_and_the_keys() {
        let command = Asked::Key {
            usage: 227,
            down: true,
        };
        let begun = [one(Phase::Down, 0.1), one(Phase::Move, 0.4), command];
        let mut expected = begun.to_vec();
        expected.push(one(Phase::Cancel, 0.4));
        expected.push(Asked::Key {
            usage: 227,
            down: false,
        });
        assert_eq!(heard(&begun), expected);
    }

    #[test]
    fn two_fingers_are_lifted_together() {
        let (first, second) = (Place::new(0.2, 0.2), Place::new(0.8, 0.8));
        let down = Asked::Touch(Touch::two(Phase::Down, first, second));
        let lift = Asked::Touch(Touch::two(Phase::Cancel, first, second));
        assert_eq!(heard(&[down]), [down, lift]);
    }

    #[test]
    fn a_finished_touch_leaves_nothing_to_lift_and_a_lost_move_goes_nowhere() {
        let whole = [one(Phase::Down, 0.1), one(Phase::Up, 0.1)];
        assert_eq!(heard(&whole), whole);
        assert_eq!(heard(&[one(Phase::Move, 0.1)]), []);
        let lost = one(Phase::Cancel, 0.3);
        assert_eq!(heard(&[lost]), [lost]);
    }

    #[test]
    fn half_a_message_is_the_end_too() {
        let mut bytes = one(Phase::Down, 0.1).bytes().to_vec();
        bytes.extend(&Asked::Button(Button::Home).bytes()[..5]);
        let mut notes = Notes::default();
        listen(bytes.as_slice(), &mut notes);
        assert_eq!(notes.0, [one(Phase::Down, 0.1), one(Phase::Cancel, 0.1)]);
    }
}
