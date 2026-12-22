use super::link::Link;
use super::{QUICK, input};
use crate::error::DeviceError;
use crate::live::{Key, Press};

const CONTROL: &str = "113";
const OPTION: &str = "57";
const SHIFT: &str = "59";
const PASTE: &str = "279";

#[derive(Clone, Debug)]
pub(super) enum Keys {
    Wired,
    Missing(Link),
}

impl Link {
    pub(super) fn input(&self, words: &[&str]) -> Result<(), DeviceError> {
        let args: Vec<&str> = ["input"].into_iter().chain(words.iter().copied()).collect();
        self.shell(&args, QUICK).map(drop)
    }

    pub(super) fn type_in(&self, text: &str) -> Result<(), DeviceError> {
        let script = input::typed(text)?
            .iter()
            .map(|piece| format!("input text {piece}"))
            .collect::<Vec<_>>()
            .join(" && ");
        if script.is_empty() {
            return Ok(());
        }
        self.run(&format!("{script}\n"), QUICK)
            .map_err(|error| error.without(text))
    }

    pub(super) fn paste(&self) -> Result<(), DeviceError> {
        self.input(&["keyevent", PASTE])
    }

    pub(super) fn press_key(&self, press: Press) -> Result<(), DeviceError> {
        let Some(code) = code_of(press.key) else {
            return Ok(());
        };
        let with = press.with;
        let held: Vec<&str> = [
            (with.command || with.control, CONTROL),
            (with.option, OPTION),
            (with.shift, SHIFT),
        ]
        .into_iter()
        .filter_map(|(wanted, code)| wanted.then_some(code))
        .collect();
        let way = if held.is_empty() {
            "keyevent"
        } else {
            "keycombination"
        };
        let code = code.to_string();
        let words: Vec<&str> = [way]
            .into_iter()
            .chain(held)
            .chain([code.as_str()])
            .collect();
        self.input(&words)
    }
}

fn code_of(key: Key) -> Option<u32> {
    let code = match key {
        Key::Enter => 66,
        Key::Tab => 61,
        Key::Escape => 111,
        Key::Backspace => 67,
        Key::Delete => 112,
        Key::Left => 21,
        Key::Right => 22,
        Key::Up => 19,
        Key::Down => 20,
        Key::Home => 122,
        Key::End => 123,
        Key::PageUp => 92,
        Key::PageDown => 93,
        Key::Letter(letter) => match letter.to_ascii_lowercase() {
            letter @ 'a'..='z' => 29 + u32::from(letter) - u32::from('a'),
            digit @ '0'..='9' => 7 + u32::from(digit) - u32::from('0'),
            _ => return None,
        },
    };
    Some(code)
}
