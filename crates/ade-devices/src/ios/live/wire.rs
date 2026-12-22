use std::io::{self, Read, Write};

use crate::live::{Button, Pace, Phase, Place, Touch};

const HEAD: usize = 16;
const RECORD: usize = 24;
const LONGEST_REASON: usize = 4096;

const FRAME: u32 = 1;
const SURFACE: u32 = 2;
const GONE: u32 = 3;
const TURNED: u32 = 4;
const STATE: u32 = 5;
const UNFIT: u32 = 6;
const BROKEN: u32 = 7;

const ONE_FINGER: u32 = 1;
const TWO_FINGERS: u32 = 5;
const KEY_DOWN: u32 = 9;
const KEY_UP: u32 = 10;
const BUTTON: u32 = 11;
const TURN: u32 = 12;
const PACE: u32 = 13;

const PHASES: [Phase; 4] = [Phase::Down, Phase::Move, Phase::Up, Phase::Cancel];
const BUTTONS: [Button; 2] = [Button::Home, Button::Lock];
const PACES: [Pace; 3] = [Pace::Full, Pace::Low, Pace::Paused];

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Told {
    Frame { number: u32, at: u64 },
    Surface,
    Gone,
    Turned(u32),
    State(u32),
    Unfit(String),
    Broken(String),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Asked {
    Touch(Touch),
    Key { usage: u32, down: bool },
    Button(Button),
    Turn(u32),
    Pace(Pace),
}

impl Told {
    pub(super) fn write(&self, out: &mut impl Write) -> io::Result<()> {
        let (kind, value, at, reason) = match self {
            Told::Frame { number, at } => (FRAME, *number, *at, ""),
            Told::Surface => (SURFACE, 0, 0, ""),
            Told::Gone => (GONE, 0, 0, ""),
            Told::Turned(way) => (TURNED, *way, 0, ""),
            Told::State(state) => (STATE, *state, 0, ""),
            Told::Unfit(reason) => (UNFIT, 0, 0, shortened(reason)),
            Told::Broken(reason) => (BROKEN, 0, 0, shortened(reason)),
        };
        let value = if reason.is_empty() {
            value
        } else {
            reason.len() as u32
        };
        let mut bytes = Vec::with_capacity(HEAD + reason.len());
        bytes.extend(kind.to_le_bytes());
        bytes.extend(value.to_le_bytes());
        bytes.extend(at.to_le_bytes());
        bytes.extend(reason.as_bytes());
        out.write_all(&bytes)?;
        out.flush()
    }

    pub(super) fn read(from: &mut impl Read) -> io::Result<Self> {
        let mut head = [0; HEAD];
        from.read_exact(&mut head)?;
        let [a, b, c, d, e, f, g, h, at @ ..] = head;
        let kind = u32::from_le_bytes([a, b, c, d]);
        let value = u32::from_le_bytes([e, f, g, h]);
        Ok(match kind {
            FRAME => Told::Frame {
                number: value,
                at: u64::from_le_bytes(at),
            },
            SURFACE => Told::Surface,
            GONE => Told::Gone,
            TURNED => Told::Turned(value),
            STATE => Told::State(value),
            UNFIT => Told::Unfit(reason(from, value)?),
            BROKEN => Told::Broken(reason(from, value)?),
            other => return Err(strange(format!("no message has the number {other}"))),
        })
    }
}

impl Asked {
    pub(super) fn bytes(self) -> [u8; RECORD] {
        let (kind, code, first, second) = match self {
            Asked::Touch(touch) => (
                match touch.second {
                    Some(_) => TWO_FINGERS,
                    None => ONE_FINGER,
                },
                number_of(&PHASES, touch.phase),
                touch.first,
                touch.second.unwrap_or_default(),
            ),
            Asked::Key { usage, down } => {
                let kind = if down { KEY_DOWN } else { KEY_UP };
                (kind, usage, Place::default(), Place::default())
            }
            Asked::Button(button) => plain(BUTTON, number_of(&BUTTONS, button)),
            Asked::Turn(way) => plain(TURN, way),
            Asked::Pace(pace) => plain(PACE, number_of(&PACES, pace)),
        };
        let words = [
            kind.to_le_bytes(),
            code.to_le_bytes(),
            first.x.to_le_bytes(),
            first.y.to_le_bytes(),
            second.x.to_le_bytes(),
            second.y.to_le_bytes(),
        ];
        let mut bytes = [0; RECORD];
        for (slot, word) in bytes.as_chunks_mut::<4>().0.iter_mut().zip(words) {
            *slot = word;
        }
        bytes
    }

    pub(super) fn read(from: &mut impl Read) -> io::Result<Option<Self>> {
        let mut bytes = [0; RECORD];
        from.read_exact(&mut bytes)?;
        let mut words = [[0; 4]; RECORD / 4];
        words.copy_from_slice(bytes.as_chunks::<4>().0);
        let [kind, code, x, y, second_x, second_y] = words;
        let (kind, code) = (u32::from_le_bytes(kind), u32::from_le_bytes(code));
        let first = Place::new(f32::from_le_bytes(x), f32::from_le_bytes(y));
        let second = Place::new(f32::from_le_bytes(second_x), f32::from_le_bytes(second_y));
        Ok(match kind {
            ONE_FINGER => at(&PHASES, code).map(|phase| Asked::Touch(Touch::one(phase, first))),
            TWO_FINGERS => {
                at(&PHASES, code).map(|phase| Asked::Touch(Touch::two(phase, first, second)))
            }
            KEY_DOWN | KEY_UP => Some(Asked::Key {
                usage: code,
                down: kind == KEY_DOWN,
            }),
            BUTTON => at(&BUTTONS, code).map(Asked::Button),
            TURN => Some(Asked::Turn(code)),
            PACE => at(&PACES, code).map(Asked::Pace),
            _ => None,
        })
    }
}

fn plain(kind: u32, code: u32) -> (u32, u32, Place, Place) {
    (kind, code, Place::default(), Place::default())
}

fn number_of<T: PartialEq>(known: &[T], wanted: T) -> u32 {
    known
        .iter()
        .position(|one| *one == wanted)
        .map_or(u32::MAX, |at| at as u32)
}

fn at<T: Copy>(known: &[T], number: u32) -> Option<T> {
    known.get(number as usize).copied()
}

fn shortened(reason: &str) -> &str {
    if reason.is_empty() {
        return "no reason given";
    }
    let mut end = reason.len().min(LONGEST_REASON);
    while !reason.is_char_boundary(end) {
        end -= 1;
    }
    &reason[..end]
}

fn reason(from: &mut impl Read, length: u32) -> io::Result<String> {
    let length = length as usize;
    if length > LONGEST_REASON {
        return Err(strange(format!("a reason of {length} bytes")));
    }
    let mut bytes = vec![0; length];
    from.read_exact(&mut bytes)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn strange(what: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_the_helper_tells_arrives_as_it_was() -> io::Result<()> {
        let told = [
            Told::Frame {
                number: 7,
                at: u64::MAX - 1,
            },
            Told::Surface,
            Told::Gone,
            Told::Turned(4),
            Told::State(3),
            Told::Unfit("this Xcode has no SimScreen — совсем".to_owned()),
            Told::Broken("no reason given".to_owned()),
        ];
        let mut bytes = Vec::new();
        for one in &told {
            one.write(&mut bytes)?;
        }
        let mut from = bytes.as_slice();
        for one in &told {
            assert_eq!(&Told::read(&mut from)?, one);
        }
        let end = Told::read(&mut from).map_err(|error| error.kind());
        assert_eq!(end, Err(io::ErrorKind::UnexpectedEof));
        Ok(())
    }

    #[test]
    fn everything_the_helper_is_asked_arrives_as_it_was() -> io::Result<()> {
        let (first, second) = (Place::new(0.25, 0.75), Place::new(0.5, 1.0));
        let mut asked = vec![
            Asked::Key {
                usage: 227,
                down: true,
            },
            Asked::Key {
                usage: 227,
                down: false,
            },
            Asked::Turn(3),
        ];
        asked.extend(PHASES.map(|phase| Asked::Touch(Touch::one(phase, first))));
        asked.extend(PHASES.map(|phase| Asked::Touch(Touch::two(phase, first, second))));
        asked.extend(BUTTONS.map(Asked::Button));
        asked.extend(PACES.map(Asked::Pace));
        for one in asked {
            assert_eq!(Asked::read(&mut one.bytes().as_slice())?, Some(one));
        }
        Ok(())
    }

    #[test]
    fn what_nobody_knows_is_skipped_or_refused() -> io::Result<()> {
        assert_eq!(Asked::read(&mut [255; RECORD].as_slice())?, None);
        let nowhere = Asked::Button(Button::Recents).bytes();
        assert_eq!(Asked::read(&mut nowhere.as_slice())?, None);
        assert!(Told::read(&mut [255; HEAD].as_slice()).is_err());
        let mut long = [0; HEAD];
        long[0] = UNFIT as u8;
        long[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(Told::read(&mut long.as_slice()).is_err());
        let mut bytes = Vec::new();
        Told::Broken("ж".repeat(LONGEST_REASON)).write(&mut bytes)?;
        assert!(bytes.len() <= HEAD + LONGEST_REASON);
        assert!(Told::read(&mut bytes.as_slice()).is_ok());
        Ok(())
    }
}
