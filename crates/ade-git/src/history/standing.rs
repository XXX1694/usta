use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use super::graph::{BEYOND, Graph, place, row};
use super::refs::{NameKind, Refs};

const LOCAL: u8 = 1;
const SERVER: u8 = 2;
const HERE: u8 = 1;
const THERE: u8 = 2;
const BOTH: u8 = HERE | THERE;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Standing {
    #[default]
    Shared,
    OnlyHere,
    OnlyThere,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Distance {
    pub ahead: u32,
    pub behind: u32,
}

pub(super) fn standings(graph: &Graph, refs: &Refs) -> Vec<Standing> {
    let mut reached = vec![0u8; graph.len()];
    let mut mark = |id, sign: u8| {
        if let Some(at) = graph.row_of(id) {
            reached[place(at)] |= sign;
        }
    };
    for name in &refs.names {
        match name.kind {
            NameKind::Branch | NameKind::Detached => mark(name.at, LOCAL),
            NameKind::Server => mark(name.at, SERVER),
            NameKind::Tag => {}
        }
    }
    if let Some(head) = refs.head {
        mark(head, LOCAL);
    }
    for at in 0..reached.len() {
        let here = reached[at];
        for parent in graph.parents(row(at)) {
            if *parent != BEYOND {
                reached[place(*parent)] |= here;
            }
        }
    }
    let has_server = refs.has_server();
    reached
        .into_iter()
        .map(|sign| match sign {
            LOCAL if has_server => Standing::OnlyHere,
            SERVER => Standing::OnlyThere,
            _ => Standing::Shared,
        })
        .collect()
}

pub(super) fn distance(graph: &Graph, here: u32, there: u32) -> Distance {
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
        for parent in graph.parents(at).iter().filter(|at| **at != BEYOND) {
            meet(*parent, sign, &mut signs, &mut waiting, &mut apart);
        }
    }
    distance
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
