use gpui_kit::component::input::{RangeDecoration, RangeDecorationCollection, Rope, RopeExt as _};
use gpui_kit::{App, Context};

use super::Document;
use crate::editor::opens::line;
use crate::fill;
use crate::syntax::{Lang, Lexer, Token};

const PAIRS: [(char, char); 3] = [('(', ')'), ('[', ']'), ('{', '}')];
const MAY_HIDE: [char; 6] = ['"', '\'', '`', '/', '#', '-'];
const MOST_ROWS: usize = 1_000;
const LONGEST: usize = 20_000;

#[derive(Debug, Default)]
pub(super) struct Pair {
    seen: Option<(Option<usize>, usize)>,
    lights: Option<RangeDecorationCollection>,
}

fn brackets(lang: Lang, line: &str, pair: (char, char)) -> Vec<(usize, char)> {
    if line.len() > LONGEST {
        return Vec::new();
    }
    let is_one = |letter: char| letter == pair.0 || letter == pair.1;
    let mut found: Vec<(usize, char)> = line
        .char_indices()
        .filter(|(_, letter)| is_one(*letter))
        .collect();
    if !found.is_empty() && line.contains(MAY_HIDE) {
        let spans = Lexer::new(lang).line(line);
        let is_said = |at: usize| {
            let mut around = spans.iter().filter(|(span, _)| span.contains(&at));
            around.any(|(_, token)| matches!(token, Token::String | Token::Comment))
        };
        found.retain(|(at, _)| !is_said(*at));
    }
    found
}

fn other_end(
    text: &Rope,
    lang: Lang,
    pair: (char, char),
    from: usize,
    goes_ahead: bool,
) -> Option<usize> {
    let first = text.offset_to_point(from).row;
    let count = match goes_ahead {
        true => text.lines_len().saturating_sub(first),
        false => first + 1,
    };
    let mut depth = 0_usize;
    for step in 0..count.min(MOST_ROWS) {
        let row = if goes_ahead {
            first + step
        } else {
            first - step
        };
        let start = text.line_start_offset(row);
        let mut found = brackets(lang, &line(text, row), pair);
        if !goes_ahead {
            found.reverse();
        }
        for (at, letter) in found {
            let at = start + at;
            if (goes_ahead && at < from) || (!goes_ahead && at > from) {
                continue;
            }
            if (letter == pair.0) == goes_ahead {
                depth += 1;
                continue;
            }
            depth = depth.checked_sub(1)?;
            if depth == 0 {
                return Some(at);
            }
        }
    }
    None
}

fn pair_at(text: &Rope, lang: Lang, cursor: usize) -> Option<[usize; 2]> {
    let row = text.offset_to_point(cursor).row;
    let (start, line) = (text.line_start_offset(row), line(text, row));
    let at = cursor.checked_sub(start)?;
    let next = line.get(at..)?.chars().next().map(|letter| (at, letter));
    let before = line.get(..at)?.char_indices().next_back();
    let mut sides = [next, before].into_iter().flatten();
    sides.find_map(|(at, letter)| {
        let mut pairs = PAIRS.into_iter();
        let pair = pairs.find(|(open, close)| [*open, *close].contains(&letter))?;
        let is_code = brackets(lang, &line, pair).contains(&(at, letter));
        let other = other_end(text, lang, pair, start + at, letter == pair.0);
        other.filter(|_| is_code).map(|other| [start + at, other])
    })
}

impl Document {
    pub(super) fn pairs_up_again(&mut self, cx: &mut Context<Self>) {
        self.pair.seen = None;
        self.pairs_up(cx);
    }

    pub(super) fn pairs_up(&mut self, cx: &mut Context<Self>) {
        let Some(field) = self.field().cloned() else {
            return;
        };
        let state = field.read(cx);
        let cursor = match state.selections().as_slice() {
            [(place, _)] if place.is_empty() => Some(place.start),
            _ => None,
        };
        let seen = Some((cursor, state.text().len()));
        if self.pair.seen == seen {
            return;
        }
        self.pair.seen = seen;
        let lang = Lang::of_path(&self.path.to_string_lossy());
        let found = lang.zip(cursor);
        let found = found.and_then(|(lang, cursor)| pair_at(state.text(), lang, cursor));
        if found.is_none() && self.pair.lights.is_none() {
            return;
        }
        let lights = self.pair.lights.get_or_insert_with(|| {
            field.update(cx, |field, cx| {
                field.create_range_decorations_collection(Vec::new(), cx)
            })
        });
        let ink = fill::idle(cx);
        let framed = found.into_iter().flatten();
        let framed = framed.map(|at| RangeDecoration::new(at..at + 1).with_color(ink));
        lights.set(framed.collect(), cx);
    }

    pub fn paired(&self, cx: &App) -> Vec<usize> {
        let lights = self.pair.lights.as_ref();
        let framed = lights.map(|lights| lights.get_ranges(cx));
        let framed = framed.into_iter().flatten();
        framed.map(|place| place.start).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bracket_finds_its_other_end_outside_of_words_and_remarks() {
        const TEXT: &str = "fn a(b: u8) {\n    // )\n    c(\")\", [1, (2)]);\n}\n";
        let text = Rope::from_str(TEXT);
        let at = |cursor: usize| pair_at(&text, Lang::Rust, cursor);
        let place = |words: &str| TEXT.find(words).unwrap();
        let (open, close) = (place("(b"), place(") {"));
        assert_eq!(at(open), Some([open, close]));
        assert_eq!(at(close + 1), Some([close, open]), "it stands before");
        let (open, close) = (place("(\")"), place(");\n}"));
        assert_eq!(at(open), Some([open, close]));
        assert_eq!(at(close + 1), Some([close, open]));
        let (open, close) = (place("{\n"), place("}\n"));
        assert_eq!(at(open), Some([open, close]));
        assert_eq!(at(close), Some([close, open]));
        assert_eq!(at(place(")\n    c")), None, "a remark");
        assert_eq!(at(place(")\", ")), None, "words");
        assert_eq!(at(0), None);
        assert_eq!(at(TEXT.len()), None);
        assert_eq!(pair_at(&Rope::from_str("(("), Lang::Rust, 0), None);
    }
}
