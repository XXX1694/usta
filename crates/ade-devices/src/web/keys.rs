use serde_json::{Value, json};

use crate::device::Key;

pub(crate) struct Stroke {
    key: &'static str,
    code: u32,
    text: Option<&'static str>,
}

pub(crate) fn stroke(key: Key) -> Option<Stroke> {
    let (key, code, text) = match key {
        Key::Enter => ("Enter", 13, Some("\r")),
        Key::Tab => ("Tab", 9, None),
        Key::Escape => ("Escape", 27, None),
        Key::Backspace => ("Backspace", 8, None),
        Key::Back | Key::Home => return None,
    };
    Some(Stroke { key, code, text })
}

impl Stroke {
    pub(crate) fn down(&self) -> Value {
        let mut event = self.event(if self.text.is_some() {
            "keyDown"
        } else {
            "rawKeyDown"
        });
        if let Some(text) = self.text {
            event["text"] = Value::String(text.to_owned());
        }
        event
    }

    pub(crate) fn up(&self) -> Value {
        self.event("keyUp")
    }

    fn event(&self, kind: &str) -> Value {
        json!({
            "type": kind,
            "key": self.key,
            "code": self.key,
            "windowsVirtualKeyCode": self.code,
            "nativeVirtualKeyCode": self.code,
        })
    }
}
