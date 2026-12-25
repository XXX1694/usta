use ade_words as say;
use gpui_kit::component::kbd::Kbd;
use gpui_kit::{App, KeyBinding, KeyBindingContextPredicate, Keystroke};

const OF_MACOS: [&str; 24] = [
    "cmd-q",
    "cmd-h",
    "cmd-alt-h",
    "cmd-m",
    "cmd-w",
    "cmd-tab",
    "cmd-shift-tab",
    "cmd-space",
    "cmd-alt-space",
    "cmd-ctrl-space",
    "cmd-c",
    "cmd-v",
    "cmd-x",
    "cmd-z",
    "cmd-shift-z",
    "cmd-a",
    "cmd-`",
    "cmd-shift-`",
    "cmd-ctrl-q",
    "cmd-ctrl-f",
    "cmd-alt-escape",
    "cmd-shift-3",
    "cmd-shift-4",
    "cmd-shift-5",
];
const SHIFTED: [(&str, &str); 21] = [
    ("`", "~"),
    ("1", "!"),
    ("2", "@"),
    ("3", "#"),
    ("4", "$"),
    ("5", "%"),
    ("6", "^"),
    ("7", "&"),
    ("8", "*"),
    ("9", "("),
    ("0", ")"),
    ("-", "_"),
    ("=", "+"),
    ("[", "{"),
    ("]", "}"),
    ("\\", "|"),
    (";", ":"),
    ("'", "\""),
    (",", "<"),
    (".", ">"),
    ("/", "?"),
];
const NOT_FOR_A_TERMINAL: [&str; 3] = ["tab", "`", "~"];
const EDITS_TEXT: [&str; 10] = [
    "left",
    "right",
    "up",
    "down",
    "home",
    "end",
    "backspace",
    "delete",
    "[",
    "]",
];
const NAMED: [&str; 16] = [
    "space",
    "tab",
    "enter",
    "backspace",
    "escape",
    "up",
    "down",
    "left",
    "right",
    "pageup",
    "pagedown",
    "home",
    "end",
    "delete",
    "insert",
    "clear",
];
const FIELD: &str = "Input";
const SENDS: &str = "enter";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Bare,
    OfMacOs,
    OfTerminal,
    OfFields,
    OfUsta,
}

impl Refusal {
    pub fn said(self, key: &Keystroke) -> String {
        let key = shown(key);
        match self {
            Self::Bare => say::keys::add_a_held_key().to_owned(),
            Self::OfMacOs => say::keys::macos_keeps(key),
            Self::OfTerminal => say::keys::terminal_needs(key),
            Self::OfFields => say::keys::fields_need(key),
            Self::OfUsta => say::keys::usta_keeps(key),
        }
    }
}

pub fn shown(key: &Keystroke) -> String {
    Kbd::format(key)
}

pub fn typed(key: &Keystroke) -> Keystroke {
    let mut typed = Keystroke {
        key_char: None,
        ..key.clone()
    };
    let sign = SHIFTED.iter().find(|(plain, _)| *plain == typed.key);
    if let Some((_, sign)) = sign.filter(|_| typed.modifiers.shift) {
        typed.modifiers.shift = false;
        typed.key = (*sign).to_owned();
    }
    typed
}

pub fn same(one: &Keystroke, other: &Keystroke) -> bool {
    typed(one) == typed(other)
}

pub fn is_a_key(key: &Keystroke) -> bool {
    let name = &*key.key;
    let numbered = name.strip_prefix('f').map(str::parse::<u8>);
    name.chars().count() == 1 || NAMED.contains(&name) || matches!(numbered, Some(Ok(1..=20)))
}

pub fn has(keys: &[Keystroke], key: &Keystroke) -> bool {
    keys.iter().any(|held| same(held, key))
}

pub fn only_key(binding: &KeyBinding) -> Option<Keystroke> {
    let [key] = binding.keystrokes() else {
        return None;
    };
    Some(Keystroke {
        modifiers: *key.modifiers(),
        key: key.key().to_owned(),
        key_char: None,
    })
}

fn is_for_a_field(binding: &KeyBinding) -> bool {
    let place = binding.predicate();
    place.is_some_and(
        |place| matches!(&*place, KeyBindingContextPredicate::Identifier(name) if name == FIELD),
    )
}

pub fn keys_of_fields(cx: &App) -> Vec<Keystroke> {
    let keymap = cx.key_bindings();
    let keymap = keymap.borrow();
    let of_fields = keymap.bindings().filter(|binding| is_for_a_field(binding));
    of_fields
        .filter_map(only_key)
        .filter(|key| EDITS_TEXT.contains(&&*key.key))
        .collect()
}

fn is_of_macos(key: &Keystroke) -> bool {
    let mut kept = OF_MACOS
        .iter()
        .filter_map(|kept| Keystroke::parse(kept).ok());
    kept.any(|kept| same(&kept, key))
}

fn is_of_a_terminal(key: &Keystroke) -> bool {
    let held = key.modifiers;
    if held.platform {
        return false;
    }
    if held.control {
        let is_digit = key.key.len() == 1 && key.key.chars().all(|sign| sign.is_ascii_digit());
        return !is_digit && !NOT_FOR_A_TERMINAL.contains(&&*key.key);
    }
    key.key.chars().count() == 1 || key.key == "space"
}

pub fn refusal(key: &Keystroke, of_fields: &[Keystroke]) -> Option<Refusal> {
    let held = key.modifiers;
    if !(held.platform || held.control || held.alt) {
        return Some(Refusal::Bare);
    }
    let kept = [
        (is_of_macos(key), Refusal::OfMacOs),
        (has(of_fields, key), Refusal::OfFields),
        (is_of_a_terminal(key), Refusal::OfTerminal),
        (key.key == SENDS, Refusal::OfUsta),
    ];
    kept.into_iter()
        .find_map(|(is_kept, refusal)| is_kept.then_some(refusal))
}
