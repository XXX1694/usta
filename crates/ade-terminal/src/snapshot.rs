use alacritty_terminal::event::EventListener;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::Line;
use alacritty_terminal::selection::SelectionRange;
use alacritty_terminal::term::cell::{Cell, Flags};
use alacritty_terminal::term::color::Colors;
use alacritty_terminal::term::{RenderableCursor, Term, point_to_viewport};
use alacritty_terminal::vte::ansi::CursorShape as AnsiCursorShape;

use crate::color::{Palette, Rgb};
use crate::readable::Readable;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Style {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikeout: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub column: usize,
    pub cells: usize,
    pub text: String,
    pub foreground: Rgb,
    pub background: Option<Rgb>,
    pub style: Style,
    pub monospace: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorShape {
    Block,
    Underline,
    Beam,
    Hollow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cursor {
    pub row: usize,
    pub column: usize,
    pub shape: CursorShape,
    pub wide: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowRange {
    pub row: usize,
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub columns: usize,
    pub rows: usize,
    pub lines: Vec<Vec<Span>>,
    pub wrapped: Vec<bool>,
    pub cursor: Option<Cursor>,
    pub selection: Vec<RowRange>,
    pub display_offset: usize,
    pub history: usize,
    pub background: Rgb,
    pub foreground: Rgb,
    pub cursor_color: Rgb,
}

impl Snapshot {
    pub fn row_text(&self, row: usize) -> String {
        let mut text = String::new();
        let mut filled = 0;
        for span in self.lines.get(row).into_iter().flatten() {
            text.extend(std::iter::repeat_n(' ', span.column.saturating_sub(filled)));
            text.push_str(&span.text);
            filled = span.column + span.cells;
        }
        text.truncate(text.trim_end().len());
        text
    }

    pub fn text(&self) -> String {
        let rows: Vec<String> = (0..self.rows).map(|row| self.row_text(row)).collect();
        let used = rows
            .iter()
            .rposition(|row| !row.is_empty())
            .map_or(0, |last| last + 1);
        rows[..used].join("\n")
    }

    pub fn span_at(&self, row: usize, column: usize) -> Option<&Span> {
        self.lines
            .get(row)?
            .iter()
            .find(|span| span.column <= column && column < span.column + span.cells)
    }
}

struct Look<'a> {
    palette: &'a Palette,
    overrides: &'a Colors,
    background: Rgb,
    readable: Readable,
}

pub(crate) fn capture<L: EventListener>(term: &Term<L>, palette: &Palette) -> Snapshot {
    let content = term.renderable_content();
    let columns = term.columns();
    let rows = term.screen_lines();
    let offset = content.display_offset;
    let background = palette.default_background(content.colors);
    let mut look = Look {
        palette,
        overrides: content.colors,
        background,
        readable: Readable::at_least(palette.least_contrast, background),
    };
    let mut lines: Vec<Vec<Span>> = vec![Vec::new(); rows];
    let mut wrapped = vec![false; rows];
    for indexed in content.display_iter {
        let row = i64::from(indexed.point.line.0) + i64::try_from(offset).unwrap_or(i64::MAX);
        let row = usize::try_from(row).ok().filter(|row| *row < rows);
        let Some(row) = row else {
            continue;
        };
        let line = &mut lines[row];
        wrapped[row] |= indexed.cell.flags.contains(Flags::WRAPLINE);
        push_cell(line, indexed.point.column.0, indexed.cell, &mut look);
    }
    for line in &mut lines {
        trim_line(line);
    }
    Snapshot {
        columns,
        rows,
        lines,
        wrapped,
        cursor: cursor(term, content.cursor, offset),
        selection: selection_rows(content.selection, offset, rows, columns),
        display_offset: offset,
        history: term.grid().history_size(),
        background: look.background,
        foreground: palette.default_foreground(content.colors),
        cursor_color: palette.cursor_color(content.colors),
    }
}

fn push_cell(line: &mut Vec<Span>, column: usize, cell: &Cell, look: &mut Look<'_>) {
    let flags = cell.flags;
    if flags.contains(Flags::WIDE_CHAR_SPACER) {
        return;
    }
    let mut foreground = look.palette.resolve(cell.fg, look.overrides);
    let mut background = look.palette.resolve(cell.bg, look.overrides);
    if flags.contains(Flags::DIM) {
        foreground = look.palette.dimmed(foreground);
    }
    if flags.contains(Flags::INVERSE) {
        std::mem::swap(&mut foreground, &mut background);
    }
    foreground = match flags.contains(Flags::HIDDEN) {
        true => background,
        false => look.readable.on(foreground, background, cell.c),
    };
    let background = (background != look.background).then_some(background);
    let style = Style {
        bold: flags.contains(Flags::BOLD),
        italic: flags.contains(Flags::ITALIC),
        underline: flags.intersects(Flags::ALL_UNDERLINES),
        strikeout: flags.contains(Flags::STRIKEOUT),
    };
    let character = if cell.c.is_control() { ' ' } else { cell.c };
    let combining = cell.zerowidth().unwrap_or_default();
    let wide = flags.contains(Flags::WIDE_CHAR);
    let simple = !wide && combining.is_empty();
    let decorated = background.is_some() || style.underline || style.strikeout;
    let blank = character == ' ' && simple && !decorated;

    if let Some(last) = line.last_mut()
        && last.monospace
        && last.column + last.cells == column
    {
        let plain_tail =
            last.background.is_none() && !last.style.underline && !last.style.strikeout;
        let same =
            last.foreground == foreground && last.background == background && last.style == style;
        if (blank && plain_tail) || (simple && same) {
            last.text.push(character);
            last.cells += 1;
            return;
        }
    }
    if blank {
        return;
    }
    let mut text = String::from(character);
    text.extend(combining);
    line.push(Span {
        column,
        cells: if wide { 2 } else { 1 },
        text,
        foreground,
        background,
        style,
        monospace: simple,
    });
}

fn trim_line(line: &mut Vec<Span>) {
    let Some(last) = line.last_mut() else {
        return;
    };
    if !last.monospace || last.background.is_some() || last.style.underline || last.style.strikeout
    {
        return;
    }
    let kept = last.text.trim_end_matches(' ').len();
    let dropped = last.text.len() - kept;
    last.text.truncate(kept);
    last.cells -= dropped;
    if last.text.is_empty() {
        line.pop();
    }
}

fn cursor<L>(term: &Term<L>, cursor: RenderableCursor, offset: usize) -> Option<Cursor> {
    let shape = match cursor.shape {
        AnsiCursorShape::Block => CursorShape::Block,
        AnsiCursorShape::Underline => CursorShape::Underline,
        AnsiCursorShape::Beam => CursorShape::Beam,
        AnsiCursorShape::HollowBlock => CursorShape::Hollow,
        AnsiCursorShape::Hidden => return None,
    };
    let at = point_to_viewport(offset, cursor.point)?;
    (at.line < term.screen_lines()).then(|| Cursor {
        row: at.line,
        column: at.column.0,
        shape,
        wide: term.grid()[cursor.point].flags.contains(Flags::WIDE_CHAR),
    })
}

fn selection_rows(
    range: Option<SelectionRange>,
    offset: usize,
    rows: usize,
    columns: usize,
) -> Vec<RowRange> {
    let Some(range) = range else {
        return Vec::new();
    };
    let offset = i32::try_from(offset).unwrap_or(i32::MAX);
    (0..rows)
        .filter_map(|row| {
            let line = Line(i32::try_from(row).ok()? - offset);
            if line < range.start.line || line > range.end.line {
                return None;
            }
            let (start, end) = if range.is_block {
                (range.start.column.0, range.end.column.0)
            } else {
                let start = if line == range.start.line {
                    range.start.column.0
                } else {
                    0
                };
                let end = if line == range.end.line {
                    range.end.column.0
                } else {
                    columns.saturating_sub(1)
                };
                (start, end)
            };
            (start <= end).then_some(RowRange {
                row,
                start,
                end: (end + 1).min(columns),
            })
        })
        .collect()
}
