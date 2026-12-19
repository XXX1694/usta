use super::InputModes;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mods {
    pub shift: bool,
    pub alt: bool,
    pub ctrl: bool,
    pub cmd: bool,
}

impl Mods {
    pub const NONE: Mods = Mods {
        shift: false,
        alt: false,
        ctrl: false,
        cmd: false,
    };

    pub fn any(self) -> bool {
        self.shift || self.alt || self.ctrl
    }

    fn only_alt(self) -> bool {
        self.alt && !self.shift && !self.ctrl
    }

    fn parameter(self) -> u8 {
        1 + u8::from(self.shift) + 2 * u8::from(self.alt) + 4 * u8::from(self.ctrl)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Enter,
    Tab,
    Backspace,
    Escape,
    Space,
    Insert,
    Delete,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    Function(u8),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyPress {
    pub key: Key,
    pub mods: Mods,
    pub text: Option<String>,
}

impl KeyPress {
    pub fn new(key: Key, mods: Mods) -> Self {
        Self {
            key,
            mods,
            text: None,
        }
    }

    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }
}

pub fn encode_key(press: &KeyPress, modes: InputModes) -> Option<Vec<u8>> {
    let mods = press.mods;
    if mods.cmd {
        return None;
    }
    match press.key {
        Key::Char(character) => encode_char(character, press.text.as_deref(), mods),
        Key::Enter if mods.shift || mods.alt => Some(b"\x1b\r".to_vec()),
        Key::Enter => Some(b"\r".to_vec()),
        Key::Tab if mods.shift => Some(b"\x1b[Z".to_vec()),
        Key::Tab => Some(b"\t".to_vec()),
        Key::Backspace if mods.alt => Some(b"\x1b\x7f".to_vec()),
        Key::Backspace if mods.ctrl => Some(b"\x08".to_vec()),
        Key::Backspace => Some(b"\x7f".to_vec()),
        Key::Escape => Some(b"\x1b".to_vec()),
        Key::Space if mods.ctrl => Some(with_meta(mods.alt, &[0])),
        Key::Space => Some(with_meta(mods.alt, b" ")),
        Key::Left if mods.only_alt() => Some(b"\x1bb".to_vec()),
        Key::Right if mods.only_alt() => Some(b"\x1bf".to_vec()),
        Key::Up => Some(cursor_key(b'A', mods, modes)),
        Key::Down => Some(cursor_key(b'B', mods, modes)),
        Key::Right => Some(cursor_key(b'C', mods, modes)),
        Key::Left => Some(cursor_key(b'D', mods, modes)),
        Key::Home => Some(cursor_key(b'H', mods, modes)),
        Key::End => Some(cursor_key(b'F', mods, modes)),
        Key::Insert => Some(tilde_key(2, mods)),
        Key::Delete => Some(tilde_key(3, mods)),
        Key::PageUp => Some(tilde_key(5, mods)),
        Key::PageDown => Some(tilde_key(6, mods)),
        Key::Function(number) => function_key(number, mods),
    }
}

fn encode_char(character: char, text: Option<&str>, mods: Mods) -> Option<Vec<u8>> {
    if mods.ctrl {
        let control = control_code(character)?;
        return Some(with_meta(mods.alt, &[control]));
    }
    if mods.alt {
        let base = if mods.shift {
            character.to_uppercase().next().unwrap_or(character)
        } else {
            character
        };
        let mut encoded = [0; 4];
        return Some(with_meta(true, base.encode_utf8(&mut encoded).as_bytes()));
    }
    match text {
        Some(text) if !text.is_empty() => Some(text.as_bytes().to_vec()),
        _ => {
            let mut encoded = [0; 4];
            Some(character.encode_utf8(&mut encoded).as_bytes().to_vec())
        }
    }
}

fn control_code(character: char) -> Option<u8> {
    let lower = character.to_ascii_lowercase();
    match lower {
        'a'..='z' => u8::try_from(lower).ok().map(|code| code - b'a' + 1),
        '@' | '2' | ' ' => Some(0),
        '[' | '3' => Some(0x1b),
        '\\' | '4' => Some(0x1c),
        ']' | '5' => Some(0x1d),
        '^' | '6' => Some(0x1e),
        '_' | '-' | '/' | '7' => Some(0x1f),
        '?' | '8' => Some(0x7f),
        _ => None,
    }
}

fn with_meta(meta: bool, bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len() + 1);
    if meta {
        out.push(0x1b);
    }
    out.extend_from_slice(bytes);
    out
}

fn cursor_key(letter: u8, mods: Mods, modes: InputModes) -> Vec<u8> {
    if mods.any() {
        return format!("\x1b[1;{}{}", mods.parameter(), char::from(letter)).into_bytes();
    }
    let introducer = if modes.app_cursor { b'O' } else { b'[' };
    vec![0x1b, introducer, letter]
}

fn tilde_key(code: u8, mods: Mods) -> Vec<u8> {
    if mods.any() {
        return format!("\x1b[{code};{}~", mods.parameter()).into_bytes();
    }
    format!("\x1b[{code}~").into_bytes()
}

fn function_key(number: u8, mods: Mods) -> Option<Vec<u8>> {
    match number {
        1..=4 => {
            let letter = char::from(b'P' + number - 1);
            if mods.any() {
                Some(format!("\x1b[1;{}{letter}", mods.parameter()).into_bytes())
            } else {
                Some(format!("\x1bO{letter}").into_bytes())
            }
        }
        5 => Some(tilde_key(15, mods)),
        6..=10 => Some(tilde_key(number + 11, mods)),
        11 | 12 => Some(tilde_key(number + 12, mods)),
        _ => None,
    }
}
