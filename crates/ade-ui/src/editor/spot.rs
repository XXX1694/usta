use std::ops::Range;

use gpui_kit::component::input::{Rope, RopeExt as _};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum At {
    Start,
    Column(usize),
    Bytes(Range<usize>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spot {
    pub line: usize,
    pub at: At,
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
        assert_eq!(place(90, At::Start), 18..18, "the last line");
        assert_eq!(place(0, At::Start), 0..0);
        let empty = Rope::from("");
        assert_eq!(Spot::line(7).place_in(&empty), 0..0);
    }
}
