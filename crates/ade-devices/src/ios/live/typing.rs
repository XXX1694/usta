use crate::live::{Key, Modifiers, Press};

use super::wire::Asked;

const CONTROL: u32 = 224;
const SHIFT: u32 = 225;
const OPTION: u32 = 226;
const COMMAND: u32 = 227;
const ENTER: u32 = 40;
const TAB: u32 = 43;
const FIRST_LETTER: u32 = 4;
const V: char = 'v';
const ROWS: [(&str, &str, u32); 4] = [
    ("1234567890", "!@#$%^&*()", 30),
    (" -=[]\\", " _+{}|", 44),
    (";'`,./", ":\"~<>?", 51),
    ("\n", "\n", ENTER),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Stroke {
    usage: u32,
    shift: bool,
}

pub(super) const PASTE: Press = Press {
    key: Key::Letter(V),
    with: Modifiers {
        command: true,
        control: false,
        option: false,
        shift: false,
    },
};

pub(super) fn typed(text: &str) -> Option<Vec<Asked>> {
    let mut asked = Vec::new();
    for letter in text.chars() {
        let stroke = stroke_of(letter)?;
        let with = Modifiers {
            shift: stroke.shift,
            ..Modifiers::default()
        };
        asked.extend(struck(stroke.usage, with));
    }
    Some(asked)
}

pub(super) fn pressed(press: Press) -> Option<Vec<Asked>> {
    let (usage, shifted) = match press.key {
        Key::Enter => (ENTER, false),
        Key::Escape => (41, false),
        Key::Backspace => (42, false),
        Key::Tab => (TAB, false),
        Key::Home => (74, false),
        Key::PageUp => (75, false),
        Key::Delete => (76, false),
        Key::End => (77, false),
        Key::PageDown => (78, false),
        Key::Right => (79, false),
        Key::Left => (80, false),
        Key::Down => (81, false),
        Key::Up => (82, false),
        Key::Letter(letter) => {
            let stroke = stroke_of(letter)?;
            (stroke.usage, stroke.shift && !letter.is_alphabetic())
        }
    };
    let with = Modifiers {
        shift: press.with.shift || shifted,
        ..press.with
    };
    Some(struck(usage, with))
}

fn struck(usage: u32, with: Modifiers) -> Vec<Asked> {
    let held: Vec<u32> = [
        (with.control, CONTROL),
        (with.option, OPTION),
        (with.shift, SHIFT),
        (with.command, COMMAND),
    ]
    .into_iter()
    .filter_map(|(is_held, usage)| is_held.then_some(usage))
    .collect();
    let down = held.iter().copied().chain([usage]);
    let up = [usage].into_iter().chain(held.iter().rev().copied());
    down.map(|usage| Asked::Key { usage, down: true })
        .chain(up.map(|usage| Asked::Key { usage, down: false }))
        .collect()
}

fn stroke_of(letter: char) -> Option<Stroke> {
    if letter == '\t' {
        return Some(Stroke {
            usage: TAB,
            shift: false,
        });
    }
    if letter.is_ascii_alphabetic() {
        let place = u32::from(letter.to_ascii_lowercase()) - u32::from('a');
        return Some(Stroke {
            usage: FIRST_LETTER + place,
            shift: letter.is_ascii_uppercase(),
        });
    }
    ROWS.iter().find_map(|(plain, shifted, first)| {
        let find = |row: &str| row.chars().position(|known| known == letter);
        let (place, shift) = match find(plain) {
            Some(place) => (place, false),
            None => (find(shifted)?, true),
        };
        Some(Stroke {
            usage: first + place as u32,
            shift,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn usages(asked: &[Asked]) -> Vec<(u32, bool)> {
        asked
            .iter()
            .filter_map(|asked| match asked {
                Asked::Key { usage, down } => Some((*usage, *down)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn latin_text_becomes_key_strokes() {
        let asked = typed("aZ").unwrap_or_default();
        assert_eq!(
            usages(&asked),
            [
                (4, true),
                (4, false),
                (225, true),
                (29, true),
                (29, false),
                (225, false)
            ]
        );
        let known = [
            ('1', 30),
            ('0', 39),
            ('\n', 40),
            ('\t', 43),
            (' ', 44),
            ('-', 45),
            ('\\', 49),
            (';', 51),
            ('/', 56),
        ];
        for (letter, usage) in known {
            let plain = Stroke {
                usage,
                shift: false,
            };
            assert_eq!(stroke_of(letter), Some(plain), "{letter:?}");
        }
        for (letter, usage) in [('!', 30), (')', 39), ('_', 45), ('|', 49), ('?', 56)] {
            let shifted = Stroke { usage, shift: true };
            assert_eq!(stroke_of(letter), Some(shifted), "{letter:?}");
        }
        assert!((' '..='~').all(|letter| stroke_of(letter).is_some()));
    }

    #[test]
    fn text_without_keys_is_left_to_the_clipboard() {
        for text in ["Привет", "naïve", "ok 🎉", "—"] {
            assert_eq!(typed(text), None, "{text}");
        }
        assert_eq!(typed(""), Some(Vec::new()));
    }

    #[test]
    fn modifiers_hold_around_the_key() {
        let paste = pressed(PASTE).unwrap_or_default();
        assert_eq!(
            usages(&paste),
            [(227, true), (25, true), (25, false), (227, false)]
        );
        let undone = Press {
            key: Key::Letter('Z'),
            with: Modifiers {
                command: true,
                shift: true,
                ..Modifiers::default()
            },
        };
        assert_eq!(pressed(undone).map(|asked| asked.len()), Some(6));
        let plain = pressed(Press::plain(Key::Letter('A'))).unwrap_or_default();
        assert_eq!(usages(&plain), [(4, true), (4, false)]);
        assert_eq!(pressed(Press::plain(Key::Letter('я'))), None);
    }
}
