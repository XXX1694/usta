use ade_vim::Key;
use gpui_kit::{App, Keystroke};

const OF_VIM: [char; 12] = ['[', 'b', 'c', 'd', 'f', 'i', 'j', 'n', 'o', 'p', 'r', 'u'];

const OF_A_CHOICE: [&str; 6] = ["left", "right", "up", "down", "home", "end"];

const OF_A_MENU: [&str; 4] = ["up", "down", "enter", "escape"];

pub(super) fn is_for_a_menu(stroke: &Keystroke) -> bool {
    OF_A_MENU.contains(&stroke.key.as_str())
}

pub(super) fn is_for_the_window(stroke: &Keystroke, cx: &App) -> bool {
    let held = &stroke.modifiers;
    if held.shift && OF_A_CHOICE.contains(&stroke.key.as_str()) {
        return true;
    }
    let keymap = cx.key_bindings();
    let keymap = keymap.borrow();
    let mut bindings = keymap.bindings();
    held.alt && bindings.any(|binding| binding.match_keystrokes(&[stroke]).is_some())
}

pub(super) fn key_of(stroke: &Keystroke, wants_a_letter: bool) -> Option<Key> {
    let held = &stroke.modifiers;
    if held.platform || held.function {
        return None;
    }
    if held.control {
        let mut letters = stroke.key.chars();
        let letter = letters.next().filter(|_| letters.next().is_none())?;
        return OF_VIM.contains(&letter).then_some(Key::Ctrl(letter));
    }
    Some(match stroke.key.as_str() {
        "escape" => Key::Esc,
        "enter" => Key::Enter,
        "backspace" => Key::Back,
        "delete" => Key::Delete,
        "left" => Key::Left,
        "right" => Key::Right,
        "up" => Key::Up,
        "down" => Key::Down,
        "home" => Key::Home,
        "end" => Key::End,
        "tab" => Key::Ctrl('i'),
        "space" => Key::Letter(' '),
        name => {
            let typed = stroke
                .key_char
                .as_deref()
                .and_then(|typed| typed.chars().next());
            let typed = typed.filter(|typed| wants_a_letter || typed.is_ascii());
            let mut letters = name.chars();
            let named = letters.next().filter(|_| letters.next().is_none());
            let named = named.map(|letter| match held.shift {
                true => letter.to_ascii_uppercase(),
                false => letter,
            });
            Key::Letter(typed.or(named)?)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stroke(written: &'static str, typed: Option<&str>) -> Keystroke {
        let mut stroke = Keystroke::parse(written).unwrap();
        stroke.key_char = typed.map(str::to_owned);
        stroke
    }

    #[test]
    fn a_key_is_the_same_in_any_layout_and_a_letter_is_what_was_typed() {
        for (written, typed, command, letter) in [
            (
                "w",
                Some("w"),
                Some(Key::Letter('w')),
                Some(Key::Letter('w')),
            ),
            (
                "w",
                Some("\u{446}"),
                Some(Key::Letter('w')),
                Some(Key::Letter('\u{446}')),
            ),
            (
                "shift-g",
                Some("\u{41f}"),
                Some(Key::Letter('G')),
                Some(Key::Letter('\u{41f}')),
            ),
            (
                "shift-4",
                Some("$"),
                Some(Key::Letter('$')),
                Some(Key::Letter('$')),
            ),
            ("escape", None, Some(Key::Esc), Some(Key::Esc)),
            (
                "space",
                Some(" "),
                Some(Key::Letter(' ')),
                Some(Key::Letter(' ')),
            ),
            ("ctrl-r", None, Some(Key::Ctrl('r')), Some(Key::Ctrl('r'))),
            ("ctrl-g", None, None, None),
            ("cmd-s", None, None, None),
            ("f12", None, None, None),
        ] {
            let stroke = stroke(written, typed);
            assert_eq!(key_of(&stroke, false), command, "{written}");
            assert_eq!(key_of(&stroke, true), letter, "{written}");
        }
    }
}
