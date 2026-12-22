use std::ops::Range;

use gpui_kit::{Pixels, ShapedLine, px};

const HANG_COLUMNS: f32 = 2.;
const DEEPEST_HANG: f32 = 0.5;
const SHORTEST_ROW: f32 = 0.34;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Row {
    pub(super) text: Range<usize>,
    pub(super) indent: Pixels,
}

struct Cell {
    at: usize,
    x: Pixels,
    glyph: char,
}

fn cells(line: &ShapedLine) -> Vec<Cell> {
    let mut places: Vec<(usize, Pixels)> = line
        .runs
        .iter()
        .flat_map(|run| run.glyphs.iter())
        .map(|glyph| (glyph.index, glyph.position.x))
        .collect();
    places.sort_by_key(|(index, _)| *index);
    let mut places = places.into_iter().peekable();
    let mut x = px(0.);
    line.text
        .char_indices()
        .map(|(at, glyph)| {
            while let Some((_, place)) = places.next_if(|(index, _)| *index <= at) {
                x = x.max(place);
            }
            Cell { at, x, glyph }
        })
        .collect()
}

fn opens_a_word(glyph: char) -> bool {
    glyph.is_alphanumeric() || matches!(glyph, '_' | '$' | '@' | '#' | '"' | '\'' | '`')
}

fn breaks_between(before: char, after: char) -> bool {
    match before {
        '(' | '[' | '{' | '<' | ',' | ';' | '|' | '&' | '+' | '?' | '/' | ':' | '=' | '-' => {
            opens_a_word(after)
        }
        _ => after == '.' && before.is_alphanumeric(),
    }
}

struct Wrapping<'a> {
    cells: &'a [Cell],
    end: (usize, Pixels),
    room: Pixels,
}

impl Wrapping<'_> {
    fn x(&self, cell: usize) -> Pixels {
        self.cells.get(cell).map_or(self.end.1, |cell| cell.x)
    }

    fn at(&self, cell: usize) -> usize {
        self.cells.get(cell).map_or(self.end.0, |cell| cell.at)
    }

    fn is_space(&self, cell: usize) -> bool {
        self.cells
            .get(cell)
            .is_some_and(|cell| cell.glyph.is_whitespace())
    }

    fn past_spaces(&self, from: usize) -> usize {
        (from..self.cells.len())
            .find(|cell| !self.is_space(*cell))
            .unwrap_or(self.cells.len())
    }

    fn word_end(&self, from: usize) -> usize {
        (from..self.cells.len())
            .find(|cell| self.is_space(*cell))
            .unwrap_or(self.cells.len())
    }

    fn indent(&self, from: usize, hang: Pixels) -> Pixels {
        let word = self.x(self.word_end(from)) - self.x(from);
        if from == 0 {
            px(0.)
        } else if word <= self.room {
            hang.min(self.room - word)
        } else {
            hang
        }
    }

    fn cut(&self, start: usize, over: usize) -> usize {
        if self.is_space(over) {
            return self.past_spaces(over);
        }
        let word = (start + 1..=over)
            .rev()
            .find(|cell| self.is_space(cell - 1) && !self.is_space(*cell));
        let end = self.x(self.word_end(over));
        if let Some(word) = word.filter(|word| end - self.x(*word) <= self.room) {
            return word;
        }
        let shortest = self.x(start) + self.room * SHORTEST_ROW;
        (start + 1..=over)
            .rev()
            .take_while(|cell| self.x(*cell) >= shortest)
            .find(|cell| {
                self.is_space(cell - 1)
                    || breaks_between(self.cells[cell - 1].glyph, self.cells[*cell].glyph)
            })
            .unwrap_or(over)
    }

    fn rows(&self) -> Vec<Row> {
        let count = self.cells.len();
        let whole = Row {
            text: 0..self.end.0,
            indent: px(0.),
        };
        if self.end.1 <= self.room || count < 2 {
            return vec![whole];
        }
        let first_word = self.past_spaces(0);
        let hang = (self.x(first_word) + self.x(1) * HANG_COLUMNS).min(self.room * DEEPEST_HANG);
        let mut rows = Vec::new();
        let mut from = 0;
        while from < count {
            let indent = self.indent(from, hang);
            let limit = self.x(from) + self.room - indent;
            let over = (from..count).find(|cell| self.x(cell + 1) > limit);
            let to = match over {
                None => count,
                Some(over) => {
                    let over = over.max(from + 1).min(count - 1);
                    let start = from.max(first_word);
                    if start < over {
                        self.cut(start, over)
                    } else {
                        over
                    }
                }
            };
            rows.push(Row {
                text: self.at(from)..self.at(to.max(from + 1)),
                indent,
            });
            from = to.max(from + 1);
        }
        rows
    }
}

