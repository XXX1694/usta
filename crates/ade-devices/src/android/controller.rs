use bytes::Bytes;

use super::grpc::{Channel, Fault, Fields, Incoming, Message, Outgoing, Value, floats_in};
use crate::live::{Button, Key, Press, Turn};

const SERVICE: &str = "android.emulation.control.EmulatorController";
const RGBA: i64 = 1;
const MAPPED: i64 = 1;
const ROTATION: i64 = 1;
const AT_ONCE: i64 = 1;
const EVDEV: i64 = 1;
const KEY_DOWN: i64 = 0;
const KEY_UP: i64 = 1;
const KEY_PRESS: i64 = 2;
const CONTROL: i64 = 29;
const SHIFT: i64 = 42;
const OPTION: i64 = 56;
const LETTER_V: i64 = 47;
const FIRM: i64 = 512;
const REPORT: i64 = 0;
const ABSOLUTE: i64 = 3;
const SLOT: i64 = 0x2f;
const TOOL: i64 = 0x37;
const FINGER: i64 = 0;
const PALM: i64 = 2;

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Told {
    pub(super) size: (u32, u32),
    pub(super) held: Turn,
    pub(super) taken_us: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Health {
    pub(super) version: String,
    pub(super) up_for_ms: u64,
}

pub(super) struct Finger {
    pub(super) id: i64,
    pub(super) at: (i32, i32),
}

#[derive(Clone)]
pub(super) struct Controller(pub(super) Channel);

impl Controller {
    pub(super) async fn health(&self) -> Result<Health, Fault> {
        let answer = self.ask("getStatus", Message::default()).await?;
        let mut health = Health::default();
        Fields(&answer).read(|field, value| {
            match (field, value) {
                (1, Value::Bytes(version)) => health.version = words(version),
                (2, Value::Number(up_for)) => health.up_for_ms = up_for,
                _ => {}
            }
            Ok(())
        })?;
        Ok(health)
    }

    pub(super) async fn pictures(&self, most: (u32, u32), handle: &str) -> Result<Incoming, Fault> {
        let shared = Message::default().number(1, MAPPED).text(2, handle);
        let wanted = Message::default()
            .number(1, RGBA)
            .number(3, most.0.into())
            .number(4, most.1.into())
            .nested(6, shared);
        self.0
            .listen(&method("streamScreenshot"), wanted.done())
            .await
    }

    pub(super) async fn hand(&self) -> Result<Outgoing, Fault> {
        self.0.speak(&method("streamInputEvent")).await
    }

    pub(super) async fn clipboard(&self) -> Result<String, Fault> {
        let answer = self.ask("getClipboard", Message::default()).await?;
        let mut text = String::new();
        Fields(&answer).read(|field, value| {
            if let (1, Value::Bytes(said)) = (field, value) {
                text = words(said);
            }
            Ok(())
        })?;
        Ok(text)
    }

    pub(super) async fn set_clipboard(&self, text: &str) -> Result<(), Fault> {
        let held = Message::default().text(1, text);
        self.ask("setClipboard", held).await.map(drop)
    }

    pub(super) async fn tilt(&self) -> Result<Vec<f32>, Fault> {
        let asked = Message::default().number(1, ROTATION);
        let answer = self.ask("getPhysicalModel", asked).await?;
        let mut angles = Vec::new();
        Fields(&answer).read(|field, value| match (field, value) {
            (3, Value::Bytes(inner)) => Fields(inner).read(|field, value| {
                if let (1, Value::Bytes(packed)) = (field, value) {
                    angles = floats_in(packed);
                }
                Ok(())
            }),
            _ => Ok(()),
        })?;
        Ok(angles)
    }

    pub(super) async fn set_tilt(&self, angles: &[f32]) -> Result<(), Fault> {
        let model = Message::default()
            .number(1, ROTATION)
            .nested(3, Message::default().floats(1, angles))
            .number(4, AT_ONCE);
        self.ask("setPhysicalModel", model).await.map(drop)
    }

    async fn ask(&self, name: &str, message: Message) -> Result<Bytes, Fault> {
        self.0.call(&method(name), message.done()).await
    }
}

fn method(name: &str) -> String {
    format!("{SERVICE}/{name}")
}

fn words(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

pub(super) fn told_in(message: &[u8]) -> Result<Told, Fault> {
    let mut told = Told::default();
    Fields(message).read(|field, value| {
        match (field, value) {
            (1, Value::Bytes(format)) => read_format(format, &mut told)?,
            (6, Value::Number(taken)) => told.taken_us = taken,
            _ => {}
        }
        Ok(())
    })?;
    Ok(told)
}

fn read_format(format: &[u8], told: &mut Told) -> Result<(), Fault> {
    let side = |pixels: u64| u32::try_from(pixels).unwrap_or_default();
    Fields(format).read(|field, value| match (field, value) {
        (2, Value::Bytes(rotation)) => Fields(rotation).read(|field, value| {
            if let (1, Value::Number(turn)) = (field, value) {
                told.held = turn_of(turn);
            }
            Ok(())
        }),
        (3, Value::Number(width)) => {
            told.size.0 = side(width);
            Ok(())
        }
        (4, Value::Number(height)) => {
            told.size.1 = side(height);
            Ok(())
        }
        _ => Ok(()),
    })
}

pub(super) fn turn_of(quarters_to_the_left: u64) -> Turn {
    match quarters_to_the_left {
        1 => Turn::ThreeQuarters,
        2 => Turn::Half,
        3 => Turn::Quarter,
        _ => Turn::Upright,
    }
}

pub(super) fn fingers_down(fingers: &[Finger]) -> Vec<u8> {
    touches(fingers, FIRM)
}

pub(super) fn fingers_up(fingers: &[Finger]) -> Vec<u8> {
    touches(fingers, 0)
}

pub(super) fn fingers_away(fingers: &[Finger]) -> Vec<Vec<u8>> {
    let slot = |finger: &Finger| raw(ABSOLUTE, SLOT, finger.id);
    let as_palms = fingers
        .iter()
        .flat_map(|finger| [slot(finger), raw(ABSOLUTE, TOOL, PALM)]);
    let as_fingers = fingers
        .iter()
        .flat_map(|finger| [slot(finger), raw(ABSOLUTE, TOOL, FINGER)]);
    as_palms
        .chain([raw(REPORT, 0, 0), fingers_up(fingers)])
        .chain(as_fingers)
        .collect()
}

fn touches(fingers: &[Finger], pressure: i64) -> Vec<u8> {
    let event = fingers.iter().fold(Message::default(), |event, finger| {
        let touch = Message::default()
            .number(1, finger.at.0.into())
            .number(2, finger.at.1.into())
            .number(3, finger.id)
            .number(4, pressure);
        event.nested(1, touch)
    });
    Message::default().nested(2, event).done()
}

pub(super) fn typed(piece: &str) -> Vec<u8> {
    let key = Message::default().text(5, piece);
    Message::default().nested(1, key).done()
}

pub(super) fn button(button: Button) -> Vec<Vec<u8>> {
    let name = match button {
        Button::Home => "GoHome",
        Button::Lock => "Power",
        Button::Back => "GoBack",
        Button::Recents => "AppSwitch",
        Button::Louder => "AudioVolumeUp",
        Button::Quieter => "AudioVolumeDown",
    };
    let key = Message::default().number(2, KEY_PRESS).text(4, name);
    vec![Message::default().nested(1, key).done()]
}

pub(super) fn paste() -> Vec<Vec<u8>> {
    chord(&[CONTROL], LETTER_V)
}

pub(super) fn pressed(press: Press) -> Option<Vec<Vec<u8>>> {
    let (code, shifted) = code_of(press.key)?;
    let with = press.with;
    let held: Vec<i64> = [
        (with.command || with.control, CONTROL),
        (with.option, OPTION),
        (with.shift || shifted, SHIFT),
    ]
    .into_iter()
    .filter_map(|(wanted, code)| wanted.then_some(code))
    .collect();
    Some(chord(&held, code))
}

fn chord(held: &[i64], code: i64) -> Vec<Vec<u8>> {
    let down = held.iter().map(|held| key(KEY_DOWN, *held));
    let up = held.iter().rev().map(|held| key(KEY_UP, *held));
    down.chain([key(KEY_PRESS, code)]).chain(up).collect()
}

fn key(kind: i64, code: i64) -> Vec<u8> {
    let key = Message::default()
        .number(1, EVDEV)
        .number(2, kind)
        .number(3, code);
    Message::default().nested(1, key).done()
}

fn raw(kind: i64, code: i64, value: i64) -> Vec<u8> {
    let event = Message::default()
        .number(1, kind)
        .number(2, code)
        .number(3, value);
    Message::default().nested(4, event).done()
}

fn code_of(key: Key) -> Option<(i64, bool)> {
    let plain = |code| Some((code, false));
    match key {
        Key::Enter => plain(28),
        Key::Tab => plain(15),
        Key::Escape => plain(1),
        Key::Backspace => plain(14),
        Key::Delete => plain(111),
        Key::Left => plain(105),
        Key::Right => plain(106),
        Key::Up => plain(103),
        Key::Down => plain(108),
        Key::Home => plain(102),
        Key::End => plain(107),
        Key::PageUp => plain(104),
        Key::PageDown => plain(109),
        Key::Letter(letter) => letter_code(letter),
    }
}

const ROWS: [(&str, &str, i64); 4] = [
    ("1234567890-=", "!@#$%^&*()_+", 2),
    ("qwertyuiop[]", "QWERTYUIOP{}", 16),
    ("asdfghjkl;'`", "ASDFGHJKL:\"~", 30),
    ("\\zxcvbnm,./", "|ZXCVBNM<>?", 43),
];

fn letter_code(letter: char) -> Option<(i64, bool)> {
    if letter == ' ' {
        return Some((57, false));
    }
    ROWS.iter().find_map(|(plain, shifted, first)| {
        let at = |row: &str| row.chars().position(|known| known == letter);
        let found = at(plain)
            .map(|at| (at, false))
            .or_else(|| at(shifted).map(|at| (at, true)));
        found.map(|(at, shifted)| (first + at as i64, shifted))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::Modifiers;

    #[test]
    fn letters_sit_where_a_keyboard_has_them() {
        let code = |letter| code_of(Key::Letter(letter));
        assert_eq!(code('a'), Some((30, false)));
        assert_eq!(code('V'), Some((47, true)));
        assert_eq!(code('0'), Some((11, false)));
        assert_eq!(code('?'), Some((53, true)));
        assert_eq!(code('`'), Some((41, false)));
        assert_eq!(code('я'), None);
    }

    #[test]
    fn modifiers_are_held_around_the_key_and_let_go_after_it() {
        let copy = Press {
            key: Key::Letter('c'),
            with: Modifiers {
                command: true,
                shift: true,
                ..Modifiers::default()
            },
        };
        let events = [
            key(KEY_DOWN, CONTROL),
            key(KEY_DOWN, SHIFT),
            key(KEY_PRESS, 46),
            key(KEY_UP, SHIFT),
            key(KEY_UP, CONTROL),
        ];
        assert_eq!(pressed(copy), Some(events.to_vec()));
    }

    #[test]
    fn a_picture_says_its_size_its_turn_and_when_it_was_taken() -> Result<(), Fault> {
        let format = Message::default()
            .number(1, RGBA)
            .nested(2, Message::default().number(1, 1))
            .number(3, 2856)
            .number(4, 1280);
        let message = Message::default().nested(1, format).number(6, 77).done();
        let told = told_in(&message)?;
        assert_eq!(told.size, (2856, 1280));
        assert_eq!(told.held, Turn::ThreeQuarters);
        assert_eq!(told.taken_us, 77);
        Ok(())
    }
}
