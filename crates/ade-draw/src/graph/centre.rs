use std::collections::BTreeSet;

use super::cells::Cells;
use super::place::Tie;
use super::simplex::Span;

const ROUNDS: usize = 4;
const STRAIGHT: f32 = 0.6;

pub(super) fn centre(across: &mut [f32], cells: &Cells, spans: &[Span], ties: &[Tie]) {
    let count = cells.cells.len();
    let mut above = vec![Vec::new(); count];
    let mut below = vec![Vec::new(); count];
    for (ix, tie) in ties.iter().enumerate() {
        below[tie.upper].push(ix);
        above[tie.lower].push(ix);
    }
    let mut falling: Vec<usize> = (0..count).collect();
    falling.sort_by_key(|cell| cells.cells[*cell].first);
    for _ in 0..ROUNDS {
        for cell in falling.iter().rev() {
            gather(across, *cell, &below[*cell], spans, ties, (&above, &below));
        }
        for cell in &falling {
            gather(across, *cell, &above[*cell], spans, ties, (&above, &below));
        }
    }
}

pub(super) fn straighten(across: &mut [f32], spans: &[Span], ties: &[Tie]) {
    for _ in 0..ROUNDS {
        let mut moved = false;
        for ix in 0..ties.len() {
            let by = lean(across, &ties[ix]);
            if by.abs() < STRAIGHT {
                continue;
            }
            for (from, by) in [(ties[ix].upper, -by), (ties[ix].lower, by)] {
                let body = rigid(across, from, ix, ties);
                if body.contains(&ties[ix].upper) && body.contains(&ties[ix].lower) {
                    continue;
                }
                if fits(across, &body, by, spans) && gains(across, &body, by, ties) {
                    for cell in &body {
                        across[*cell] += by;
                    }
                    moved = true;
                    break;
                }
            }
        }
        if !moved {
            break;
        }
    }
}

fn rigid(across: &[f32], from: usize, without: usize, ties: &[Tie]) -> BTreeSet<usize> {
    let mut body = BTreeSet::from([from]);
    loop {
        let before = body.len();
        for (ix, tie) in ties.iter().enumerate() {
            let is_in = body.contains(&tie.upper) || body.contains(&tie.lower);
            if ix != without && is_in && lean(across, tie).abs() < STRAIGHT {
                body.extend([tie.upper, tie.lower]);
            }
        }
        if body.len() == before {
            return body;
        }
    }
}

fn fits(across: &[f32], body: &BTreeSet<usize>, by: f32, spans: &[Span]) -> bool {
    spans.iter().all(|span| {
        let slack = across[span.to] - across[span.from] - span.least as f32;
        match (body.contains(&span.from), body.contains(&span.to)) {
            (true, false) => slack - by > -0.01,
            (false, true) => slack + by > -0.01,
            _ => true,
        }
    })
}

fn gains(across: &[f32], body: &BTreeSet<usize>, by: f32, ties: &[Tie]) -> bool {
    let (mut cost, mut straight) = (0.0, 0i32);
    for tie in ties {
        let before = lean(across, tie);
        let after = match (body.contains(&tie.upper), body.contains(&tie.lower)) {
            (true, false) => before + by,
            (false, true) => before - by,
            _ => continue,
        };
        cost += (after.abs() - before.abs()) * tie.pull as f32;
        straight += i32::from(after.abs() < STRAIGHT) - i32::from(before.abs() < STRAIGHT);
    }
    cost < -0.5 || (cost < 0.5 && straight > 0)
}

type Near<'a> = (&'a [Vec<usize>], &'a [Vec<usize>]);

fn gather(
    across: &mut [f32],
    cell: usize,
    fork: &[usize],
    spans: &[Span],
    ties: &[Tie],
    (above, below): Near<'_>,
) {
    if fork.len() < 2 || above[cell].len() + below[cell].len() - fork.len() > 1 {
        return;
    }
    let body = body(across, cell, fork, ties, above, below);
    if let Some(by) = shift(across, &body, fork, spans, ties) {
        for cell in &body {
            across[*cell] += by;
        }
    }
}

fn lean(across: &[f32], tie: &Tie) -> f32 {
    (across[tie.upper] + tie.upper_offset) - (across[tie.lower] + tie.lower_offset)
}

fn body(
    across: &[f32],
    from: usize,
    fork: &[usize],
    ties: &[Tie],
    above: &[Vec<usize>],
    below: &[Vec<usize>],
) -> BTreeSet<usize> {
    let mut body = BTreeSet::from([from]);
    let mut open = vec![from];
    while let Some(cell) = open.pop() {
        for ix in above[cell].iter().chain(&below[cell]) {
            if fork.contains(ix) {
                continue;
            }
            let tie = &ties[*ix];
            let is_alone = below[tie.upper].len() == 1 || above[tie.lower].len() == 1;
            if is_alone && lean(across, tie).abs() < STRAIGHT {
                for next in [tie.upper, tie.lower] {
                    if body.insert(next) {
                        open.push(next);
                    }
                }
            }
        }
    }
    body
}

fn shift(
    across: &[f32],
    body: &BTreeSet<usize>,
    fork: &[usize],
    spans: &[Span],
    ties: &[Tie],
) -> Option<f32> {
    let (mut least, mut most) = (f32::MIN, f32::MAX);
    for span in spans {
        let slack = across[span.to] - across[span.from] - span.least as f32;
        match (body.contains(&span.from), body.contains(&span.to)) {
            (true, false) => most = most.min(slack),
            (false, true) => least = least.max(-slack),
            _ => {}
        }
    }
    let mut stops: Vec<(f32, i32)> = fork
        .iter()
        .map(|ix| &ties[*ix])
        .filter_map(
            |tie| match (body.contains(&tie.upper), body.contains(&tie.lower)) {
                (true, false) => Some((-lean(across, tie), tie.pull)),
                (false, true) => Some((lean(across, tie), tie.pull)),
                _ => None,
            },
        )
        .collect();
    stops.sort_by(|one, other| one.0.total_cmp(&other.0));
    let whole: i32 = stops.iter().map(|(_, pull)| pull).sum();
    let mut passed = 0;
    let mut middle = None;
    for (ix, (stop, pull)) in stops.iter().enumerate() {
        passed += pull;
        if passed * 2 >= whole {
            let next = stops.get(ix + 1).map_or(*stop, |(next, _)| *next);
            middle = Some(if passed * 2 == whole {
                (stop + next) / 2.0
            } else {
                *stop
            });
            break;
        }
    }
    let by = middle?.clamp(least.min(0.0), most.max(0.0)).round();
    (by != 0.0).then_some(by)
}
