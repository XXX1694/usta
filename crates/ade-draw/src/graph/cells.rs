use super::Plan;
use super::rows::{Child, Rows, chain};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Holds {
    Item(usize),
    Lane(usize),
}

#[derive(Clone, Debug)]
pub(super) struct Cell {
    pub holds: Holds,
    pub first: usize,
    pub last: usize,
    pub chain: Vec<usize>,
}

impl Cell {
    pub(super) fn covers(&self, row: usize) -> bool {
        self.first <= row && row <= self.last
    }

    pub(super) fn is_item(&self) -> bool {
        matches!(self.holds, Holds::Item(_))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Run {
    pub link: usize,
    pub upper: usize,
    pub lower: usize,
    pub lane: Option<usize>,
    pub is_back: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Step {
    pub run: usize,
    pub upper: usize,
    pub lower: usize,
}

#[derive(Clone, Debug)]
pub(super) struct Cells {
    pub cells: Vec<Cell>,
    pub runs: Vec<Run>,
    pub steps: Vec<Vec<Step>>,
    pub children: Vec<Vec<Child>>,
    pub pens: Vec<(usize, usize)>,
    pub rows: usize,
    pub turning: Vec<bool>,
}

impl Cells {
    pub(super) fn of(plan: &Plan, rows: &Rows) -> Self {
        let mut cells: Vec<Cell> = plan
            .items
            .iter()
            .enumerate()
            .map(|(ix, item)| Cell {
                holds: Holds::Item(ix),
                first: rows.item[ix],
                last: rows.item[ix],
                chain: chain(plan, item.pen),
            })
            .collect();
        let mut children = rows.children.clone();
        let mut runs = Vec::new();
        for (ix, link) in plan.links.iter().enumerate() {
            if link.from == link.to {
                continue;
            }
            let is_back = rows.is_back[ix];
            let (upper, lower) = if is_back {
                (link.to, link.from)
            } else {
                (link.from, link.to)
            };
            let (first, last) = (rows.item[upper], rows.item[lower]);
            let lane = (last - first > 1).then(|| {
                let home = rows.home[ix];
                let at = cells.len();
                cells.push(Cell {
                    holds: Holds::Lane(runs.len()),
                    first: if is_back { first } else { first + 1 },
                    last: if is_back { last } else { last - 1 },
                    chain: chain(plan, home),
                });
                children[home.unwrap_or(plan.pens.len())].push(Child::Item(at));
                at
            });
            runs.push(Run {
                link: ix,
                upper,
                lower,
                lane,
                is_back,
            });
        }
        let mut steps = vec![Vec::new(); rows.count.max(1)];
        for (ix, run) in runs.iter().enumerate() {
            let (first, last) = (rows.item[run.upper], rows.item[run.lower]);
            let step = |upper, lower| Step {
                run: ix,
                upper,
                lower,
            };
            match run.lane {
                None => steps[first].push(step(run.upper, run.lower)),
                Some(lane) => {
                    steps[first].push(step(run.upper, lane));
                    steps[last - 1].push(step(lane, run.lower));
                }
            }
        }
        Self {
            cells,
            runs,
            steps,
            children,
            pens: rows.pen.clone(),
            rows: rows.count,
            turning: (0..plan.items.len())
                .map(|item| {
                    let turns = |link: &super::Link| link.from == item && link.to == item;
                    plan.links.iter().any(turns)
                })
                .collect(),
        }
    }

    pub(super) fn in_row(&self, row: usize, at: &[usize]) -> Vec<usize> {
        let mut here: Vec<usize> = (0..self.cells.len())
            .filter(|cell| self.cells[*cell].covers(row))
            .collect();
        here.sort_by_key(|cell| at[*cell]);
        here
    }

    pub(super) fn is_beside(&self, item: usize, lane: usize, at: &[usize]) -> bool {
        let row = self.cells[item].first;
        let (low, high) = (at[item].min(at[lane]), at[item].max(at[lane]));
        !self
            .cells
            .iter()
            .enumerate()
            .any(|(ix, cell)| cell.covers(row) && (low + 1..high).contains(&at[ix]))
    }

    pub(super) fn goes_beside(&self, run: &Run, at: &[usize]) -> Option<usize> {
        let lane = run.lane.filter(|_| run.is_back)?;
        let after = |item: usize| at[lane] > at[item];
        let is_taken = after(run.upper) && (self.turning[run.upper] || self.turning[run.lower]);
        (!is_taken
            && after(run.upper) == after(run.lower)
            && self.is_beside(run.upper, lane, at)
            && self.is_beside(run.lower, lane, at))
        .then_some(lane)
    }
}
