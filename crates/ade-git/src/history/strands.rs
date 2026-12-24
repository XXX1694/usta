use std::collections::HashMap;

use super::graph::{BEYOND, Graph, place, row};
use super::seen::MOST_OPEN;

const NONE: u32 = u32::MAX;
const SPINE: usize = 0;
const SIDE_BY_SIDE: usize = 3;
const IN_SIGHT: u32 = 60;

pub(super) type RanDown<'a> = &'a dyn Fn(u32, Option<u32>) -> Option<bool>;

#[derive(Clone, Copy)]
pub(super) struct Edge {
    pub(super) from: u32,
    pub(super) to: u32,
    pub(super) strand: usize,
}

pub(super) struct Strand {
    pub(super) first: Option<u32>,
    pub(super) begins: u32,
    pub(super) ends: u32,
}

#[derive(Clone, Copy)]
struct Loose {
    from: u32,
    to: u32,
    strand: Option<usize>,
}

pub(super) struct Strands {
    pub(super) all: Vec<Strand>,
    pub(super) edges: Vec<Edge>,
    pub(super) joins: Vec<(u32, usize)>,
    owners: Vec<u32>,
    above: Vec<u32>,
    loose: Vec<Loose>,
}

fn upper(row: u32) -> u32 {
    row.saturating_mul(2)
}

fn lower(row: u32) -> u32 {
    upper(row).saturating_add(1)
}

impl Strands {
    pub(super) fn of(
        graph: &Graph,
        head: Option<u32>,
        upstream: Option<u32>,
        ran_down: RanDown<'_>,
    ) -> Self {
        let mut strands = Self {
            all: Vec::new(),
            edges: Vec::with_capacity(graph.len()),
            joins: Vec::new(),
            owners: vec![NONE; graph.len()],
            above: vec![NONE; graph.len()],
            loose: Vec::new(),
        };
        match head {
            Some(head) => {
                let top = upstream.filter(|top| leads_to(graph, *top, head));
                strands.follow(graph, top.unwrap_or(head), None);
            }
            None => strands.all.push(Strand {
                first: None,
                begins: 0,
                ends: 0,
            }),
        }
        for at in 0..row(graph.len()) {
            if strands.owner(at).is_none() {
                strands.follow(graph, at, None);
            }
            for parent in graph.parents(at).iter().skip(1).copied() {
                if parent != BEYOND && strands.owner(parent).is_none() {
                    strands.follow(graph, parent, Some(at));
                } else {
                    strands.loose.push(Loose {
                        from: at,
                        to: parent,
                        strand: None,
                    });
                }
            }
        }
        strands.tie_loose_ends(row(graph.len()), ran_down);
        strands
    }

    pub(super) fn owner(&self, at: u32) -> Option<usize> {
        let owner = *self.owners.get(place(at))?;
        (owner != NONE).then_some(place(owner))
    }

    fn take(&mut self, at: u32, strand: usize, above: u32) {
        self.owners[place(at)] = row(strand);
        self.above[place(at)] = above;
    }

    fn follow(&mut self, graph: &Graph, first: u32, from: Option<u32>) {
        let strand = self.all.len();
        if let Some(from) = from {
            let to = first;
            self.edges.push(Edge { from, to, strand });
        }
        self.take(first, strand, from.unwrap_or(NONE));
        let mut at = first;
        let mut ends = lower(first).saturating_add(1);
        while let Some(parent) = graph.parents(at).first().copied() {
            if parent == BEYOND || self.owner(parent).is_some() {
                self.loose.push(Loose {
                    from: at,
                    to: parent,
                    strand: Some(strand),
                });
                ends = lower(at);
                break;
            }
            self.edges.push(Edge {
                from: at,
                to: parent,
                strand,
            });
            self.take(parent, strand, at);
            at = parent;
            ends = lower(at).saturating_add(1);
        }
        self.all.push(Strand {
            first: Some(first),
            begins: from.map_or(upper(first), lower),
            ends,
        });
    }

