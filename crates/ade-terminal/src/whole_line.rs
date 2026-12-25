use std::ops::Range;

use crate::snapshot::{RowRange, Snapshot};

#[derive(Clone, Copy, Debug)]
struct Spot {
    byte: usize,
    row: usize,
    column: usize,
    cells: usize,
}

#[derive(Clone, Debug, Default)]
pub struct WholeLine {
    text: String,
    spots: Vec<Spot>,
}

impl WholeLine {
    fn push(&mut self, letters: &str, row: usize, column: usize, cells: usize) {
        self.spots.push(Spot {
            byte: self.text.len(),
            row,
            column,
            cells,
        });
        self.text.push_str(letters);
    }

    fn add_blanks(&mut self, row: usize, columns: Range<usize>) {
        for column in columns {
            self.push(" ", row, column, 1);
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn byte_at(&self, row: usize, column: usize) -> Option<usize> {
        let covers = |spot: &&Spot| {
            spot.row == row && (spot.column..spot.column + spot.cells).contains(&column)
        };
        self.spots.iter().find(covers).map(|spot| spot.byte)
    }

    pub fn rows_of(&self, text: &Range<usize>) -> Vec<RowRange> {
        let mut rows: Vec<RowRange> = Vec::new();
        for spot in self.spots.iter().filter(|spot| text.contains(&spot.byte)) {
            let end = spot.column + spot.cells;
            match rows.last_mut().filter(|last| last.row == spot.row) {
                Some(last) => last.end = end,
                None => rows.push(RowRange {
                    row: spot.row,
                    start: spot.column,
                    end,
                }),
            }
        }
        rows
    }
}

impl Snapshot {
    fn goes_on(&self, row: usize) -> bool {
        self.wrapped.get(row).copied().unwrap_or(false)
    }

    pub fn whole_line(&self, row: usize) -> WholeLine {
        let above = (0..row).rev().take_while(|above| self.goes_on(*above));
        let first = above.last().unwrap_or(row);
        let last = (first..self.rows).find(|row| !self.goes_on(*row));
        let mut whole = WholeLine::default();
        for row in first..last.map_or(self.rows, |last| last + 1) {
            self.adds_a_row(row, &mut whole);
        }
        whole
    }

    fn adds_a_row(&self, row: usize, whole: &mut WholeLine) {
        let mut filled = 0;
        for span in self.lines.get(row).into_iter().flatten() {
            whole.add_blanks(row, filled..span.column);
            if span.monospace {
                for (at, letter) in span.text.chars().enumerate() {
                    whole.push(letter.encode_utf8(&mut [0; 4]), row, span.column + at, 1);
                }
            } else {
                whole.push(&span.text, row, span.column, span.cells);
            }
            filled = span.column + span.cells;
        }
        if self.goes_on(row) {
            whole.add_blanks(row, filled..self.columns);
        }
    }
}
