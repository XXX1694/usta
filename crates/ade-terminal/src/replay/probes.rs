use std::ops::Range;

use alacritty_terminal::event::EventListener;
use alacritty_terminal::grid::{Dimensions as _, Grid};
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::term::{Term, TermMode};
use alacritty_terminal::vte::ansi::{
    CharsetIndex, Handler as _, NamedPrivateMode, StandardCharset,
};

fn on_a_blank_page<T: EventListener, R>(
    term: &mut Term<T>,
    look: impl FnOnce(&mut Term<T>) -> R,
) -> R {
    let blank = Grid::new(term.screen_lines(), term.columns(), 0);
    let written = std::mem::replace(term.grid_mut(), blank);
    let seen = look(term);
    *term.grid_mut() = written;
    seen
}

pub(super) fn region<T: EventListener>(term: &mut Term<T>) -> Range<i32> {
    let was_set = term.mode().contains(TermMode::ORIGIN);
    let lines = i32::try_from(term.screen_lines()).unwrap_or(i32::MAX / 2);
    on_a_blank_page(term, |term| {
        term.set_private_mode(NamedPrivateMode::Origin.into());
        let start = term.grid().cursor.point.line.0;
        term.goto(lines, 0);
        let last = term.grid().cursor.point.line.0;
        if !was_set {
            term.unset_private_mode(NamedPrivateMode::Origin.into());
        }
        start..last + 1
    })
}

pub(super) fn tabs<T: EventListener>(term: &mut Term<T>) -> Vec<usize> {
    let last = term.columns() - 1;
    on_a_blank_page(term, |term| {
        let mut found = Vec::new();
        while term.grid().cursor.point.column.0 < last {
            term.move_forward_tabs(1);
            found.push(term.grid().cursor.point.column.0);
        }
        found
    })
}

pub(super) fn is_second_charset_active<T: EventListener>(term: &mut Term<T>) -> bool {
    const PLAIN: char = 'q';
    on_a_blank_page(term, |term| {
        term.grid_mut().cursor.charsets[CharsetIndex::G1] =
            StandardCharset::SpecialCharacterAndLineDrawing;
        term.input(PLAIN);
        term.grid()[Point::new(Line(0), Column(0))].c != PLAIN
    })
}
