use super::Plan;
use super::cells::{Cells, Holds, Run};

pub(super) const LABEL_AIR: f32 = 5.0;
const APART: f32 = 14.0;
const CORNER: f32 = 11.0;
const LOOP: f32 = 22.0;
const SIDE_APART: f32 = 12.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Written {
    #[default]
    Nowhere,
    Under,
    Over,
    Lane,
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Slot {
    pub upper: f32,
    pub lower: f32,
    pub written: Written,
    pub beside: Option<bool>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Slots {
    pub runs: Vec<Slot>,
    pub before: Vec<f32>,
    pub after: Vec<f32>,
    pub wide: Vec<f32>,
    pub loops: Vec<(usize, f32)>,
}

struct End {
    runs: Vec<usize>,
    half: f32,
    towards: f32,
}

fn label(plan: &Plan, run: &Run) -> Option<f32> {
    plan.links[run.link].label.map(|label| label.across)
}

pub(super) fn slots(plan: &Plan, cells: &Cells, at: &[usize]) -> Slots {
    let mut runs: Vec<Slot> = cells
        .runs
        .iter()
        .map(|run| Slot {
            beside: cells
                .goes_beside(run, at)
                .map(|lane| at[lane] > at[run.upper]),
            ..Slot::default()
        })
        .collect();
    let forward = |run: &&Run| !run.is_back;
    let leaving = |item: usize| {
        let runs = cells.runs.iter().filter(forward);
        runs.filter(|run| run.upper == item).count()
    };
    let coming = |item: usize| {
        let runs = cells.runs.iter().filter(forward);
        runs.filter(|run| run.lower == item).count()
    };
    let mut is_split = vec![false; runs.len()];
    for (ix, run) in cells.runs.iter().enumerate() {
        if label(plan, run).is_none() {
            continue;
        }
        runs[ix].written = if run.lane.is_some() {
            Written::Lane
        } else if run.is_back || coming(run.lower) == 1 {
            Written::Over
        } else if leaving(run.upper) == 1 {
            Written::Under
        } else {
            is_split[ix] = true;
            Written::Over
        };
    }
    let count = cells.cells.len();
    let (mut before, mut after) = (vec![0.0f32; count], vec![0.0f32; count]);
    for (ix, cell) in cells.cells.iter().enumerate() {
        let half = match cell.holds {
            Holds::Item(item) => plan.items[item].extent.across / 2.0,
            Holds::Lane(run) => label(plan, &cells.runs[run])
                .map_or(0.0, |label| label / 2.0 + LABEL_AIR)
                .max(plan.gaps.lane / 2.0),
        };
        (before[ix], after[ix]) = (half, half);
    }
    let mut wide: Vec<f32> = plan.items.iter().map(|item| item.extent.across).collect();
    for item in 0..plan.items.len() {
        if plan.items[item].rigid {
            continue;
        }
        for is_top in [false, true] {
            let ends = ends(plan, cells, at, &runs, &is_split, (item, is_top));
            for (end, offset) in ends.iter().zip(spread(&ends)) {
                for run in &end.runs {
                    if is_top {
                        runs[*run].lower = offset;
                    } else {
                        runs[*run].upper = offset;
                    }
                }
                wide[item] = wide[item].max((offset.abs() + CORNER) * 2.0);
                before[item] = before[item].max(end.half - offset);
                after[item] = after[item].max(end.half + offset);
            }
        }
        before[item] = before[item].max(wide[item] / 2.0);
        after[item] = after[item].max(wide[item] / 2.0);
    }
    let mut loops = Vec::new();
    for (ix, link) in plan.links.iter().enumerate() {
        if link.from == link.to {
            let label = link
                .label
                .map_or(0.0, |label| label.across + LABEL_AIR * 2.0);
            loops.push((ix, after[link.from]));
            after[link.from] += LOOP + label;
        }
    }
    Slots {
        runs,
        before,
        after,
        wide,
        loops,
    }
}

fn ends(
    plan: &Plan,
    cells: &Cells,
    at: &[usize],
    slots: &[Slot],
    is_split: &[bool],
    (item, is_top): (usize, bool),
) -> Vec<End> {
    let mut shared: [Option<End>; 2] = [None, None];
    let mut ends = Vec::new();
    for (ix, run) in cells.runs.iter().enumerate() {
        let own = if is_top { run.lower } else { run.upper };
        if own != item || slots[ix].beside.is_some() {
            continue;
        }
        let far = run
            .lane
            .unwrap_or(if is_top { run.upper } else { run.lower });
        let towards = at[far] as f32 - at[item] as f32;
        let is_here = slots[ix].written
            == if is_top {
                Written::Over
            } else {
                Written::Under
            };
        let half = if is_here {
            label(plan, run).map_or(0.0, |label| label / 2.0 + LABEL_AIR)
        } else {
            0.0
        };
        if run.is_back || (is_top && is_split[ix]) {
            let nudge = if run.is_back { 0.25 } else { 0.0 };
            ends.push(End {
                runs: vec![ix],
                half,
                towards: towards + nudge,
            });
            continue;
        }
        let heads = plan.links[run.link].heads;
        let is_met = if is_top { heads.1 } else { heads.0 };
        let main = shared[usize::from(is_met)].get_or_insert(End {
            runs: Vec::new(),
            half: 0.0,
            towards: 0.0,
        });
        let known = main.runs.len() as f32;
        main.towards = (main.towards * known + towards) / (known + 1.0);
        main.half = main.half.max(half);
        main.runs.push(ix);
    }
    ends.extend(shared.into_iter().flatten());
    ends.sort_by(|one, other| one.towards.total_cmp(&other.towards));
    ends
}

fn spread(ends: &[End]) -> Vec<f32> {
    let mut offsets = Vec::with_capacity(ends.len());
    let mut x = 0.0;
    for (ix, end) in ends.iter().enumerate() {
        if let Some(last) = ix.checked_sub(1).map(|last| &ends[last]) {
            x += (last.half + end.half).max(APART);
        }
        offsets.push(x);
    }
    let middle = x / 2.0;
    offsets
        .iter()
        .map(|offset| (offset - middle).round())
        .collect()
}

pub(super) fn side_offset(ix: usize, count: usize) -> f32 {
    (ix as f32 - (count as f32 - 1.0) / 2.0) * SIDE_APART
}

pub(super) const LOOP_REACH: f32 = LOOP - 6.0;

const NEARLY: f32 = 10.0;

pub(super) fn snap(plan: &Plan, cells: &Cells, slots: &mut Slots, across: &[f32]) {
    for (ix, run) in cells.runs.iter().enumerate() {
        let slot = slots.runs[ix];
        if run.lane.is_some() || slot.beside.is_some() {
            continue;
        }
        let by = (across[run.lower] + slot.lower) - (across[run.upper] + slot.upper);
        if by == 0.0 || by.abs() > NEARLY {
            continue;
        }
        let is_alone = |is_top: bool| {
            let end = |run: &Run| if is_top { run.lower } else { run.upper };
            !cells
                .runs
                .iter()
                .enumerate()
                .any(|(other, known)| other != ix && end(known) == end(run))
        };
        let half = label(plan, run).map_or(0.0, |label| label / 2.0 + LABEL_AIR);
        let (wide, before, after) = (&slots.wide, &slots.before, &slots.after);
        let reaches = |item: usize, offset: f32| {
            offset.abs() <= wide[item] / 2.0 - NEARLY
                && half - offset <= before[item]
                && half + offset <= after[item]
        };
        let moves_lower = is_alone(true) && reaches(run.lower, slot.lower - by);
        let moves_upper = is_alone(false) && reaches(run.upper, slot.upper + by);
        if moves_lower {
            slots.runs[ix].lower -= by;
        } else if moves_upper {
            slots.runs[ix].upper += by;
        }
    }
}
