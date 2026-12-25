use alacritty_terminal::event::EventListener;
use alacritty_terminal::grid::{Dimensions, Scroll as GridScroll};
use alacritty_terminal::index::{Column, Line, Point, Side};
use alacritty_terminal::selection::{Selection, SelectionType};
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::term::{Term, TermMode, viewport_to_point};

use crate::grid_size::GridSize;
use crate::input::InputModes;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellSide {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellPoint {
    pub row: usize,
    pub column: usize,
    pub side: CellSide,
}

impl CellPoint {
    pub fn new(row: usize, column: usize) -> Self {
        Self {
            row,
            column,
            side: CellSide::Left,
        }
    }

    pub fn on(mut self, side: CellSide) -> Self {
        self.side = side;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scroll {
    Lines(i32),
    PageUp,
    PageDown,
    Top,
    Bottom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionKind {
    Cells,
    Words,
    Lines,
}

pub(crate) fn lines<L>(term: &Term<L>) -> Vec<String> {
    let grid = term.grid();
    (0..term.screen_lines())
        .filter_map(|line| i32::try_from(line).ok())
        .map(|line| {
            let row = &grid[Line(line)];
            let text: String = (0..term.columns())
                .map(|column| row[Column(column)].c)
                .collect();
            text.trim_end().to_owned()
        })
        .collect()
}

pub(crate) fn whole_text<L>(term: &Term<L>) -> String {
    let grid = term.grid();
    let edge = term.last_column();
    let mut text = String::new();
    for line in (0..term.screen_lines()).filter_map(|line| i32::try_from(line).ok()) {
        let row = &grid[Line(line)];
        let told: String = (0..term.columns())
            .map(|column| row[Column(column)].c)
            .collect();
        if row[edge].flags.contains(Flags::WRAPLINE) {
            text.push_str(&told);
            continue;
        }
        let is_cut = !row[edge].c.is_whitespace();
        let whole = match is_cut {
            true => told.trim_end_matches(|letter: char| !letter.is_whitespace()),
            false => told.as_str(),
        };
        text.push_str(whole.trim_end());
        text.push('\n');
    }
    text.truncate(text.trim_end().len());
    text
}

pub(crate) fn above<L>(term: &Term<L>) -> usize {
    term.grid().display_offset()
}

pub(crate) fn history<L>(term: &Term<L>) -> usize {
    term.history_size()
}

pub(crate) fn modes<L>(term: &Term<L>) -> InputModes {
    let mode = *term.mode();
    InputModes {
        app_cursor: mode.contains(TermMode::APP_CURSOR),
        bracketed_paste: mode.contains(TermMode::BRACKETED_PASTE),
        focus_events: mode.contains(TermMode::FOCUS_IN_OUT),
        alt_screen: mode.contains(TermMode::ALT_SCREEN),
        alternate_scroll: mode.contains(TermMode::ALTERNATE_SCROLL),
        mouse_click: mode.contains(TermMode::MOUSE_REPORT_CLICK),
        mouse_drag: mode.contains(TermMode::MOUSE_DRAG),
        mouse_motion: mode.contains(TermMode::MOUSE_MOTION),
        mouse_sgr: mode.contains(TermMode::SGR_MOUSE),
        mouse_utf8: mode.contains(TermMode::UTF8_MOUSE),
    }
}

pub(crate) fn scroll<L: EventListener>(term: &mut Term<L>, scroll: Scroll) {
    term.scroll_display(match scroll {
        Scroll::Lines(lines) => GridScroll::Delta(lines),
        Scroll::PageUp => GridScroll::PageUp,
        Scroll::PageDown => GridScroll::PageDown,
        Scroll::Top => GridScroll::Top,
        Scroll::Bottom => GridScroll::Bottom,
    });
}

pub(crate) fn resize<L: EventListener>(term: &mut Term<L>, size: GridSize) {
    if term.columns() != usize::from(size.columns) || term.screen_lines() != usize::from(size.rows)
    {
        term.resize(size);
    }
}

pub(crate) fn give_back_the_spare_room<L>(
    term: &mut Term<L>,
    from: usize,
    rows: usize,
) -> Option<usize> {
    let grid = term.grid_mut();
    if from == 0 {
        grid.truncate();
    }
    let (bottom, total) = (grid.bottommost_line(), grid.total_lines());
    let to = total.min(from.saturating_add(rows));
    for above in from..to {
        let line = bottom - above;
        let exact = grid[line].clone();
        grid[line] = exact;
    }
    (to < total).then_some(to)
}

pub(crate) fn begin_selection<L>(term: &mut Term<L>, kind: SelectionKind, at: CellPoint) {
    let (point, side) = locate(term, at);
    let kind = match kind {
        SelectionKind::Cells => SelectionType::Simple,
        SelectionKind::Words => SelectionType::Semantic,
        SelectionKind::Lines => SelectionType::Lines,
    };
    term.selection = Some(Selection::new(kind, point, side));
}

pub(crate) fn extend_selection<L>(term: &mut Term<L>, to: CellPoint) {
    let (point, side) = locate(term, to);
    if let Some(selection) = term.selection.as_mut() {
        selection.update(point, side);
    }
}

pub(crate) fn clear_selection<L>(term: &mut Term<L>) {
    term.selection = None;
}

pub(crate) fn selection_text<L>(term: &Term<L>) -> Option<String> {
    term.selection_to_string().filter(|text| !text.is_empty())
}

fn locate<L>(term: &Term<L>, at: CellPoint) -> (Point, Side) {
    let row = at.row.min(term.screen_lines().saturating_sub(1));
    let column = at.column.min(term.columns().saturating_sub(1));
    let point = viewport_to_point(
        term.grid().display_offset(),
        Point::new(row, Column(column)),
    );
    let side = match at.side {
        CellSide::Left => Side::Left,
        CellSide::Right => Side::Right,
    };
    (point, side)
}
