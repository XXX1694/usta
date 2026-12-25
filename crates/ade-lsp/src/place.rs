use std::ops::Range;

use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
    pub line: usize,
    pub wide: usize,
}

pub struct Lines<'a> {
    text: &'a str,
    starts: Vec<usize>,
}

impl Position {
    pub(crate) fn told(self) -> Value {
        json!({ "line": self.line, "character": self.wide })
    }

    pub(crate) fn heard(value: &Value) -> Option<Self> {
        let number = |name: &str| usize::try_from(value.get(name)?.as_u64()?).ok();
        Some(Self {
            line: number("line")?,
            wide: number("character")?,
        })
    }
}

pub(crate) fn heard_range(value: &Value) -> Option<Range<Position>> {
    let start = Position::heard(value.get("start")?)?;
    let end = Position::heard(value.get("end")?)?;
    Some(start..end.max(start))
}

impl<'a> Lines<'a> {
    pub fn of(text: &'a str) -> Self {
        let after = text.match_indices('\n').map(|(at, _)| at + 1);
        Self {
            text,
            starts: std::iter::once(0).chain(after).collect(),
        }
    }

    pub fn position(&self, offset: usize) -> Position {
        let offset = self.text.floor_char_boundary(offset);
        let line = self.starts.partition_point(|start| *start <= offset) - 1;
        let before = &self.text[self.starts[line]..offset];
        Position {
            line,
            wide: before.encode_utf16().count(),
        }
    }

    pub fn offset(&self, position: Position) -> usize {
        let Some(start) = self.starts.get(position.line).copied() else {
            return self.text.len();
        };
        let end = self.starts.get(position.line + 1);
        let end = end.map_or(self.text.len(), |next| next - 1);
        let line = self.text[start..end].trim_end_matches('\r');
        let mut wide = 0;
        for (at, letter) in line.char_indices() {
            if wide >= position.wide {
                return start + at;
            }
            wide += letter.len_utf16();
        }
        start + line.len()
    }

    pub fn range(&self, range: &Range<Position>) -> Range<usize> {
        self.offset(range.start)..self.offset(range.end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_is_the_same_there_and_back_with_wide_letters_before_it() {
        let text = "let a = \"\u{1f389}\"; b\n\u{446}\u{435}\u{43d}\u{430} = 2;\r\nlast";
        let lines = Lines::of(text);
        let at = |line: usize, wide: usize| Position { line, wide };
        for (word, position) in [
            ("b\n", at(0, 14)),
            ("\u{446}", at(1, 0)),
            ("= 2", at(1, 5)),
            ("last", at(2, 0)),
        ] {
            let offset = text.find(word).unwrap();
            assert_eq!(lines.position(offset), position, "{word:?}");
            assert_eq!(lines.offset(position), offset, "{word:?}");
        }
        assert_eq!(lines.offset(at(1, 90)), text.find("\r\n").unwrap());
        assert_eq!(lines.offset(at(9, 0)), text.len());
        let inside_of_the_letter = at(0, 10);
        assert!(text.is_char_boundary(lines.offset(inside_of_the_letter)));
        assert_eq!(lines.position(usize::MAX), at(2, 4));
        assert_eq!(Lines::of("").position(0), at(0, 0));
    }
}
