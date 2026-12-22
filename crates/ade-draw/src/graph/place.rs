use super::cells::Cells;
use super::centre;
use super::simplex::{Span, settle};
use super::slots::Slots;
use super::{Plan, rows::chain};

const TIE: i32 = 8;
const CHAIN: i32 = 20;
const LANE: i32 = 12;
const BESIDE: i32 = 3;
const LANE_AIR: f32 = 6.0;

#[derive(Clone, Debug, Default)]
pub(super) struct Across {
    pub cell: Vec<f32>,
    pub pen: Vec<(f32, f32)>,
}

struct Token {
    at: usize,
    chain: Vec<usize>,
    left: (usize, f32),
    right: (usize, f32),
    is_lane: bool,
}

pub(super) struct Tie {
    pub upper: usize,
    pub lower: usize,
    pub upper_offset: f32,
    pub lower_offset: f32,
    pub pull: i32,
}

pub(super) struct Spans {
    pub spans: Vec<Span>,
    cells: usize,
}

impl Spans {
    fn low(&self, pen: usize) -> usize {
        self.cells + pen * 2
    }

    fn high(&self, pen: usize) -> usize {
        self.cells + pen * 2 + 1
    }

    fn apart(&mut self, from: (usize, f32), to: (usize, f32), gap: f32) {
        let least = (from.1 + gap - to.1).ceil() as i32;
        self.spans.push(Span::apart(from.0, to.0, least));
    }
}

pub(super) fn place(plan: &Plan, cells: &Cells, at: &[usize], slots: &Slots) -> Across {
    let spans = demands(plan, cells, at, slots);
    let ties = ties(cells, slots);
    let count = cells.cells.len() + plan.pens.len() * 2;
    let mut all = spans.spans.clone();
    for pen in 0..plan.pens.len() {
        all.push(Span::apart(spans.low(pen), spans.high(pen), 0).pulling(1));
    }
    for (ix, tie) in ties.iter().enumerate() {
        let lean = (tie.lower_offset - tie.upper_offset).round() as i32;
        all.push(Span::apart(count + ix, tie.upper, lean.max(0)).pulling(tie.pull));
        all.push(Span::apart(count + ix, tie.lower, (-lean).max(0)).pulling(tie.pull));
    }
    let settled = settle(count + ties.len(), &all).unwrap_or_else(|| vec![0; count]);
    let mut across: Vec<f32> = settled[..count].iter().map(|x| *x as f32).collect();
    centre::straighten(&mut across, &spans.spans, &ties);
    centre::centre(&mut across, cells, &spans.spans, &ties);
    let mut across = Across {
        cell: across[..cells.cells.len()].to_vec(),
        pen: (0..plan.pens.len())
            .map(|pen| (across[spans.low(pen)], across[spans.high(pen)]))
            .collect(),
    };
    fit_pens(plan, cells, slots, &mut across);
    across
}

fn demands(plan: &Plan, cells: &Cells, at: &[usize], slots: &Slots) -> Spans {
    let mut spans = Spans {
        spans: Vec::new(),
        cells: cells.cells.len(),
    };
    for (ix, cell) in cells.cells.iter().enumerate() {
        if let Some(pen) = cell.chain.last() {
            let room = plan.pens[*pen].room;
            let (low, high) = (spans.low(*pen), spans.high(*pen));
            spans.apart((low, 0.0), (ix, -slots.before[ix]), room.before);
            spans.apart((ix, slots.after[ix]), (high, 0.0), room.after);
        }
    }
    for (ix, pen) in plan.pens.iter().enumerate() {
        let (low, high) = (spans.low(ix), spans.high(ix));
        spans.apart((low, 0.0), (high, 0.0), pen.least.across);
        if let Some(parent) = pen.parent {
            let room = plan.pens[parent].room;
            let (outer_low, outer_high) = (spans.low(parent), spans.high(parent));
            spans.apart((outer_low, 0.0), (low, 0.0), room.before);
            spans.apart((high, 0.0), (outer_high, 0.0), room.after);
        }
    }
    for row in 0..cells.rows {
        let tokens = tokens(plan, cells, at, slots, row, &spans);
        for pair in tokens.windows(2) {
            let [one, other] = pair else {
                continue;
            };
            let shared = one
                .chain
                .iter()
                .zip(&other.chain)
                .take_while(|(one, other)| one == other)
                .count();
            let (closes, opens) = (one.chain.get(shared), other.chain.get(shared));
            let from = closes.map_or(one.right, |pen| (spans.high(*pen), 0.0));
            let to = opens.map_or(other.left, |pen| (spans.low(*pen), 0.0));
            let is_lane = |token: &Token, pen: Option<&usize>| token.is_lane && pen.is_none();
            let gap = match (is_lane(one, closes), is_lane(other, opens)) {
                (false, false) => plan.gaps.item,
                (true, true) => 0.0,
                _ => LANE_AIR,
            };
            spans.apart(from, to, gap);
        }
    }
    spans
}

