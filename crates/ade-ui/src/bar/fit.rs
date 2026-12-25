use gpui_kit::Pixels;

use super::cell::{Cell, Row, Turn, What};
use crate::tokens::bar::{BRANCH, BRANCH_AT_EASE, EDGE, MIDDLE};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    Left,
    Right,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    pub cell: Cell,
    pub side: Side,
    pub width: Pixels,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wide {
    pub whole: Pixels,
    pub least: Pixels,
}

struct Measured {
    cell: Cell,
    side: Side,
    wide: Wide,
}

impl Measured {
    fn whole(&self) -> Pixels {
        match self.cell.what {
            What::Branch => self.wide.whole.min(BRANCH.end.px()),
            _ => self.wide.whole,
        }
    }

    fn at_ease(&self) -> Pixels {
        match self.cell.what {
            What::Branch => {
                let least = self.wide.least.max(BRANCH_AT_EASE.px());
                self.whole().min(least)
            }
            _ => self.wide.whole,
        }
    }

    fn turn(&self) -> Option<Turn> {
        let shorter = self.cell.shorter.as_ref().map(|(turn, _)| *turn);
        shorter.or(self.cell.goes)
    }
}

fn taken(cells: &[Measured]) -> Pixels {
    let cells = cells.iter().map(Measured::at_ease);
    cells.fold(EDGE * 2. + MIDDLE, |taken, width| taken + width)
}

fn gives_way(cells: &mut Vec<Measured>, wide: &impl Fn(&Cell) -> Wide) -> bool {
    let first = cells
        .iter()
        .enumerate()
        .filter_map(|(at, cell)| Some((cell.turn()?, at)));
    let Some((_, at)) = first.min() else {
        return false;
    };
    let cell = &mut cells[at];
    match cell.cell.shorter.take() {
        Some((_, runs)) => {
            cell.cell.runs = runs;
            cell.wide = wide(&cell.cell);
        }
        None => {
            cells.remove(at);
        }
    }
    true
}

pub fn fit(row: Row, room: Pixels, wide: impl Fn(&Cell) -> Wide) -> Vec<Placed> {
    let measured = |side: Side| {
        let wide = &wide;
        move |cell: Cell| Measured {
            wide: wide(&cell),
            cell,
            side,
        }
    };
    let left = row.left.into_iter().map(measured(Side::Left));
    let right = row.right.into_iter().map(measured(Side::Right));
    let mut cells: Vec<Measured> = left.chain(right).collect();
    while taken(&cells) > room && gives_way(&mut cells, &wide) {}
    let left_over = room - taken(&cells);
    let placed = cells.into_iter().map(|cell| Placed {
        width: match cell.cell.what {
            What::Branch => {
                let least = cell.wide.least.max(BRANCH.start.px()).min(cell.whole());
                (cell.at_ease() + left_over).clamp(least, cell.whole())
            }
            _ => cell.wide.whole,
        },
        side: cell.side,
        cell: cell.cell,
    });
    placed.collect()
}

#[cfg(test)]
mod tests;
