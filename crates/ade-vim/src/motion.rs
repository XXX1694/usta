use std::ops::Range;

use crate::key::Key;
use crate::text::Text;
use crate::words::{word, word_back, word_end, word_end_back};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reach {
    Before,
    Onto,
    Lines,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Move {
    pub(crate) to: usize,
    pub(crate) reach: Reach,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Column {
    At(usize),
    Last,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Sought {
    pub(crate) letter: char,
    pub(crate) is_back: bool,
    pub(crate) stops_before: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Motion {
    Left,
    Right,
    Up,
    Down,
    Word { is_big: bool },
    WordBack { is_big: bool },
    WordEnd { is_big: bool },
    WordEndBack { is_big: bool },
    LineStart,
    FirstLetter,
    LineEnd,
    LastLetter,
    FirstOfLinesBelow,
    FirstOfLinesAbove,
    ToTheTop,
    ToTheBottom,
    Pair,
    ParagraphAhead,
    ParagraphBack,
    Find(Sought),
}

pub(crate) struct Asked {
    pub(crate) at: usize,
    pub(crate) count: Option<usize>,
    pub(crate) column: Column,
    pub(crate) is_for_an_operator: bool,
    pub(crate) is_over_a_choice: bool,
}

const PAIRS: [(char, char); 3] = [('(', ')'), ('[', ']'), ('{', '}')];

impl Motion {
    pub(crate) fn of(key: Key) -> Option<Self> {
        Some(match key {
            Key::Letter('h') | Key::Left | Key::Back => Motion::Left,
            Key::Letter('l' | ' ') | Key::Right => Motion::Right,
            Key::Letter('j') | Key::Down | Key::Ctrl('n' | 'j') => Motion::Down,
            Key::Letter('k') | Key::Up | Key::Ctrl('p') => Motion::Up,
            Key::Letter('w') => Motion::Word { is_big: false },
            Key::Letter('W') => Motion::Word { is_big: true },
            Key::Letter('b') => Motion::WordBack { is_big: false },
            Key::Letter('B') => Motion::WordBack { is_big: true },
            Key::Letter('e') => Motion::WordEnd { is_big: false },
            Key::Letter('E') => Motion::WordEnd { is_big: true },
            Key::Letter('0') | Key::Home => Motion::LineStart,
            Key::Letter('^' | '_') => Motion::FirstLetter,
            Key::Letter('$') | Key::End => Motion::LineEnd,
            Key::Letter('+') | Key::Enter => Motion::FirstOfLinesBelow,
            Key::Letter('-') => Motion::FirstOfLinesAbove,
            Key::Letter('G') => Motion::ToTheBottom,
            Key::Letter('%') => Motion::Pair,
            Key::Letter('}') => Motion::ParagraphAhead,
            Key::Letter('{') => Motion::ParagraphBack,
            _ => return None,
        })
    }

    pub(crate) fn keeps_the_column(self) -> bool {
        matches!(self, Motion::Up | Motion::Down)
    }

    pub(crate) fn moves(self, text: Text<'_>, asked: &Asked) -> Option<Move> {
        let (at, times) = (asked.at, asked.count.unwrap_or(1));
        let onto = |to: usize| {
            Some(Move {
                to,
                reach: Reach::Onto,
            })
        };
        let before = |to: usize| {
            Some(Move {
                to,
                reach: Reach::Before,
            })
        };
        let lines = |to: usize| {
            Some(Move {
                to,
                reach: Reach::Lines,
            })
        };
        match self {
            Motion::Left => before(left(text, at, times)?),
            Motion::Right => before(right(text, at, times, asked.is_for_an_operator)?),
            Motion::Down => lines(asked.in_its_column(text, below(text, at, times)?)),
            Motion::Up => lines(asked.in_its_column(text, above(text, at, times)?)),
            Motion::FirstOfLinesBelow => lines(text.first_letter(below(text, at, times)?)),
            Motion::FirstOfLinesAbove => lines(text.first_letter(above(text, at, times)?)),
            Motion::Word { is_big } => before(word(text, at, times, is_big)?),
            Motion::WordBack { is_big } => before(word_back(text, at, times, is_big)?),
            Motion::WordEnd { is_big } => onto(word_end(text, at, times, is_big)?),
            Motion::WordEndBack { is_big } => onto(word_end_back(text, at, times, is_big)?),
            Motion::LineStart => before(text.line_start(at)),
            Motion::FirstLetter => before(text.first_letter(at)),
            Motion::LineEnd => {
                let line = match times {
                    1 => at,
                    times => below(text, at, times - 1)?,
                };
                onto(asked.at_the_end(text, line))
            }
            Motion::LastLetter => {
                let line = match times {
                    1 => text.line_start(at),
                    times => below(text, at, times - 1)?,
                };
                let written = text.0[line..text.line_end(line)].trim_end();
                let last = text.before(line + written.len());
                onto(last.map_or(line, |(at, _)| at.max(line)))
            }
            Motion::ToTheTop => lines(text.first_letter(text.line_numbered(times))),
            Motion::ToTheBottom => lines(text.first_letter(match asked.count {
                Some(number) => text.line_numbered(number),
                None => text.last_line(),
            })),
            Motion::Pair => onto(pair(text, at)?),
            Motion::ParagraphAhead => before(paragraph(text, at, times, false)),
            Motion::ParagraphBack => before(paragraph(text, at, times, true)),
            Motion::Find(sought) => {
                let to = find(text, at, times, sought)?;
                match sought.is_back {
                    true => before(to),
                    false => onto(to),
                }
            }
        }
    }
}

impl Asked {
    fn at_the_end(&self, text: Text<'_>, line: usize) -> usize {
        let end = text.line_end(line);
        match self.is_over_a_choice && text.line_after(line).is_some() {
            true => end,
            false => text.stays(end),
        }
    }

    fn in_its_column(&self, text: Text<'_>, line: usize) -> usize {
        match self.column {
            Column::At(column) => text.stays(text.at_column(line, column)),
            Column::Last => self.at_the_end(text, line),
        }
    }
}

fn left(text: Text<'_>, at: usize, times: usize) -> Option<usize> {
    let start = text.line_start(at);
    let mut to = at;
    for _ in 0..times {
        match text.before(to) {
            Some((before, _)) if before >= start => to = before,
            _ => break,
        }
    }
    (to < at).then_some(to)
}

fn right(text: Text<'_>, at: usize, times: usize, may_pass_the_end: bool) -> Option<usize> {
    let end = text.line_end(at);
    let last = match may_pass_the_end {
        true => end,
        false => text.stays(end),
    };
    let mut to = at;
    for _ in 0..times {
        if to >= last {
            break;
        }
        to = text.after(to);
    }
    (to > at).then_some(to)
}

fn below(text: Text<'_>, at: usize, times: usize) -> Option<usize> {
    let mut line = text.line_start(at);
    for _ in 0..times {
        line = text.line_after(line).unwrap_or(line);
    }
    (line != text.line_start(at)).then_some(line)
}

fn above(text: Text<'_>, at: usize, times: usize) -> Option<usize> {
    let mut line = text.line_start(at);
    for _ in 0..times {
        line = text.line_before(line).unwrap_or(line);
    }
    (line != text.line_start(at)).then_some(line)
}

fn paragraph(text: Text<'_>, at: usize, times: usize, is_back: bool) -> usize {
    let mut line = text.line_start(at);
    for _ in 0..times {
        let mut has_seen_words = !text.is_an_empty_line(line);
        loop {
            let next = match is_back {
                true => text.line_before(line),
                false => text
                    .next_line(line)
                    .filter(|next| *next <= text.last_line()),
            };
            let Some(next) = next else {
                return match is_back {
                    true => 0,
                    false => text.line_end(line),
                };
            };
            line = next;
            let is_empty = text.is_an_empty_line(line);
            if is_empty && has_seen_words {
                break;
            }
            has_seen_words |= !is_empty;
        }
    }
    line
}

fn find(text: Text<'_>, at: usize, times: usize, sought: Sought) -> Option<usize> {
    let line = text.line_start(at)..text.line_end(at);
    let is_it = |(_, letter): &(usize, char)| *letter == sought.letter;
    let found = if sought.is_back {
        let before = text.0[line.start..at].char_indices().rev();
        let (found, _) = before.filter(is_it).nth(times - 1)?;
        line.start + found
    } else {
        let from = text.after(at).min(line.end);
        let after = text.0[from..line.end].char_indices();
        let (found, _) = after.filter(is_it).nth(times - 1)?;
        from + found
    };
    Some(match (sought.stops_before, sought.is_back) {
        (false, _) => found,
        (true, true) => text.after(found),
        (true, false) => text.before(found)?.0,
    })
}

fn pair(text: Text<'_>, at: usize) -> Option<usize> {
    let line = &text.0[at..text.line_end(at)];
    let is_a_bracket = |letter: char| {
        PAIRS
            .iter()
            .any(|(open, close)| [*open, *close].contains(&letter))
    };
    let from = at + line.find(is_a_bracket)?;
    let letter = text.letter(from)?;
    let (open, close) = PAIRS
        .into_iter()
        .find(|(open, close)| [*open, *close].contains(&letter))?;
    match letter == open {
        true => closing(text, from, (open, close)),
        false => opening(text, from, (open, close)),
    }
}

pub(crate) fn closing(text: Text<'_>, open_at: usize, pair: (char, char)) -> Option<usize> {
    let mut depth = 0;
    for (at, letter) in text.0[open_at..].char_indices() {
        if letter == pair.0 {
            depth += 1;
        } else if letter == pair.1 {
            depth -= 1;
            if depth == 0 {
                return Some(open_at + at);
            }
        }
    }
    None
}

pub(crate) fn opening(text: Text<'_>, close_at: usize, pair: (char, char)) -> Option<usize> {
    let mut depth = 0;
    let through = text.after(close_at);
    for (at, letter) in text.0[..through].char_indices().rev() {
        if letter == pair.1 {
            depth += 1;
        } else if letter == pair.0 {
            depth -= 1;
            if depth == 0 {
                return Some(at);
            }
        }
    }
    None
}

pub(crate) fn is_as_good_as_lines(text: Text<'_>, place: &Range<usize>) -> bool {
    let is_blank = |part: Range<usize>| text.0[part].trim().is_empty();
    text.0[place.clone()].contains('\n')
        && is_blank(text.line_start(place.start)..place.start)
        && is_blank(place.end..text.line_end(place.end))
}

pub(crate) fn covered(text: Text<'_>, from: usize, moved: Move) -> (Range<usize>, bool) {
    let (start, end) = (from.min(moved.to), from.max(moved.to));
    match moved.reach {
        Reach::Lines => (text.line_start(start)..text.line_end(end), true),
        Reach::Onto => (
            start..text.after(end).min(text.line_end(end).max(end)),
            false,
        ),
        Reach::Before => {
            let is_at_the_edge = text.line_start(end) == end && text.line_start(start) != end;
            if !is_at_the_edge {
                return (start..end, false);
            }
            let last = end - 1;
            match start <= text.first_letter(start) {
                true => (text.line_start(start)..last, true),
                false => (start..last, false),
            }
        }
    }
}