fn tokens(
    plan: &Plan,
    cells: &Cells,
    at: &[usize],
    slots: &Slots,
    row: usize,
    spans: &Spans,
) -> Vec<Token> {
    let here = cells.in_row(row, at);
    let mut tokens: Vec<Token> = here
        .iter()
        .map(|cell| Token {
            at: at[*cell],
            chain: cells.cells[*cell].chain.clone(),
            left: (*cell, -slots.before[*cell]),
            right: (*cell, slots.after[*cell]),
            is_lane: !cells.cells[*cell].is_item(),
        })
        .collect();
    for pen in 0..plan.pens.len() {
        let (first, last) = cells.pens[pen];
        let is_empty = !here
            .iter()
            .any(|cell| cells.cells[*cell].chain.contains(&pen));
        let member = (0..cells.cells.len()).find(|cell| cells.cells[*cell].chain.contains(&pen));
        if is_empty
            && (first..=last).contains(&row)
            && let Some(member) = member
        {
            tokens.push(Token {
                at: at[member],
                chain: chain(plan, plan.pens[pen].parent),
                left: (spans.low(pen), 0.0),
                right: (spans.high(pen), 0.0),
                is_lane: false,
            });
        }
    }
    tokens.sort_by_key(|token| token.at);
    tokens
}

fn ties(cells: &Cells, slots: &Slots) -> Vec<Tie> {
    let mut leaving = vec![0; cells.cells.len()];
    let mut coming = vec![0; cells.cells.len()];
    for run in &cells.runs {
        leaving[run.upper] += 1;
        coming[run.lower] += 1;
    }
    let mut ties = Vec::new();
    for step in cells.steps.iter().flatten() {
        let run = &cells.runs[step.run];
        let slot = &slots.runs[step.run];
        if slot.beside.is_some() {
            ties.push(Tie {
                upper: step.upper,
                lower: step.lower,
                upper_offset: 0.0,
                lower_offset: 0.0,
                pull: BESIDE,
            });
            continue;
        }
        let is_shared = coming[run.lower] > 1 && leaving[run.upper] == 1;
        let lean = if is_shared { -1 } else { 1 };
        let is_chain = leaving[run.upper] == 1 && coming[run.lower] == 1;
        ties.push(Tie {
            upper: step.upper,
            lower: step.lower,
            upper_offset: if step.upper == run.upper {
                slot.upper
            } else {
                0.0
            },
            lower_offset: if step.lower == run.lower {
                slot.lower
            } else {
                0.0
            },
            pull: match (run.lane.is_some(), is_chain) {
                (true, _) if step.lower == run.lower => LANE + lean,
                (true, _) => LANE,
                (false, true) => CHAIN,
                (false, false) => TIE,
            },
        });
    }
    ties
}

fn fit_pens(plan: &Plan, cells: &Cells, slots: &Slots, across: &mut Across) {
    let mut deepest: Vec<usize> = (0..plan.pens.len()).collect();
    deepest.sort_by_key(|pen| std::cmp::Reverse(chain(plan, Some(*pen)).len()));
    for pen in deepest {
        let room = plan.pens[pen].room;
        let (mut low, mut high) = (f32::MAX, f32::MIN);
        for (ix, cell) in cells.cells.iter().enumerate() {
            if cell.chain.last() == Some(&pen) {
                low = low.min(across.cell[ix] - slots.before[ix]);
                high = high.max(across.cell[ix] + slots.after[ix]);
            }
        }
        for (inner, spec) in plan.pens.iter().enumerate() {
            if spec.parent == Some(pen) {
                low = low.min(across.pen[inner].0);
                high = high.max(across.pen[inner].1);
            }
        }
        if low > high {
            continue;
        }
        let (kept_low, kept_high) = across.pen[pen];
        let (low, high) = (low - room.before, high + room.after);
        let lack = (plan.pens[pen].least.across - (high - low)).max(0.0);
        let high = (high + lack).min(kept_high.max(high));
        let low = if high - low < plan.pens[pen].least.across {
            kept_low.min(low)
        } else {
            low
        };
        across.pen[pen] = (low, high);
    }
}
