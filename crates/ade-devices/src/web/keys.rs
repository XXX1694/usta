use serde_json::{Value, json};

use crate::device::Key;
use crate::live::{self, Modifiers, Press};

const OPTION: u32 = 1;
const CONTROL: u32 = 2;
const COMMAND: u32 = 4;
const SHIFT: u32 = 8;

pub(crate) struct Stroke {
    key: String,
    name: String,
    code: u32,
    text: Option<String>,
    modifiers: u32,
    command: Option<&'static str>,
}

fn named(key: &str, code: u32, text: Option<&str>) -> Stroke {
    Stroke {
        key: key.to_owned(),
        name: key.to_owned(),
        code,
        text: text.map(str::to_owned),
        modifiers: 0,
        command: None,
    }
}

pub(crate) fn stroke(key: Key) -> Option<Stroke> {
    Some(match key {
        Key::Enter => named("Enter", 13, Some("\r")),
        Key::Tab => named("Tab", 9, None),
        Key::Escape => named("Escape", 27, None),
        Key::Backspace => named("Backspace", 8, None),
        Key::Back | Key::Home => return None,
    })
}

pub(crate) fn typed(letter: char) -> Stroke {
    Stroke {
        text: Some(letter.to_string()),
        ..letter_key(letter)
    }
}

pub(crate) fn pressed(press: Press) -> Stroke {
    let stroke = match press.key {
        live::Key::Enter => named("Enter", 13, Some("\r")),
        live::Key::Tab => named("Tab", 9, None),
        live::Key::Escape => named("Escape", 27, None),
        live::Key::Backspace => named("Backspace", 8, None),
        live::Key::Delete => named("Delete", 46, None),
        live::Key::Left => named("ArrowLeft", 37, None),
        live::Key::Up => named("ArrowUp", 38, None),
        live::Key::Right => named("ArrowRight", 39, None),
        live::Key::Down => named("ArrowDown", 40, None),
        live::Key::PageUp => named("PageUp", 33, None),
        live::Key::PageDown => named("PageDown", 34, None),
        live::Key::End => named("End", 35, None),
        live::Key::Home => named("Home", 36, None),
        live::Key::Letter(letter) => letter_key(letter),
    };
    Stroke {
        modifiers: bits(press.with),
        command: edits(press),
        ..stroke
    }
}

fn letter_key(letter: char) -> Stroke {
    let upper = letter.to_ascii_uppercase();
    let (name, code) = match upper {
        'A'..='Z' => (format!("Key{upper}"), upper as u32),
        '0'..='9' => (format!("Digit{upper}"), upper as u32),
        ' ' => ("Space".to_owned(), 32),
        _ => (String::new(), 0),
    };
    Stroke {
        name,
        ..named(&letter.to_string(), code, None)
    }
}

fn bits(with: Modifiers) -> u32 {
    [
        (with.option, OPTION),
        (with.control, CONTROL),
        (with.command, COMMAND),
        (with.shift, SHIFT),
    ]
    .into_iter()
    .filter_map(|(held, bit)| held.then_some(bit))
    .sum()
}

fn edits(press: Press) -> Option<&'static str> {
    if !press.with.command {
        return None;
    }
    match (press.key, press.with.shift) {
        (live::Key::Letter('a'), _) => Some("selectAll"),
        (live::Key::Letter('c'), _) => Some("copy"),
        (live::Key::Letter('x'), _) => Some("cut"),
        (live::Key::Letter('z'), false) => Some("undo"),
        (live::Key::Letter('z'), true) => Some("redo"),
        _ => None,
    }
}

impl Stroke {
    pub(crate) fn down(&self) -> Value {
        let kind = if self.text.is_some() {
            "keyDown"
        } else {
            "rawKeyDown"
        };
        let mut event = self.event(kind);
        if let Some(text) = &self.text {
            event["text"] = Value::String(text.clone());
        }
        if let Some(command) = self.command {
            event["commands"] = json!([command]);
        }
        event
    }

    pub(crate) fn up(&self) -> Value {
        self.event("keyUp")
    }

    fn event(&self, kind: &str) -> Value {
        let mut event = json!({
            "type": kind,
            "key": self.key,
            "code": self.name,
            "windowsVirtualKeyCode": self.code,
            "nativeVirtualKeyCode": self.code,
        });
        if self.modifiers != 0 {
            event["modifiers"] = json!(self.modifiers);
        }
        event
    }
}
