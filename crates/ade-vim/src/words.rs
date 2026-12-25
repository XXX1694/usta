use crate::motion::{Asked, Move, Reach};
use crate::text::{Class, Text};

pub(crate) fn word(text: Text<'_>, at: usize, times: usize, is_big: bool) -> Option<usize> {
    let mut to = at;
    for _ in 0..times {
        let from = to;
        let first = text.class(to, is_big);
        if first != Class::Blank {
            while to < text.end() && text.class(to, is_big) == first {
                to = text.after(to);
            }
        }
        while to < text.end() && text.class(to, is_big) == Class::Blank {
            if to != from && text.is_an_empty_line(to) {
                break;
            }
            to = text.after(to);
        }
    }
    (to > at).then_some(to)
}

pub(crate) fn word_back(text: Text<'_>, at: usize, times: usize, is_big: bool) -> Option<usize> {
    let mut to = at;
    for _ in 0..times {
        while let Some((before, _)) = text.before(to) {
            to = before;
            if text.class(to, is_big) != Class::Blank || text.is_an_empty_line(to) {
                break;
            }
        }
        let first = text.class(to, is_big);
        if first == Class::Blank {
            continue;
        }
        while let Some((before, _)) = text.before(to) {
            if text.class(before, is_big) != first {
                break;
            }
            to = before;
        }
    }
    (to < at).then_some(to)
}

pub(crate) fn word_end(text: Text<'_>, at: usize, times: usize, is_big: bool) -> Option<usize> {
    let mut to = at;
    for _ in 0..times {
        let mut next = text.after(to);
        while next < text.len() && text.class(next, is_big) == Class::Blank {
            next = text.after(next);
        }
        if next >= text.len() {
            break;
        }
        to = end_of_the_same(text, next, is_big);
    }
    (to > at).then_some(to)
}

pub(crate) fn end_of_the_same(text: Text<'_>, at: usize, is_big: bool) -> usize {
    let first = text.class(at, is_big);
    let mut to = at;
    loop {
        let next = text.after(to);
        if next >= text.len() || text.class(next, is_big) != first {
            return to;
        }
        to = next;
    }
}

pub(crate) fn word_end_back(
    text: Text<'_>,
    at: usize,
    times: usize,
    is_big: bool,
) -> Option<usize> {
    let mut to = at;
    for _ in 0..times {
        let first = text.class(to, is_big);
        while first != Class::Blank && text.class(to, is_big) == first {
            to = text.before(to)?.0;
        }
        while text.class(to, is_big) == Class::Blank && !text.is_an_empty_line(to) {
            to = text.before(to)?.0;
        }
    }
    (to < at).then_some(to)
}

pub(crate) fn to_the_end_of_the_word(text: Text<'_>, asked: &Asked, is_big: bool) -> Option<Move> {
    let first = end_of_the_same(text, asked.at, is_big);
    let to = match asked.count.unwrap_or(1) {
        0 | 1 => first,
        times => word_end(text, first, times - 1, is_big).unwrap_or(first),
    };
    Some(Move {
        to,
        reach: Reach::Onto,
    })
}

pub(crate) fn over_words(text: Text<'_>, asked: &Asked, is_big: bool) -> Option<Move> {
    let times = asked.count.unwrap_or(1);
    let to = word(text, asked.at, times, is_big)?;
    let last = match times {
        0 | 1 => asked.at,
        times => word(text, asked.at, times - 1, is_big)?,
    };
    let to = match text.is_an_empty_line(last) {
        true => text.after(last),
        false => text.0[last..to].find('\n').map_or(to, |end| last + end),
    };
    Some(Move {
        to,
        reach: Reach::Before,
    })
}
