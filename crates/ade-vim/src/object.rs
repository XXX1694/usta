use std::ops::Range;

use crate::motion::{closing, opening};
use crate::text::{Class, Text};
use crate::words::end_of_the_same;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Object {
    Word { is_big: bool },
    Quoted(char),
    Between(char, char),
    Paragraph,
}

pub(crate) struct Found {
    pub(crate) place: Range<usize>,
    pub(crate) is_lines: bool,
}

impl Found {
    fn letters(place: Range<usize>) -> Self {
        Self {
            place,
            is_lines: false,
        }
    }

    fn lines(place: Range<usize>) -> Self {
        Self {
            place,
            is_lines: true,
        }
    }
}

impl Object {
    pub(crate) fn of(letter: char) -> Option<Self> {
        Some(match letter {
            'w' => Object::Word { is_big: false },
            'W' => Object::Word { is_big: true },
            '"' | '\'' | '`' => Object::Quoted(letter),
            '(' | ')' | 'b' => Object::Between('(', ')'),
            '{' | '}' | 'B' => Object::Between('{', '}'),
            '[' | ']' => Object::Between('[', ']'),
            '<' | '>' => Object::Between('<', '>'),
            'p' => Object::Paragraph,
            _ => return None,
        })
    }

    pub(crate) fn goes_on(self) -> bool {
        matches!(self, Object::Word { .. })
    }

    pub(crate) fn around(
        self,
        text: Text<'_>,
        at: usize,
        times: usize,
        is_whole: bool,
    ) -> Option<Found> {
        match self {
            Object::Word { is_big } => {
                Some(Found::letters(words(text, at, times, (is_big, is_whole))))
            }
            Object::Quoted(quote) => quoted(text, at, quote, is_whole).map(Found::letters),
            Object::Between(open, close) => between(text, at, times, (open, close), is_whole),
            Object::Paragraph => paragraphs(text, at, times, is_whole).map(Found::lines),
        }
    }
}

fn run(text: Text<'_>, at: usize, is_big: bool) -> Range<usize> {
    let line = text.line_start(at)..text.line_end(at);
    let kind = text.class(at, is_big);
    let mut start = at;
    while let Some((before, _)) = text.before(start) {
        if before < line.start || text.class(before, is_big) != kind {
            break;
        }
        start = before;
    }
    let end = match kind {
        Class::Blank => {
            let mut end = at;
            while end < line.end && text.class(end, is_big) == Class::Blank {
                end = text.after(end);
            }
            end
        }
        _ => text.after(end_of_the_same(text, at, is_big)),
    };
    start..end.min(line.end)
}

fn words(
    text: Text<'_>,
    at: usize,
    times: usize,
    (is_big, is_whole): (bool, bool),
) -> Range<usize> {
    let line_end = text.line_end(at);
    let first = run(text, at, is_big);
    let mut end = first.end;
    let begins_blank = text.class(at, is_big) == Class::Blank;
    let goes_on = |end: usize| match end < line_end {
        true => run(text, end, is_big).end,
        false => end,
    };
    if !is_whole {
        for _ in 1..times {
            end = goes_on(end);
        }
        return first.start..end;
    }
    for _ in 1..times {
        end = goes_on(goes_on(end));
    }
    let with_the_blank = goes_on(end);
    let is_blank_after = text.class(end, is_big) == Class::Blank && end < line_end;
    if begins_blank || is_blank_after {
        return first.start..with_the_blank;
    }
    let mut start = first.start;
    while let Some((before, letter)) = text.before(start) {
        if !matches!(letter, ' ' | '\t') {
            break;
        }
        start = before;
    }
    let is_all_before = start == text.line_start(at);
    match is_all_before {
        true => first.start..end,
        false => start..end,
    }
}

fn quoted(text: Text<'_>, at: usize, quote: char, is_whole: bool) -> Option<Range<usize>> {
    let line = text.line_start(at)..text.line_end(at);
    let mut quotes = Vec::new();
    let mut is_escaped = false;
    for (offset, letter) in text.0[line.clone()].char_indices() {
        if letter == quote && !is_escaped {
            quotes.push(line.start + offset);
        }
        is_escaped = letter == '\\' && !is_escaped;
    }
    let before = quotes.iter().filter(|place| **place < at).count();
    let first = match quotes.get(before) == Some(&at) {
        true => before - before % 2,
        false => before.saturating_sub(1),
    };
    let (open, close) = (*quotes.get(first)?, *quotes.get(first + 1)?);
    if !is_whole {
        return Some(text.after(open)..close);
    }
    let after = text.after(close);
    let blank = |letter: &char| matches!(letter, ' ' | '\t');
    let behind = text.0[after..line.end].chars().take_while(blank).count();
    if behind > 0 {
        return Some(open..after + behind);
    }
    let ahead = text.0[line.start..open].chars().rev();
    let ahead = ahead.take_while(blank).count();
    Some(open - ahead..after)
}

fn between(
    text: Text<'_>,
    at: usize,
    times: usize,
    (open, close): (char, char),
    is_whole: bool,
) -> Option<Found> {
    let mut from = match text.letter(at) {
        Some(letter) if letter == open => at,
        Some(letter) if letter == close => opening(text, at, (open, close))?,
        _ => outside(text, at, (open, close)).or_else(|| {
            let ahead = text.0[at..].find(open)?;
            Some(at + ahead)
        })?,
    };
    for _ in 1..times {
        from = outside(text, from, (open, close))?;
    }
    let to = closing(text, from, (open, close))?;
    if is_whole {
        return Some(Found::letters(from..text.after(to)));
    }
    let inside = text.after(from)..to;
    let last_line = text.line_start(to);
    let begins_a_line = text.letter(inside.start) == Some('\n');
    let ends_a_line = text.0[last_line..to].trim().is_empty() && last_line > from;
    match begins_a_line && ends_a_line {
        true if inside.start + 1 == last_line => Some(Found::letters(last_line..last_line)),
        true => Some(Found::lines(inside.start + 1..last_line - 1)),
        false => Some(Found::letters(inside)),
    }
}

fn outside(text: Text<'_>, at: usize, (open, close): (char, char)) -> Option<usize> {
    let mut depth = 0_usize;
    for (at, letter) in text.0[..at].char_indices().rev() {
        if letter == close {
            depth += 1;
        } else if letter == open {
            match depth {
                0 => return Some(at),
                _ => depth -= 1,
            }
        }
    }
    None
}

fn paragraphs(text: Text<'_>, at: usize, times: usize, is_whole: bool) -> Option<Range<usize>> {
    let is_blank = |line: usize| text.0[line..text.line_end(line)].trim().is_empty();
    let next = |line: usize| {
        text.next_line(line)
            .filter(|next| *next <= text.last_line())
    };
    let mut start = text.line_start(at);
    let kind = is_blank(start);
    while let Some(before) = text
        .line_before(start)
        .filter(|line| is_blank(*line) == kind)
    {
        start = before;
    }
    let through = |from: usize| {
        let kind = is_blank(from);
        let mut last = from;
        while let Some(line) = next(last).filter(|line| is_blank(*line) == kind) {
            last = line;
        }
        last
    };
    let mut last = through(text.line_start(at));
    let more = match is_whole {
        true => times * 2 - 1,
        false => times - 1,
    };
    for _ in 0..more {
        match next(last) {
            Some(line) => last = through(line),
            None if is_whole && !kind => {
                while let Some(before) = text.line_before(start).filter(|line| is_blank(*line)) {
                    start = before;
                }
                break;
            }
            None => break,
        }
    }
    Some(start..text.line_end(last))
}
