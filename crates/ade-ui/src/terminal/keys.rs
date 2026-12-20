use ade_terminal::input::{Key, KeyPress, Mods};
use gpui_kit::Keystroke;

pub fn key_press(keystroke: &Keystroke, option_as_meta: bool) -> Option<KeyPress> {
    let held = keystroke.modifiers;
    if held.platform {
        return None;
    }
    let mods = Mods {
        shift: held.shift,
        alt: held.alt,
        ctrl: held.control,
        cmd: false,
    };
    let key = named(&keystroke.key).or_else(|| single(&keystroke.key))?;
    let sent_as_meta = mods.alt && option_as_meta;
    let typed_as_text = matches!(key, Key::Char(_) | Key::Space) && !mods.ctrl && !sent_as_meta;
    (!typed_as_text).then(|| KeyPress::new(key, mods))
}

fn named(name: &str) -> Option<Key> {
    Some(match name {
        "enter" => Key::Enter,
        "tab" => Key::Tab,
        "backspace" => Key::Backspace,
        "escape" => Key::Escape,
        "space" => Key::Space,
        "insert" => Key::Insert,
        "delete" => Key::Delete,
        "up" => Key::Up,
        "down" => Key::Down,
        "left" => Key::Left,
        "right" => Key::Right,
        "home" => Key::Home,
        "end" => Key::End,
        "pageup" => Key::PageUp,
        "pagedown" => Key::PageDown,
        other => return function(other),
    })
}

fn function(name: &str) -> Option<Key> {
    let number: u8 = name.strip_prefix('f')?.parse().ok()?;
    (1..=12).contains(&number).then_some(Key::Function(number))
}

fn single(name: &str) -> Option<Key> {
    let mut characters = name.chars();
    let first = characters.next()?;
    characters.next().is_none().then_some(Key::Char(first))
}

#[cfg(test)]
mod tests {
    use ade_terminal::input::{InputModes, encode_key};

    use super::*;

    fn bytes(keystroke: &'static str) -> Option<Vec<u8>> {
        encoded(keystroke, true)
    }

    fn encoded(keystroke: &'static str, option_as_meta: bool) -> Option<Vec<u8>> {
        let keystroke = Keystroke::parse(keystroke).ok()?;
        encode_key(
            &key_press(&keystroke, option_as_meta)?,
            InputModes::default(),
        )
    }

    #[test]
    fn keys_with_a_meaning_for_the_program_are_encoded() {
        assert_eq!(bytes("enter"), Some(b"\r".to_vec()));
        assert_eq!(bytes("shift-enter"), Some(b"\x1b\r".to_vec()));
        assert_eq!(bytes("shift-tab"), Some(b"\x1b[Z".to_vec()));
        assert_eq!(bytes("escape"), Some(b"\x1b".to_vec()));
        assert_eq!(bytes("ctrl-c"), Some(vec![3]));
        assert_eq!(bytes("ctrl-space"), Some(vec![0]));
        assert_eq!(bytes("alt-b"), Some(b"\x1bb".to_vec()));
        assert_eq!(bytes("up"), Some(b"\x1b[A".to_vec()));
        assert_eq!(bytes("f5"), Some(b"\x1b[15~".to_vec()));
        assert_eq!(bytes("pageup"), Some(b"\x1b[5~".to_vec()));
    }

    #[test]
    fn plain_typing_and_app_shortcuts_are_left_alone() {
        assert_eq!(bytes("a"), None);
        assert_eq!(bytes("shift-a"), None);
        assert_eq!(bytes("space"), None);
        assert_eq!(bytes("cmd-c"), None);
        assert_eq!(bytes("cmd-enter"), None);
        assert_eq!(bytes("f13"), None);
    }

    #[test]
    fn option_types_its_own_characters_when_it_is_not_meta() {
        assert_eq!(encoded("alt-b", true), Some(b"\x1bb".to_vec()));
        assert_eq!(encoded("alt-b", false), None);
        assert_eq!(encoded("alt-space", false), None);
        assert_eq!(encoded("alt-left", false), encoded("alt-left", true));
        assert!(encoded("alt-left", false).is_some());
        assert_eq!(encoded("ctrl-alt-b", false), encoded("ctrl-alt-b", true));
        assert!(encoded("ctrl-alt-b", false).is_some());
    }
}
