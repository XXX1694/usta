use std::ops::Range;

use ade_files::Span;
use gpui_kit::component::input::{Rope, RopeExt as _};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Up,
    Down,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Changed {
    pub edits: Vec<Span>,
    pub selections: Vec<Range<usize>>,
}

struct Block {
    rows: Range<usize>,
    selections: Vec<Range<usize>>,
}

fn rows_of(text: &Rope, selection: &Range<usize>) -> Range<usize> {
    let first = text.offset_to_point(selection.start).row;
    let end = text.offset_to_point(selection.end);
    let stops_before = selection.end > selection.start && end.column == 0;
    first..(end.row + 1 - usize::from(stops_before)).max(first + 1)
}

fn blocks(text: &Rope, selections: &[Range<usize>]) -> Vec<Block> {
    let mut selections = selections.to_vec();
    selections.sort_by_key(|selection| (selection.start, selection.end));
    let mut blocks: Vec<Block> = Vec::new();
    for selection in selections {
        let rows = rows_of(text, &selection);
        match blocks.last_mut().filter(|last| last.rows.end >= rows.start) {
            Some(last) => {
                last.rows.end = last.rows.end.max(rows.end);
                last.selections.push(selection);
            }
            None => blocks.push(Block {
                rows,
                selections: vec![selection],
            }),
        }
    }
    blocks
}

pub fn rows(text: &Rope, selections: &[Range<usize>]) -> Vec<Range<usize>> {
    let blocks = blocks(text, selections).into_iter();
    blocks.map(|block| block.rows).collect()
}

fn inside(text: &Rope, rows: &Range<usize>) -> Range<usize> {
    text.line_start_offset(rows.start)..text.line_end_offset(rows.end - 1)
}

fn words(text: &Rope, place: Range<usize>) -> String {
    text.slice(place).to_string()
}

fn shifted(selections: &[Range<usize>], by: isize) -> impl Iterator<Item = Range<usize>> {
    let shift = move |place: usize| place.saturating_add_signed(by);
    selections
        .iter()
        .map(move |selection| shift(selection.start)..shift(selection.end))
}

pub fn moved(text: &Rope, selections: &[Range<usize>], way: Way) -> Changed {
    let mut changed = Changed::default();
    for block in blocks(text, selections) {
        let passed = match way {
            Way::Up if block.rows.start > 0 => block.rows.start - 1,
            Way::Down if block.rows.end < text.lines_len() => block.rows.end,
            _ => {
                changed.selections.extend(block.selections);
                continue;
            }
        };
        let (mine, other) = (
            inside(text, &block.rows),
            inside(text, &(passed..passed + 1)),
        );
        let (kept, line) = (words(text, mine.clone()), words(text, other.clone()));
        let by = line.len().cast_signed() + 1;
        let (old, new, by) = match way {
            Way::Up => (other.start..mine.end, format!("{kept}\n{line}"), -by),
            Way::Down => (mine.start..other.end, format!("{line}\n{kept}"), by),
        };
        changed.edits.push(Span { old, new });
        let most = text.len();
        let selections = shifted(&block.selections, by);
        changed
            .selections
            .extend(selections.map(|it| it.start.min(most)..it.end.min(most)));
    }
    changed
}

pub fn doubled(text: &Rope, selections: &[Range<usize>], way: Way) -> Changed {
    let (mut changed, mut added) = (Changed::default(), 0);
    for block in blocks(text, selections) {
        let mine = inside(text, &block.rows);
        let copy = format!("{}\n", words(text, mine.clone()));
        let own = match way {
            Way::Up => added,
            Way::Down => added + copy.len(),
        };
        changed
            .selections
            .extend(shifted(&block.selections, own.cast_signed()));
        added += copy.len();
        changed.edits.push(Span {
            old: mine.start..mine.start,
            new: copy,
        });
    }
    changed
}

