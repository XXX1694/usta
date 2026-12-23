use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

use super::commit::CommitId;
use super::graph::{BEYOND, Graph, place, row};
use super::refs::{NameKind, Refs, is_of_origin};

const LOCAL: u8 = 1;
const SERVER: u8 = 2;
const ORIGIN: u8 = 4;
const HERE: u8 = 1;
const THERE: u8 = 2;
const BOTH: u8 = HERE | THERE;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Standing {
    #[default]
    Shared,
    OnlyHere,
    OnlyThere,
    Untold,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Distance {
    pub ahead: u32,
    pub behind: u32,
}

pub(super) struct Reached {
    signs: Vec<u8>,
    has_server: bool,
    beyond_a_gap: HashSet<u32>,
}

impl Reached {
    pub(super) fn standing(&self, at: usize) -> Standing {
        let sign = self.signs.get(at).copied().unwrap_or_default();
        match sign & (LOCAL | SERVER) {
            _ if !self.has_server => Standing::Shared,
            LOCAL if self.beyond_a_gap.contains(&row(at)) => Standing::Untold,
            LOCAL => Standing::OnlyHere,
            SERVER => Standing::OnlyThere,
            0 => Standing::Untold,
            _ => Standing::Shared,
        }
    }

    pub(super) fn is_on_origin(&self, at: usize) -> bool {
        self.signs.get(at).is_some_and(|sign| sign & ORIGIN != 0)
    }
}

pub(super) fn reached(graph: &Graph, refs: &Refs, beyond_a_gap: &HashSet<CommitId>) -> Reached {
    let mut signs = vec![0u8; graph.len()];
    let mut mark = |id, sign: u8| {
        if let Some(at) = graph.row_of(id) {
            signs[place(at)] |= sign;
        }
    };
    for name in &refs.names {
        match name.kind {
            NameKind::Branch | NameKind::Detached => mark(name.at, LOCAL),
            NameKind::Server if is_of_origin(&name.text) => mark(name.at, SERVER | ORIGIN),
            NameKind::Server => mark(name.at, SERVER),
            NameKind::Tag => {}
        }
    }
    if let Some(head) = refs.head {
        mark(head, LOCAL);
    }
    for at in 0..signs.len() {
        let here = signs[at];
        for parent in graph.parents(row(at)) {
            if *parent != BEYOND {
                signs[place(*parent)] |= here;
            }
        }
    }
    Reached {
        signs,
        has_server: refs.has_server(),
        beyond_a_gap: beyond_a_gap
            .iter()
            .filter_map(|id| graph.row_of(*id))
            .collect(),
    }
}

pub(super) fn distance(graph: &Graph, here: u32, there: u32) -> Option<Distance> {
    let mut distance = Distance::default();
    let mut signs: HashMap<u32, u8> = HashMap::new();
    let mut waiting = BinaryHeap::new();
    let mut apart = 0usize;
    for (at, sign) in [(here, HERE), (there, THERE)] {
        meet(at, sign, &mut signs, &mut waiting, &mut apart);
    }
    while apart > 0 {
        let Some(Reverse(at)) = waiting.pop() else {
            break;
        };
        let sign = signs.remove(&at).unwrap_or(BOTH);
        match sign {
            HERE => distance.ahead += 1,
            THERE => distance.behind += 1,
            _ => {}
        }
        if sign != BOTH {
            apart -= 1;
        }
        for parent in graph.parents(at) {
            if *parent == BEYOND {
                if sign != BOTH {
                    return None;
                }
                continue;
            }
            meet(*parent, sign, &mut signs, &mut waiting, &mut apart);
        }
    }
    Some(distance)
}

fn meet(
    at: u32,
    sign: u8,
    signs: &mut HashMap<u32, u8>,
    waiting: &mut BinaryHeap<Reverse<u32>>,
    apart: &mut usize,
) {
    let known = signs.get(&at).copied();
    if known.is_none() {
        waiting.push(Reverse(at));
    }
    let was_apart = known.is_some_and(|known| known != BOTH);
    let now = known.unwrap_or_default() | sign;
    signs.insert(at, now);
    match (was_apart, now != BOTH) {
        (false, true) => *apart += 1,
        (true, false) => *apart -= 1,
        _ => {}
    }
}
