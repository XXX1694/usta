use super::Plan;
use super::cells::{Cells, Run};
use super::nets::Channel;
use super::slots::{LABEL_AIR, Slots, Written};

const LEAD: f32 = 9.0;

pub(super) struct Bands {
    pub top: Vec<f32>,
    pub along: Vec<f32>,
    pub under: Vec<f32>,
    pub tracks: Vec<f32>,
    pub over: Vec<f32>,
    pub pitch: f32,
    pub whole: f32,
}

pub(super) fn opening(plan: &Plan, cells: &Cells, pen: usize) -> f32 {
    let inner =
        plan.pens.iter().enumerate().filter(|(ix, inner)| {
            inner.parent == Some(pen) && cells.pens[*ix].0 == cells.pens[pen].0
        });
    plan.pens[pen].room.over
        + inner
            .map(|(ix, _)| opening(plan, cells, ix))
            .fold(0.0, f32::max)
}

pub(super) fn closing(plan: &Plan, cells: &Cells, pen: usize) -> f32 {
    let inner =
        plan.pens.iter().enumerate().filter(|(ix, inner)| {
            inner.parent == Some(pen) && cells.pens[*ix].1 == cells.pens[pen].1
        });
    plan.pens[pen].room.under
        + inner
            .map(|(ix, _)| closing(plan, cells, ix))
            .fold(0.0, f32::max)
}

pub(super) fn bands(plan: &Plan, cells: &Cells, slots: &Slots, channels: &[Channel]) -> Bands {
    let rows = cells.rows;
    let mut along = vec![0.0f32; rows];
    for (ix, item) in plan.items.iter().enumerate() {
        let row = cells.cells[ix].first;
        along[row] = along[row].max(item.extent.along);
    }
    let (mut over, mut under) = (vec![0.0f32; rows], vec![0.0f32; rows]);
    for (link, _) in &slots.loops {
        let link = &plan.links[*link];
        let row = cells.cells[link.from].first;
        along[row] = along[row].max(link.label.map_or(0.0, |label| label.along));
    }
    for (ix, run) in cells.runs.iter().enumerate() {
        let Some(label) = plan.links[run.link].label else {
            continue;
        };
        let room = label.along + LABEL_AIR;
        match slots.runs[ix].written {
            Written::Over => {
                let channel = cells.cells[run.lower].first - 1;
                over[channel] = over[channel].max(room);
            }
            Written::Under => {
                let channel = cells.cells[run.upper].first;
                under[channel] = under[channel].max(room);
            }
            Written::Lane => {
                let row = lane_row(cells, run);
                along[row] = along[row].max(label.along);
            }
            Written::Nowhere => {}
        }
    }
    let widest = |row: usize, opens: bool| {
        (0..plan.pens.len())
            .filter(|pen| {
                let (first, last) = cells.pens[*pen];
                row == if opens { first } else { last }
            })
            .map(|pen| {
                if opens {
                    opening(plan, cells, pen)
                } else {
                    closing(plan, cells, pen)
                }
            })
            .fold(0.0, f32::max)
    };
    let gaps = plan.gaps;
    let mut bands = Bands {
        top: Vec::with_capacity(rows),
        tracks: Vec::with_capacity(rows),
        along,
        under: Vec::with_capacity(rows),
        over: Vec::with_capacity(rows),
        pitch: gaps.track,
        whole: 0.0,
    };
    let mut y = widest(0, true);
    for row in 0..rows {
        bands.top.push(y);
        y += bands.along[row] + widest(row, false);
        if row + 1 == rows {
            break;
        }
        let levels = channels[row].levels;
        let opens = widest(row + 1, true);
        let shaft = (gaps.shaft - opens).max(0.0);
        let is_labelled = over[row] > 0.0;
        let last = if is_labelled { gaps.stem } else { gaps.head };
        let wired = if levels > 0 {
            gaps.stem + gaps.track * (levels as f32 - 1.0) + last
        } else {
            0.0
        };
        let lead = if is_labelled && levels == 0 {
            LEAD
        } else {
            0.0
        };
        let zones = under[row] + over[row] + lead + if is_labelled { shaft } else { 0.0 };
        let spare = (gaps.row - wired - zones).max(0.0) / 2.0;
        bands.under.push(y + LABEL_AIR + under[row] / 2.0);
        y += under[row] + spare;
        if under[row] > 0.0 {
            y += LABEL_AIR;
        }
        bands.tracks.push(y + gaps.stem);
        y += wired + spare + lead;
        bands.over.push(y + over[row] / 2.0);
        y += over[row] + opens + if is_labelled { shaft } else { 0.0 };
    }
    bands.whole = y;
    bands
}

pub(super) fn lane_row(cells: &Cells, run: &Run) -> usize {
    let lane = run.lane.map(|lane| &cells.cells[lane]);
    lane.map_or(0, |lane| (lane.first + lane.last) / 2)
}
