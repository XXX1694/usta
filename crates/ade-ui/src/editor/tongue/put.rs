use std::ops::Range;

use ade_files::{Span, Spans};
use gpui_kit::component::input::{Rope, RopeExt as _};

use super::snippet::Snippet;

pub(super) struct Placed {
    pub(super) edits: Spans,
    pub(super) stops: Vec<Vec<Range<usize>>>,
    pub(super) cursors: Vec<Range<usize>>,
}

fn is_of_a_word(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

pub(super) fn word_start(text: &Rope, cursor: usize) -> usize {
    let row = text.offset_to_point(cursor).row;
    let start = text.line_start_offset(row);
    let before = text.slice(start..cursor).to_string();
    let word = before.chars().rev().take_while(|it| is_of_a_word(*it));
    cursor - word.map(char::len_utf8).sum::<usize>()
}

pub(super) fn word_around(text: &Rope, cursor: usize) -> Range<usize> {
    let row = text.offset_to_point(cursor).row;
    let after = text.slice(cursor..text.line_end_offset(row)).to_string();
    let word = after.chars().take_while(|it| is_of_a_word(*it));
    word_start(text, cursor)..cursor + word.map(char::len_utf8).sum::<usize>()
}

fn indent_at(text: &Rope, place: usize) -> String {
    let row = text.offset_to_point(place).row;
    let line = text.slice_line(row).to_string();
    let bare = line.trim_start_matches([' ', '\t']);
    line[..line.len() - bare.len()].to_owned()
}

pub(super) fn placed(text: &Rope, places: &[Range<usize>], snippet: &Snippet) -> Option<Placed> {
    let mut places = places.to_vec();
    places.sort_by_key(|place| (place.start, place.end));
    places.dedup();
    let (mut spans, mut stops, mut cursors) = (Vec::new(), Vec::new(), Vec::new());
    let mut moved = 0_isize;
    for place in &places {
        let put = snippet.clone().indented(&indent_at(text, place.start));
        let start = place.start.saturating_add_signed(moved);
        let here = |inside: &Range<usize>| start + inside.start..start + inside.end;
        stops.resize_with(put.stops.len(), Vec::new);
        for (all, new) in stops.iter_mut().zip(&put.stops) {
            all.extend(new.iter().map(here));
        }
        let end = start + put.text.len();
        cursors.push(end..end);
        moved += put.text.len().cast_signed() - place.len().cast_signed();
        spans.push(Span {
            old: place.clone(),
            new: put.text,
        });
    }
    Some(Placed {
        edits: Spans::new(spans, &text.to_string()).ok()?,
        stops,
        cursors,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_is_put_at_every_cursor_with_its_places_to_fill() {
        let text = Rope::from("  ha;\nha\n");
        let places = [4 - 2..4, 6..8];
        assert_eq!(word_start(&text, 4), 2);
        assert_eq!(word_start(&text, 6), 6);
        assert_eq!(word_around(&text, 3), 2..4);
        assert_eq!(word_around(&text, 4), 2..4, "right behind it");
        assert_eq!(word_around(&text, 1), 1..1);
        let snippet = Snippet::read("has($1,\n$2)");
        let put = placed(&text, &places, &snippet).unwrap();
        let now = put.edits.apply(&text.to_string()).unwrap();
        assert_eq!(now, "  has(,\n  );\nhas(,\n)\n");
        let before = |place: &Range<usize>| now[..place.start].to_owned();
        let first: Vec<String> = put.stops[0].iter().map(before).collect();
        assert_eq!(first, ["  has(", "  has(,\n  );\nhas("]);
        let last: Vec<String> = put.cursors.iter().map(before).collect();
        assert_eq!(last, ["  has(,\n  )", "  has(,\n  );\nhas(,\n)"]);
    }
}
