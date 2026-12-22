use super::Plan;
use super::cells::{Cells, Holds};

const CROSSING: f32 = 420.0;
const THROUGH: f32 = 700.0;
const DETOUR: f32 = 160.0;
const LEAN: f32 = 0.4;

pub(super) struct Judge<'a> {
    cells: &'a Cells,
    half: Vec<f32>,
    gap: f32,
    by_row: Vec<Vec<usize>>,
    pens_by_channel: Vec<Vec<usize>>,
    within: Vec<Vec<bool>>,
}

impl<'a> Judge<'a> {
    pub(super) fn new(plan: &Plan, cells: &'a Cells) -> Self {
        let half = cells
            .cells
            .iter()
            .map(|cell| match cell.holds {
                Holds::Item(item) => plan.items[item].extent.across / 2.0,
                Holds::Lane(_) => plan.gaps.lane / 2.0,
            })
            .collect();
        let by_row = (0..cells.rows)
            .map(|row| {
                (0..cells.cells.len())
                    .filter(|cell| cells.cells[*cell].covers(row))
                    .collect()
            })
            .collect();
        let pens_by_channel = (0..cells.rows)
            .map(|row| {
                (0..plan.pens.len())
                    .filter(|pen| cells.pens[*pen].0 <= row && cells.pens[*pen].1 > row)
                    .collect()
            })
            .collect();
        let within = (0..plan.pens.len())
            .map(|pen| {
                cells
                    .cells
                    .iter()
                    .map(|cell| cell.chain.contains(&pen))
                    .collect()
            })
            .collect();
        Self {
            cells,
            half,
            gap: plan.gaps.item,
            by_row,
            pens_by_channel,
            within,
        }
    }

    pub(super) fn cost(&self, at: &[usize]) -> f32 {
        let cells = self.cells;
        let mut sum = 0.0;
        for (channel, steps) in cells.steps.iter().enumerate() {
            let steps: Vec<_> = steps
                .iter()
                .filter(|step| cells.goes_beside(&cells.runs[step.run], at).is_none())
                .collect();
            for (ix, one) in steps.iter().enumerate() {
                for other in &steps[ix + 1..] {
                    let over = at[one.upper].cmp(&at[other.upper]);
                    let under = at[one.lower].cmp(&at[other.lower]);
                    if over.is_ne() && under.is_ne() && over != under {
                        sum += CROSSING;
                    }
                }
                for pen in &self.pens_by_channel[channel] {
                    if self.goes_through(*pen, one.upper, one.lower, at) {
                        sum += THROUGH;
                    }
                }
            }
        }
        sum += self.beside(at);
        sum + self.length(at)
    }

    fn goes_through(&self, pen: usize, one: usize, other: usize, at: &[usize]) -> bool {
        let within = &self.within[pen];
        if within[one] || within[other] {
            return false;
        }
        let (low, high) = (at[one].min(at[other]), at[one].max(at[other]));
        within
            .iter()
            .position(|inside| *inside)
            .is_some_and(|member| (low..high).contains(&at[member]))
    }

    fn beside(&self, at: &[usize]) -> f32 {
        let runs = self.cells.runs.iter().filter(|run| run.is_back);
        runs.filter(|run| run.lane.is_some())
            .map(|run| {
                if self.cells.goes_beside(run, at).is_some() {
                    0.0
                } else {
                    DETOUR
                }
            })
            .sum()
    }

    fn length(&self, at: &[usize]) -> f32 {
        let mut centre = vec![(0.0f32, 0.0f32); at.len()];
        for row in &self.by_row {
            let mut here = row.clone();
            here.sort_unstable_by_key(|cell| at[*cell]);
            let whole: f32 = here
                .iter()
                .map(|cell| self.half[*cell] * 2.0 + self.gap)
                .sum();
            let mut x = -whole / 2.0;
            for cell in here {
                let half = self.half[cell] + self.gap / 2.0;
                x += half;
                centre[cell].0 += x;
                centre[cell].1 += 1.0;
                x += half;
            }
        }
        let middle = |cell: usize| centre[cell].0 / centre[cell].1.max(1.0);
        let steps = self.cells.steps.iter().flatten();
        LEAN * steps
            .map(|step| (middle(step.upper) - middle(step.lower)).abs())
            .sum::<f32>()
    }
}
