use std::ops::Range;

use ade_git::History;
use gpui_kit::Pixels;

use super::live::served_from;
use super::words;
use crate::tokens::commits as token;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Shape {
    rows: usize,
    named: Vec<u32>,
}

impl Shape {
    pub(crate) fn of(history: &History) -> Self {
        let (rows, served) = (history.len(), served_from(history));
        let named = (0..rows)
            .filter(|at| !words::shown_names(history, *at, served).is_empty())
            .filter_map(|at| u32::try_from(at).ok())
            .collect();
        Self { rows, named }
    }

    #[cfg(test)]
    pub(crate) fn with_names(rows: usize, named: &[u32]) -> Self {
        Self {
            rows,
            named: named.to_vec(),
        }
    }

    pub(crate) fn rows(&self) -> usize {
        self.rows
    }

    fn named_before(&self, at: usize) -> usize {
        self.named
            .partition_point(|row| usize::try_from(*row).unwrap_or(usize::MAX) < at)
    }

    pub(crate) fn top(&self, at: usize) -> Pixels {
        (token::ROW * at as f32 + token::NAMES * self.named_before(at) as f32).px()
    }

    pub(crate) fn height(&self, at: usize) -> Pixels {
        self.top(at + 1) - self.top(at)
    }

    pub(crate) fn whole(&self) -> Pixels {
        self.top(self.rows)
    }

    pub(crate) fn row_at(&self, y: Pixels) -> usize {
        let (mut low, mut high) = (0, self.rows);
        while low < high {
            let middle = low + (high - low) / 2;
            if self.top(middle + 1) <= y {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        low
    }

    pub(crate) fn seen(&self, from: Pixels, to: Pixels) -> Range<usize> {
        if to <= Pixels::ZERO || from >= self.whole() {
            return 0..0;
        }
        self.row_at(from.max(Pixels::ZERO))..(self.row_at(to) + 1).min(self.rows)
    }
}

pub(crate) fn uncut(from: Pixels, to: Pixels, room: Pixels) -> f32 {
    let outside = (to - room).max(-from).max(Pixels::ZERO);
    1.0 - (outside / token::CUT).min(1.0)
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::*;

    fn shape() -> Shape {
        Shape::with_names(6, &[0, 3])
    }

    #[test]
    fn rows_with_names_are_taller_and_every_place_finds_its_row() {
        let shape = shape();
        let tall = token::ROW + token::NAMES;
        assert_eq!(shape.height(0), tall);
        assert_eq!(shape.height(1), token::ROW);
        assert_eq!(shape.whole(), token::ROW * 6. + token::NAMES * 2.);
        for at in 0..6 {
            assert_eq!(shape.row_at(shape.top(at)), at);
            assert_eq!(shape.row_at(shape.top(at + 1) - px(0.5)), at);
        }
    }

    #[test]
    fn only_the_rows_in_view_are_named() {
        let shape = shape();
        assert_eq!(shape.seen(px(0.), px(10.)), 0..1);
        assert_eq!(shape.seen(shape.top(2), shape.top(4) - px(1.)), 2..4);
        assert_eq!(shape.seen(px(-500.), px(-10.)), 0..0);
        assert_eq!(shape.seen(shape.whole(), px(9_000.)), 0..0);
        assert_eq!(shape.seen(shape.top(5), px(9_000.)), 5..6);
        assert_eq!(Shape::default().seen(px(0.), px(100.)), 0..0);
    }

    #[test]
    fn words_that_would_be_cut_are_not_there() {
        let room = px(100.);
        assert_eq!(uncut(px(0.), px(28.), room), 1.0);
        assert_eq!(uncut(px(72.), px(100.), room), 1.0);
        assert_eq!(
            uncut(px(86.), px(114.), room),
            0.0,
            "half of the row is seen"
        );
        assert_eq!(uncut(px(-14.), px(14.), room), 0.0);
        assert_eq!(uncut(px(76.), px(104.), room), 0.5, "it goes softly");
    }
}
