use super::cells::{Cells, Run};
use super::nets::{Channel, channels};
use super::place::Across;
use super::slots::{LABEL_AIR, LOOP_REACH, Slots, Written, side_offset};
use super::{Laid, Plan, Route};
use crate::shape::{Area, Point};

const LEAD: f32 = 9.0;

struct Bands {
    top: Vec<f32>,
    along: Vec<f32>,
    under: Vec<f32>,
    tracks: Vec<f32>,
    over: Vec<f32>,
    pitch: f32,
    whole: f32,
}

pub(super) fn route(
    plan: &Plan,
    cells: &Cells,
    at: &[usize],
    slots: &Slots,
    across: &Across,
) -> Laid {
    let channels = channels(cells, slots, across);
    let bands = bands(plan, cells, slots, &channels);
    let items: Vec<Area> = plan
        .items
        .iter()
        .enumerate()
        .map(|(ix, item)| {
            let row = cells.cells[ix].first;
            let centre = Point::new(across.cell[ix], bands.top[row] + bands.along[row] / 2.0);
            let along = if item.rigid {
                item.extent.along
            } else {
                bands.along[row]
            };
            Area::around(centre, slots.wide[ix], along)
        })
        .collect();
    let pens = (0..plan.pens.len())
        .map(|pen| {
            let (first, last) = cells.pens[pen];
            let top = bands.top[first] - opening(plan, cells, pen);
            let bottom = bands.top[last] + bands.along[last] + closing(plan, cells, pen);
            let (low, high) = across.pen[pen];
            Area::new(low, top, high - low, bottom - top)
        })
        .collect();
    let mut laid = Laid {
        items,
        pens,
        routes: vec![Route::default(); plan.links.len()],
        ..Laid::default()
    };
    let sides = Sides::of(cells, slots, at);
    for (ix, run) in cells.runs.iter().enumerate() {
        let mut points = match slots.runs[ix].beside {
            Some(is_after) => beside(&laid.items, run, across, is_after, sides.offsets(ix)),
            None => through(cells, ix, slots, across, &channels, &bands, &laid.items),
        };
        let label = label_at(plan, cells, ix, slots, across, &bands, &points);
        if run.is_back && slots.runs[ix].beside.is_none() {
            points.reverse();
        }
        laid.routes[run.link] = Route { points, label };
    }
    for (link, starts) in &slots.loops {
        let item = plan.links[*link].from;
        let label = plan.links[*link].label.map(|label| label.across);
        let x = across.cell[item] + starts;
        laid.routes[*link] = turned_back(&laid.items[item], x, label);
    }
    finish(plan, laid, bands.whole)
}

fn opening(plan: &Plan, cells: &Cells, pen: usize) -> f32 {
    let inner =
        plan.pens.iter().enumerate().filter(|(ix, inner)| {
            inner.parent == Some(pen) && cells.pens[*ix].0 == cells.pens[pen].0
        });
    plan.pens[pen].room.over
        + inner
            .map(|(ix, _)| opening(plan, cells, ix))
            .fold(0.0, f32::max)
}

fn closing(plan: &Plan, cells: &Cells, pen: usize) -> f32 {
    let inner =
        plan.pens.iter().enumerate().filter(|(ix, inner)| {
            inner.parent == Some(pen) && cells.pens[*ix].1 == cells.pens[pen].1
        });
    plan.pens[pen].room.under
        + inner
            .map(|(ix, _)| closing(plan, cells, ix))
            .fold(0.0, f32::max)
}

