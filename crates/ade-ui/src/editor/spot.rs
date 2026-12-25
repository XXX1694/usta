use std::ops::Range;

use gpui_kit::component::input::{Rope, RopeExt as _};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum At {
    Start,
    Column(usize),
    Bytes(Range<usize>),
    Wide(Range<usize>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spot {
    pub line: usize,
    pub at: At,
}

fn bytes_before(line: &str, units: usize) -> usize {
    let mut left = units;
    let whole = line.chars().take_while(|letter| {
        let fits = left >= letter.len_utf16();
        left -= if fits { letter.len_utf16() } else { 0 };
        fits
    });
    whole.map(char::len_utf8).sum()
}

impl Spot {
    pub fn line(line: usize) -> Self {
        Self {
            line,
            at: At::Start,
        }
    }

    pub fn place_in(&self, text: &Rope) -> Range<usize> {
        let last = text.lines_len().saturating_sub(1);
        let row = self.line.saturating_sub(1).min(last);
        let (start, end) = (text.line_start_offset(row), text.line_end_offset(row));
        let inside = |bytes: usize| (start + bytes).min(end);
        match &self.at {
            At::Start => start..start,
            At::Column(column) => {
                let before = text.slice_line(row).chars();
                let before = before.take(column.saturating_sub(1));
                let place = inside(before.map(char::len_utf8).sum());
                place..place
            }
            At::Bytes(bytes) => inside(bytes.start)..inside(bytes.end),
            At::Wide(units) => {
                let line = text.slice_line(row).to_string();
                let bytes = |units: usize| inside(bytes_before(&line, units));
                bytes(units.start)..bytes(units.end)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spot_is_found_and_never_lies_outside_the_text() {
        let text = Rope::from("one\nцена = 2\n\nlast");
        let place = |line: usize, at: At| Spot { line, at }.place_in(&text);
        assert_eq!(place(1, At::Start), 0..0);
        assert_eq!(place(2, At::Start), 4..4);
        assert_eq!(place(2, At::Column(3)), 8..8, "after two letters");
        assert_eq!(place(2, At::Column(90)), 16..16, "the end of the line");
        assert_eq!(place(2, At::Bytes(0..8)), 4..12);
        assert_eq!(place(3, At::Column(4)), 17..17);
        assert_eq!(place(2, At::Wide(5..6)), 13..14, "units of UTF-16");
        let wide = Rope::from("\u{1f389} b");
        let spot = Spot {
            line: 1,
            at: At::Wide(3..4),
        };
        assert_eq!(spot.place_in(&wide), 5..6);
        assert_eq!(place(90, At::Start), 18..18, "the last line");
        assert_eq!(place(0, At::Start), 0..0);
        let empty = Rope::from("");
        assert_eq!(Spot::line(7).place_in(&empty), 0..0);
    }
}