    fn tie_loose_ends(&mut self, rows: u32, ran_down: RanDown<'_>) {
        let mut loose = std::mem::take(&mut self.loose);
        loose.sort_by_key(|end| (end.to, end.from));
        let reached = self.reach_up_from_the_spine(&mut loose);
        let mut beside: Vec<usize> = Vec::new();
        let mut parent = NONE;
        let mut passed = Vec::new();
        for end in loose {
            if end.to != parent || end.to == BEYOND {
                parent = end.to;
                beside.clear();
            }
            match self.carrier(end, &beside) {
                Some(carrier) => passed.push((end, carrier)),
                None => beside.push(self.run(end, rows)),
            }
        }
        self.let_them_run_down(passed, reached, rows, ran_down);
    }

    fn run(&mut self, end: Loose, rows: u32) -> usize {
        let Loose { from, to, strand } = end;
        let ends = upper(to.min(rows));
        let strand = match strand {
            Some(strand) => {
                self.all[strand].ends = ends;
                strand
            }
            None => {
                self.all.push(Strand {
                    first: None,
                    begins: lower(from),
                    ends,
                });
                self.all.len() - 1
            }
        };
        self.edges.push(Edge { from, to, strand });
        strand
    }

    fn let_them_run_down(
        &mut self,
        mut passed: Vec<(Loose, usize)>,
        reached: Option<u32>,
        rows: u32,
        ran_down: RanDown<'_>,
    ) {
        passed.sort_by_key(|(end, _)| (end.from, end.to));
        let mut crowd = self.crowd(rows);
        let mut on_the_way: HashMap<u32, usize> =
            reached.map(|to| (to, SPINE)).into_iter().collect();
        for (end, carrier) in passed {
            let Loose { from, to, strand } = end;
            let way = place(lower(from)) + 1..place(upper(to)) + 1;
            let shared = on_the_way.get(&to).copied();
            if to - from > IN_SIGHT {
                self.joins.push((from, shared.unwrap_or(carrier)));
                continue;
            }
            let has_room = || crowd[way.clone()].iter().all(|lines| *lines < MOST_OPEN);
            let runs = match strand {
                Some(_) => ran_down(from, None).unwrap_or_else(has_room),
                None => ran_down(from, Some(to)).unwrap_or(shared.is_none()),
            };
            if !runs {
                self.joins.push((from, shared.unwrap_or(carrier)));
                continue;
            }
            crowd[way].iter_mut().for_each(|lines| *lines += 1);
            let own = self.run(end, rows);
            on_the_way.entry(to).or_insert(own);
        }
    }

    fn crowd(&self, rows: u32) -> Vec<usize> {
        let ends = place(upper(rows)) + 1;
        let mut begins = vec![0usize; ends + 1];
        let mut stops = vec![0usize; ends + 1];
        for strand in self.all.iter().skip(1) {
            begins[place(strand.begins).min(ends)] += 1;
            stops[place(strand.ends.max(strand.begins)).min(ends)] += 1;
        }
        let mut lines = 1;
        let mut crowd = Vec::with_capacity(ends);
        for at in 0..ends {
            lines += begins[at];
            crowd.push(lines);
            lines -= stops[at];
        }
        crowd
    }

    fn reach_up_from_the_spine(&mut self, loose: &mut Vec<Loose>) -> Option<u32> {
        let top = self.all.first()?.first?;
        let merged = |end: &Loose| end.to == top && end.strand.is_none();
        let at = loose.iter().position(merged)?;
        let Loose { from, to, .. } = loose.remove(at);
        self.above[place(top)] = from;
        self.edges.push(Edge {
            from,
            to,
            strand: SPINE,
        });
        Some(top)
    }

    fn carrier(&self, end: Loose, beside: &[usize]) -> Option<usize> {
        if end.to == BEYOND {
            return None;
        }
        let above = self.above[place(end.to)];
        if above != NONE && above < end.from {
            return self.owner(end.to);
        }
        beside
            .last()
            .copied()
            .filter(|_| beside.len() >= SIDE_BY_SIDE)
    }
}

pub(super) fn leads_to(graph: &Graph, from: u32, to: u32) -> bool {
    let mut at = from;
    while at < to {
        match graph.first_parent(at) {
            Some(parent) => at = parent,
            None => return false,
        }
    }
    at == to
}
