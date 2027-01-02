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
            What::Branch if self.cell.shorter.is_none() => {
                let least = self.wide.least.max(BRANCH_AT_EASE.px());
                self.whole().min(least)
            }
            _ => self.whole(),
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

fn is_shortened(cell: &mut Measured, wide: &impl Fn(&Cell) -> Wide) -> bool {
    let Some((_, runs)) = cell.cell.shorter.take() else {
        return false;
    };
    cell.cell.runs = runs;
    cell.wide = wide(&cell.cell);
    true
}

fn gives_way(cells: &mut Vec<Measured>, wide: &impl Fn(&Cell) -> Wide) -> bool {
    let first = cells
        .iter()
        .enumerate()
        .filter_map(|(at, cell)| Some((cell.turn()?, at)));
    let Some((_, at)) = first.min() else {
        return false;
    };
    if !is_shortened(&mut cells[at], wide) {
        cells.remove(at);
    }
    true
}

fn speaks_at_length(cells: &mut [Measured], room: Pixels, wide: &impl Fn(&Cell) -> Wide) {
    let whole = |cells: &[Measured]| {
        let cells = cells.iter().map(Measured::whole);
        cells.fold(EDGE * 2. + MIDDLE, |all, width| all + width)
    };
    for at in 0..cells.len() {
        let Some(runs) = cells[at].cell.at_length.take() else {
            continue;
        };
        let longer = Cell {
            runs,
            ..cells[at].cell.clone()
        };
        let needs = wide(&longer);
        if whole(cells) - cells[at].whole() + needs.whole <= room {
            cells[at].cell = longer;
            cells[at].wide = needs;
        }
    }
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
    for cell in &mut cells {
        if cell.whole() < cell.wide.whole {
            is_shortened(cell, &wide);
        }
    }
    let mut is_whole = true;
    while taken(&cells) > room && gives_way(&mut cells, &wide) {
        is_whole = false;
    }
    if is_whole {
        speaks_at_length(&mut cells, room, &wide);
    }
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