pub(super) fn wrap(line: &ShapedLine, room: Pixels) -> Vec<Row> {
    if line.width() <= room {
        return vec![Row {
            text: 0..line.len(),
            indent: px(0.),
        }];
    }
    Wrapping {
        cells: &cells(line),
        end: (line.len(), line.width()),
        room,
    }
    .rows()
}

#[cfg(test)]
mod tests {
    use super::*;

    const COLUMN: f32 = 8.;

    fn wrapped(text: &str, columns: usize) -> Vec<(String, f32)> {
        let cells: Vec<Cell> = text
            .char_indices()
            .enumerate()
            .map(|(column, (at, glyph))| Cell {
                at,
                x: px(column as f32 * COLUMN),
                glyph,
            })
            .collect();
        let width = px(cells.len() as f32 * COLUMN);
        Wrapping {
            cells: &cells,
            end: (text.len(), width),
            room: px(columns as f32 * COLUMN),
        }
        .rows()
        .into_iter()
        .map(|row| {
            (
                text[row.text].trim_end().to_owned(),
                f32::from(row.indent) / COLUMN,
            )
        })
        .collect()
    }

    fn rows(found: &[(&str, f32)]) -> Vec<(String, f32)> {
        found
            .iter()
            .map(|(text, indent)| ((*text).to_owned(), *indent))
            .collect()
    }

    #[test]
    fn a_line_that_fits_stays_whole() {
        assert_eq!(wrapped("let a = 1;", 10), rows(&[("let a = 1;", 0.)]));
        assert_eq!(wrapped("", 10), rows(&[("", 0.)]));
    }

    #[test]
    fn a_long_line_breaks_between_words_and_hangs_two_columns() {
        assert_eq!(
            wrapped("  const total = first + second;", 20),
            rows(&[("  const total =", 0.), ("first + second;", 4.)])
        );
    }

    #[test]
    fn a_word_that_fits_on_a_line_of_its_own_is_never_split() {
        let text = "    await biometrics.authenticate(reason: event.reason);";
        for columns in 31..text.len() {
            for (row, _) in wrapped(text, columns) {
                for word in row.split_whitespace() {
                    assert!(
                        text.split_whitespace().any(|whole| whole == word),
                        "{word} at {columns}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_word_longer_than_the_line_breaks_after_its_punctuation() {
        assert_eq!(
            wrapped("    on<BiometricUnlockRequested>(_onBiometricUnlock);", 40),
            rows(&[
                ("    on<BiometricUnlockRequested>(", 0.),
                ("_onBiometricUnlock);", 6.),
            ])
        );
        assert_eq!(
            wrapped("aaaaaaaaaaaaaaaaaaaaaaaa", 10),
            rows(&[("aaaaaaaaaa", 0.), ("aaaaaaaa", 2.), ("aaaaaa", 2.)])
        );
    }

    #[test]
    fn a_deep_indent_leaves_half_of_the_line_for_the_text() {
        let text = format!("{}value: another", " ".repeat(16));
        assert_eq!(
            wrapped(&text, 22),
            rows(&[
                (format!("{}value:", " ".repeat(16)).as_str(), 0.),
                ("another", 11.)
            ])
        );
    }

    #[test]
    fn every_character_of_a_line_is_drawn_once() {
        let text = "  if (а.значение === undefined) {  return   fallback.of(value)  }";
        for columns in 3..70 {
            let cells: Vec<Cell> = text
                .char_indices()
                .enumerate()
                .map(|(column, (at, glyph))| Cell {
                    at,
                    x: px(column as f32),
                    glyph,
                })
                .collect();
            let rows = Wrapping {
                cells: &cells,
                end: (text.len(), px(cells.len() as f32)),
                room: px(columns as f32),
            }
            .rows();
            let mut at = 0;
            for row in rows {
                assert_eq!(row.text.start, at, "at {columns}");
                assert!(row.text.end > row.text.start);
                at = row.text.end;
            }
            assert_eq!(at, text.len(), "at {columns}");
        }
    }
}