pub fn removed(text: &Rope, selections: &[Range<usize>]) -> Changed {
    let (mut changed, mut gone) = (Changed::default(), 0);
    for block in blocks(text, selections) {
        let place = inside(text, &block.rows);
        let is_last = block.rows.end >= text.lines_len();
        let old = match is_last {
            true => place.start.saturating_sub(1)..place.end,
            false => place.start..place.end + 1,
        };
        let (next, start) = match is_last {
            true => {
                let row = block.rows.start.saturating_sub(1);
                (row, text.line_start_offset(row))
            }
            false => (block.rows.end, place.start),
        };
        let first = block.selections.first().map_or(0, |first| first.start);
        let column = first - text.line_start_offset(text.offset_to_point(first).row);
        let is_empty = block.rows.start == 0 && is_last;
        let room = if is_empty { 0 } else { text.line_len(next) };
        let at = start - gone + column.min(room);
        changed.selections.push(at..at);
        gone += old.len();
        changed.edits.push(Span {
            old,
            new: String::new(),
        });
    }
    changed
}

#[cfg(test)]
mod tests {
    use ade_files::Spans;

    use super::*;

    const TEXT: &str = "one\ntwo\nthree\nfour";

    fn told(changed: &Changed, text: &str) -> String {
        let edits = Spans::new(changed.edits.clone(), text).unwrap();
        let mut now = edits.apply(text).unwrap();
        for selection in changed.selections.iter().rev() {
            now.insert(selection.end, ']');
            now.insert(selection.start, '[');
        }
        now
    }

    fn marked(marks: &str) -> (Rope, Vec<Range<usize>>) {
        let (mut text, mut starts, mut selections) = (String::new(), Vec::new(), Vec::new());
        for letter in marks.chars() {
            match letter {
                '[' => starts.push(text.len()),
                ']' => selections.push(starts.pop().unwrap()..text.len()),
                letter => text.push(letter),
            }
        }
        (Rope::from(text.as_str()), selections)
    }

    #[test]
    fn a_line_goes_past_its_neighbour_with_all_that_is_chosen_in_it() {
        for (way, before, after) in [
            (
                Way::Down,
                "one\nt[w]o\nthree\nfour",
                "one\nthree\nt[w]o\nfour",
            ),
            (
                Way::Up,
                "one\nt[w]o\nthree\nfour",
                "t[w]o\none\nthree\nfour",
            ),
            (Way::Up, "o[]ne\ntwo", "o[]ne\ntwo"),
            (Way::Down, "one\ntw[]o", "one\ntw[]o"),
            (Way::Down, "[one\ntwo\n]three", "three\n[one\ntwo]"),
            (
                Way::Down,
                "[]one\ntwo\nth[]ree\nfour",
                "two\n[]one\nfour\nth[]ree",
            ),
            (Way::Down, "o[]ne\nt[]wo\nцена", "цена\no[]ne\nt[]wo"),
        ] {
            let (text, selections) = marked(before);
            let changed = moved(&text, &selections, way);
            assert_eq!(told(&changed, &text.to_string()), after, "{before:?}");
        }
    }

    #[test]
    fn a_doubled_line_stands_above_or_below() {
        for (way, before, after) in [
            (Way::Down, "one\nt[w]o", "one\ntwo\nt[w]o"),
            (Way::Up, "one\nt[w]o", "one\nt[w]o\ntwo"),
            (
                Way::Down,
                "o[]ne\ntwo\nth[]ree",
                "one\no[]ne\ntwo\nthree\nth[]ree",
            ),
        ] {
            let (text, selections) = marked(before);
            let changed = doubled(&text, &selections, way);
            assert_eq!(told(&changed, &text.to_string()), after, "{before:?}");
        }
    }

    #[test]
    fn a_removed_line_leaves_the_cursor_in_its_column() {
        for (before, after) in [
            ("one\ntw[]o\nthree\nfour", "one\nth[]ree\nfour"),
            ("one\nthre[]e\nab", "one\nab[]"),
            ("one\nthr[]ee", "one[]"),
            ("on[]e", "[]"),
            ("[]one\ntwo\nth[]ree\nfour", "[]two\nfo[]ur"),
        ] {
            let (text, selections) = marked(before);
            let changed = removed(&text, &selections);
            assert_eq!(told(&changed, &text.to_string()), after, "{before:?}");
        }
    }

    #[test]
    fn a_choice_that_ends_at_the_start_of_a_line_does_not_take_it() {
        let text = Rope::from(TEXT);
        assert_eq!(rows(&text, &[0..4, 9..9]), [0..1, 2..3]);
        let row = |start: usize, end: usize| {
            let chosen = Range { start, end };
            rows(&text, &[chosen]).remove(0)
        };
        assert_eq!(row(0, 5), 0..2);
        assert_eq!((row(4, 4), row(4, 8)), (1..2, 1..2));
    }
}
