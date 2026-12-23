use super::cells::Cells;
use super::place::Across;
use super::slots::Slots;

const NEAR: f32 = 8.0;
const TOUCHES: f32 = 3.0;
const JOINED: u32 = 60;
const TOUCHED: u32 = 12;

#[derive(Clone, Copy, Debug)]
pub(super) struct Wire {
    pub run: usize,
    pub top: f32,
    pub bottom: f32,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Channel {
    pub wires: Vec<Wire>,
    pub level: Vec<usize>,
    pub levels: usize,
}

#[derive(Debug)]
struct Net {
    wires: Vec<usize>,
    low: f32,
    high: f32,
}

pub(super) fn channels(cells: &Cells, slots: &Slots, across: &Across) -> Vec<Channel> {
    (0..cells.steps.len())
        .map(|channel| wired(cells, slots, across, channel))
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Key {
    Upper(usize, i32),
    Lower(usize, i32),
    Alone(usize),
}

fn wired(cells: &Cells, slots: &Slots, across: &Across, channel: usize) -> Channel {
    let steps: Vec<_> = cells.steps[channel]
        .iter()
        .filter(|step| slots.runs[step.run].beside.is_none())
        .collect();
    let mut wires = Vec::new();
    let mut ends = Vec::new();
    for step in &steps {
        let (run, slot) = (&cells.runs[step.run], &slots.runs[step.run]);
        let from_item = step.upper == run.upper;
        let to_item = step.lower == run.lower;
        wires.push(Wire {
            run: step.run,
            top: across.cell[step.upper] + if from_item { slot.upper } else { 0.0 },
            bottom: across.cell[step.lower] + if to_item { slot.lower } else { 0.0 },
        });
        ends.push((
            (from_item && !run.is_back).then_some(step.upper),
            (to_item && !run.is_back).then_some(step.lower),
        ));
    }
    let same = |one: f32, other: f32| (one - other).abs() < 0.5;
    let shares_top = |ix: usize| {
        (0..wires.len()).any(|other| {
            other != ix
                && ends[ix].0.is_some()
                && ends[other].0 == ends[ix].0
                && same(wires[other].top, wires[ix].top)
        })
    };
    let shares_bottom = |ix: usize| {
        (0..wires.len()).any(|other| {
            other != ix
                && ends[ix].1.is_some()
                && ends[other].1 == ends[ix].1
                && same(wires[other].bottom, wires[ix].bottom)
        })
    };
    let keys: Vec<Key> = (0..wires.len())
        .map(|ix| match ends[ix] {
            (Some(upper), _) if shares_top(ix) => Key::Upper(upper, wires[ix].top.round() as i32),
            (_, Some(lower)) if shares_bottom(ix) => {
                Key::Lower(lower, wires[ix].bottom.round() as i32)
            }
            _ => Key::Alone(ix),
        })
        .collect();
    let mut nets: Vec<(Key, Net)> = Vec::new();
    for (ix, key) in keys.iter().enumerate() {
        let wire = &wires[ix];
        let (low, high) = (wire.top.min(wire.bottom), wire.top.max(wire.bottom));
        match nets.iter_mut().find(|(known, _)| known == key) {
            Some((_, net)) => {
                net.wires.push(ix);
                net.low = net.low.min(low);
                net.high = net.high.max(high);
            }
            None => nets.push((
                *key,
                Net {
                    wires: vec![ix],
                    low,
                    high,
                },
            )),
        }
    }
    let nets: Vec<Net> = nets
        .into_iter()
        .map(|(_, net)| net)
        .filter(|net| net.high - net.low >= 0.5)
        .collect();
    let order = ordered(&nets, &wires);
    let mut level_of = vec![0; nets.len()];
    for (place, net) in order.iter().enumerate() {
        level_of[*net] = order[..place]
            .iter()
            .filter(|other| overlap(&nets[*net], &nets[**other]))
            .map(|other| level_of[*other] + 1)
            .max()
            .unwrap_or(0);
    }
    let mut level = vec![0; wires.len()];
    for (net, own) in nets.iter().zip(&level_of) {
        for wire in &net.wires {
            level[*wire] = *own;
        }
    }
    Channel {
        wires,
        level,
        levels: level_of.iter().max().map_or(0, |last| last + 1),
    }
}

fn overlap(one: &Net, other: &Net) -> bool {
    one.low < other.high + NEAR && other.low < one.high + NEAR
}

fn above(one: &Net, other: &Net, wires: &[Wire]) -> u32 {
    let meets = |x: f32, net: &Net| {
        if x > net.low + TOUCHES && x < net.high - TOUCHES {
            1
        } else if (x - net.low).abs() <= TOUCHES || (x - net.high).abs() <= TOUCHES {
            TOUCHED
        } else {
            0
        }
    };
    let mut sum = 0;
    for wire in &one.wires {
        sum += meets(wires[*wire].bottom, other);
        for hanging in &other.wires {
            if (wires[*wire].bottom - wires[*hanging].top).abs() <= TOUCHES {
                sum += JOINED;
            }
        }
    }
    for wire in &other.wires {
        sum += meets(wires[*wire].top, one);
    }
    sum
}

fn ordered(nets: &[Net], wires: &[Wire]) -> Vec<usize> {
    let count = nets.len();
    let mut order: Vec<usize> = (0..count).collect();
    order.sort_by(|one, other| {
        let wide = |net: &usize| nets[*net].high - nets[*net].low;
        wide(one).total_cmp(&wide(other))
    });
    let cost: Vec<Vec<u32>> = (0..count)
        .map(|one| {
            (0..count)
                .map(|other| {
                    if one != other && overlap(&nets[one], &nets[other]) {
                        above(&nets[one], &nets[other], wires)
                    } else {
                        0
                    }
                })
                .collect()
        })
        .collect();
    let whole = |order: &[usize]| -> u32 {
        order
            .iter()
            .enumerate()
            .map(|(at, one)| {
                order[at + 1..]
                    .iter()
                    .map(|other| cost[*one][*other])
                    .sum::<u32>()
            })
            .sum()
    };
    let mut best = whole(&order);
    for _ in 0..count {
        let before = best;
        for from in 0..count {
            for to in 0..count {
                if from == to {
                    continue;
                }
                let mut tried = order.clone();
                let net = tried.remove(from);
                tried.insert(to, net);
                let now = whole(&tried);
                if now < best {
                    best = now;
                    order = tried;
                }
            }
        }
        if best == before {
            break;
        }
    }
    order
}