fn bands(plan: &Plan, cells: &Cells, slots: &Slots, channels: &[Channel]) -> Bands {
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

fn lane_row(cells: &Cells, run: &Run) -> usize {
    let lane = run.lane.map(|lane| &cells.cells[lane]);
    lane.map_or(0, |lane| (lane.first + lane.last) / 2)
}

fn through(
    cells: &Cells,
    ix: usize,
    slots: &Slots,
    across: &Across,
    channels: &[Channel],
    bands: &Bands,
    items: &[Area],
) -> Vec<Point> {
    let run = &cells.runs[ix];
    let slot = &slots.runs[ix];
    let (first, last) = (cells.cells[run.upper].first, cells.cells[run.lower].first);
    let start = across.cell[run.upper] + slot.upper;
    let end = across.cell[run.lower] + slot.lower;
    let mut points = vec![Point::new(start, items[run.upper].bottom())];
    let mut x = start;
    let channels_used = match run.lane {
        Some(_) => vec![first, last - 1],
        None => vec![first],
    };
    for channel in channels_used {
        let wires = &channels[channel];
        let Some(at) = wires.wires.iter().position(|wire| wire.run == ix) else {
            continue;
        };
        let wire = wires.wires[at];
        if (wire.top - wire.bottom).abs() < 0.5 {
            continue;
        }
        let y = bands.tracks[channel] + bands.pitch * wires.level[at] as f32;
        points.push(Point::new(x, y));
        points.push(Point::new(wire.bottom, y));
        x = wire.bottom;
    }
    points.push(Point::new(end, items[run.lower].y));
    points
}

fn beside(
    items: &[Area],
    run: &Run,
    across: &Across,
    is_after: bool,
    (leaves, comes): (f32, f32),
) -> Vec<Point> {
    let x = run.lane.map_or(0.0, |lane| across.cell[lane]);
    let edge = |item: usize| {
        if is_after {
            items[item].right()
        } else {
            items[item].x
        }
    };
    let from = items[run.lower].centre().y + leaves;
    let to = items[run.upper].centre().y + comes;
    vec![
        Point::new(edge(run.lower), from),
        Point::new(x, from),
        Point::new(x, to),
        Point::new(edge(run.upper), to),
    ]
}

struct Sides {
    ends: Vec<((usize, bool), usize, f32)>,
}

impl Sides {
    fn of(cells: &Cells, slots: &Slots, at: &[usize]) -> Self {
        let mut ends = Vec::new();
        for (ix, run) in cells.runs.iter().enumerate() {
            if let (Some(is_after), Some(lane)) = (slots.runs[ix].beside, run.lane) {
                let reach = at[lane].abs_diff(at[run.upper]) as f32;
                ends.push(((run.lower, is_after), ix, reach));
                ends.push(((run.upper, is_after), ix, -reach));
            }
        }
        ends.sort_by(|one, other| one.2.total_cmp(&other.2));
        Self { ends }
    }

    fn offset(&self, item: usize, is_after: bool, run: usize) -> f32 {
        let here: Vec<usize> = self
            .ends
            .iter()
            .filter(|(side, _, _)| *side == (item, is_after))
            .map(|(_, run, _)| *run)
            .collect();
        let place = here.iter().position(|known| *known == run).unwrap_or(0);
        side_offset(place, here.len().max(1))
    }

    fn offsets(&self, run: usize) -> (f32, f32) {
        let mut found = self.ends.iter().filter(|(_, known, _)| *known == run);
        let (one, other) = (found.next(), found.next());
        let offset = |end: Option<&((usize, bool), usize, f32)>, is_lower: bool| {
            end.filter(|(_, _, reach)| (*reach >= 0.0) == is_lower)
                .map(|((item, is_after), run, _)| self.offset(*item, *is_after, *run))
        };
        let pick = |is_lower| {
            offset(one, is_lower)
                .or(offset(other, is_lower))
                .unwrap_or(0.0)
        };
        (pick(true), pick(false))
    }
}

fn label_at(
    plan: &Plan,
    cells: &Cells,
    ix: usize,
    slots: &Slots,
    across: &Across,
    bands: &Bands,
    points: &[Point],
) -> Option<Point> {
    let run = &cells.runs[ix];
    plan.links[run.link].label?;
    let (first, last) = (points.first()?, points.last()?);
    match slots.runs[ix].written {
        Written::Nowhere => None,
        Written::Lane => {
            let row = lane_row(cells, run);
            let x = across.cell[run.lane?];
            Some(Point::new(x, bands.top[row] + bands.along[row] / 2.0))
        }
        Written::Under => {
            let row = cells.cells[run.upper].first;
            Some(Point::new(first.x, bands.under[row]))
        }
        Written::Over => {
            let row = cells.cells[run.lower].first - 1;
            Some(Point::new(last.x, bands.over[row]))
        }
    }
}

fn turned_back(item: &Area, starts: f32, label: Option<f32>) -> Route {
    let (right, middle) = (item.right(), item.centre().y);
    let reach = starts + LOOP_REACH;
    let half = (item.height / 4.0).min(9.0) + (starts - right).max(0.0) / 16.0;
    let half = half.min(item.height / 2.0 - 1.0).max(3.0);
    Route {
        points: vec![
            Point::new(right, middle - half),
            Point::new(reach, middle - half),
            Point::new(reach, middle + half),
            Point::new(right, middle + half),
        ],
        label: label.map(|across| Point::new(reach + LABEL_AIR + across / 2.0, middle)),
    }
}

fn finish(plan: &Plan, mut laid: Laid, whole: f32) -> Laid {
    let labels = laid
        .routes
        .iter()
        .zip(&plan.links)
        .filter_map(|(route, link)| {
            let half = link.label?.across / 2.0;
            route.label.map(|at| [at.x - half, at.x + half])
        });
    let xs = laid
        .items
        .iter()
        .chain(&laid.pens)
        .flat_map(|area| [area.x, area.right()])
        .chain(
            laid.routes
                .iter()
                .flat_map(|route| route.points.iter().map(|point| point.x)),
        )
        .chain(labels.flatten());
    let (low, high) = xs.fold((f32::MAX, f32::MIN), |(low, high), x| {
        (low.min(x), high.max(x))
    });
    let shift = -low;
    for area in laid.items.iter_mut().chain(&mut laid.pens) {
        *area = area.moved(shift, 0.0);
    }
    for route in &mut laid.routes {
        for point in route.points.iter_mut().chain(&mut route.label) {
            *point = point.moved(shift, 0.0);
        }
        route.points = straightened(&route.points);
    }
    laid.across = high - low;
    laid.along = whole;
    laid.bends = laid
        .routes
        .iter()
        .map(|route| route.points.len().saturating_sub(2))
        .sum();
    laid
}

fn straightened(points: &[Point]) -> Vec<Point> {
    let mut kept: Vec<Point> = Vec::with_capacity(points.len());
    for point in points {
        if kept.last().is_some_and(|last| last.from(*point) < 0.25) {
            continue;
        }
        if let [.., before, last] = kept.as_slice() {
            let is_level = (before.y - last.y).abs() < 0.25 && (last.y - point.y).abs() < 0.25;
            let is_plumb = (before.x - last.x).abs() < 0.25 && (last.x - point.x).abs() < 0.25;
            if is_level || is_plumb {
                kept.pop();
            }
        }
        kept.push(*point);
    }
    kept
}
