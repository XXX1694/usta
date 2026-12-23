use std::collections::{HashMap, HashSet};

use super::graph::{BEYOND, Graph, place};
use super::refs::{NameKind, Refs};

const LOCAL: u8 = 1;
const SERVER: u8 = 2;
const HEAD: u8 = 4;
const UPSTREAM: u8 = 8;
const COUNTED: usize = 999;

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

pub(super) fn standings(graph: &Graph, refs: &Refs) -> (Vec<Standing>, Option<Distance>) {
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
        mark(head, LOCAL | HEAD);
    }
    if let Some(upstream) = refs.upstream {
        mark(upstream, UPSTREAM);
    }
    let mut distance = Distance::default();
    for at in 0..reached.len() {
        let here = reached[at];
        for parent in graph.parents(super::graph::row(at)) {
            if *parent != BEYOND {
                reached[place(*parent)] |= here;
            }
        }
        match here & (HEAD | UPSTREAM) {
            HEAD => distance.ahead += 1,
            UPSTREAM => distance.behind += 1,
            _ => {}
        }
    }
    let has_server = refs.has_server();
    let standings = reached
        .into_iter()
        .map(|sign| match sign & (LOCAL | SERVER) {
            LOCAL if has_server => Standing::OnlyHere,
            SERVER => Standing::OnlyThere,
            _ => Standing::Shared,
        })
        .collect();
    (standings, refs.upstream.and(refs.head).map(|_| distance))
}

pub(super) fn apart(graph: &Graph, refs: &Refs, standings: &[Standing]) -> HashMap<u32, u32> {
    let mut counts = HashMap::new();
    for tip in refs.tips().filter_map(|id| graph.row_of(id)) {
        if standings[place(tip)] != Standing::Shared && !counts.contains_key(&tip) {
            counts.insert(tip, reach(graph, tip, standings));
        }
    }
    counts
}

fn reach(graph: &Graph, tip: u32, standings: &[Standing]) -> u32 {
    let own = standings[place(tip)];
    let mut seen = HashSet::from([tip]);
    let mut waiting = vec![tip];
    while let Some(at) = waiting.pop() {
        for parent in graph.parents(at).iter().filter(|parent| **parent != BEYOND) {
            if seen.len() < COUNTED && standings[place(*parent)] == own && seen.insert(*parent) {
                waiting.push(*parent);
            }
        }
    }
    super::graph::row(seen.len())
}
