use alacritty_terminal::grid::{Dimensions as _, Grid, Row};
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::cell::{Cell, Flags};

use super::pen::Pen;

fn flags(row: &Row<Cell>, column: usize) -> Flags {
    match column < row.len() {
        true => row[Column(column)].flags,
        false => Flags::empty(),
    }
}

fn is_whole(row: &Row<Cell>, column: usize) -> bool {
    flags(row, column).contains(Flags::WIDE_CHAR)
        && flags(row, column + 1).contains(Flags::WIDE_CHAR_SPACER)
}

fn makes_room(row: &Row<Cell>, next: Option<&Row<Cell>>, column: usize) -> bool {
    column + 1 == row.len()
        && flags(row, column).contains(Flags::LEADING_WIDE_CHAR_SPACER)
        && next.is_some_and(|next| is_whole(next, 0))
}

fn must_wrap(row: &Row<Cell>, column: usize) -> bool {
    column + 1 == row.len() && flags(row, column).contains(Flags::WRAPLINE)
}

pub(super) fn glyph(pen: &mut Pen, row: &Row<Cell>, column: usize) -> usize {
    let cell = &row[Column(column)];
    let is_wide = cell.flags.contains(Flags::WIDE_CHAR);
    let is_whole = is_whole(row, column);
    let is_cut_off = is_wide && column + 1 == row.len();
    pen.looks_like(cell);
    pen.sign(match cell.c {
        '\t' => ' ',
        _ if is_cut_off => ' ',
        sign => sign,
    });
    for sign in cell.zerowidth().into_iter().flatten() {
        pen.sign(*sign);
    }
    if is_wide && !is_whole && !is_cut_off {
        pen.rests();
        pen.say(&format!("\x1b[{}G\x1b[X", column + 2));
    }
    if cell.c == '\t' && !is_wide && !must_wrap(row, column) {
        pen.say(&format!("\x1b[{}G\t\x1b[{}G", column + 1, column + 2));
    }
    column + 1 + usize::from(is_whole)
}

pub(super) fn edge(pen: &mut Pen, row: &Row<Cell>, column: usize) {
    if row[Column(column)].c == '\t' {
        pen.looks_like(&row[Column(column)]);
        pen.sign(' ');
    } else {
        glyph(pen, row, column);
    }
}

fn end_of(row: &Row<Cell>) -> usize {
    let blank = Cell::default();
    let last = (0..row.len()).rfind(|column| row[Column(*column)] != blank);
    last.map_or(0, |last| last + 1)
}

pub(super) fn write(pen: &mut Pen, grid: &Grid<Cell>, history: usize) {
    let kept = i32::try_from(history.min(grid.history_size())).unwrap_or(i32::MAX);
    let (first, last) = (Line(-kept), grid.bottommost_line());
    let mut goes_on = false;
    let mut line = first;
    while line <= last {
        let row = &grid[line];
        let next = (line < last).then(|| &grid[line + 1]);
        let wraps = next.is_some() && flags(row, row.len() - 1).contains(Flags::WRAPLINE);
        let end = match wraps {
            true => row.len(),
            false => end_of(row).max(usize::from(goes_on)),
        };
        let mut column = 0;
        while column < end {
            if wraps && makes_room(row, next, column) {
                break;
            }
            let is_first = column == 0;
            column = glyph(pen, row, column);
            if is_first && goes_on && column < row.len() {
                pen.rests();
                pen.say("\x1b[K");
            }
        }
        if !wraps && next.is_some() {
            pen.rests();
            pen.say("\r\n");
        }
        goes_on = wraps;
        line += Line(1);
    }
}
