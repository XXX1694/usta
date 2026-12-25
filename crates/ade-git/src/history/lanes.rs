use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, HashMap};
use std::ops::Range;

use super::commit::CommitId;
use super::graph::{BEYOND, Graph, place, row};
use super::standing::Standing;
use super::strands::{Edge, Strand, Strands};

pub const MOST_LANES: u16 = 48;
const SPINE: u16 = 0;
const BARE: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Part {
    Through,
    Above,
    Below,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Line {
    pub lane: u16,
    pub part: Part,
    pub merges: bool,
    pub far: bool,
}

type Link = (CommitId, Option<CommitId>);

#[derive(Debug, Default)]
pub(super) struct Lanes {
    pub(super) dots: Vec<u16>,
    pub(super) width: u16,
    starts: Vec<u32>,
    lines: Vec<Line>,
    links: HashMap<Link, u16>,
}

#[derive(Default)]
struct Room {
    taken: Vec<BTreeMap<u32, u32>>,
}

impl Room {
    fn is_free(&self, lane: u16, span: &Range<u32>, bare: u32) -> bool {
        let Some(taken) = self.taken.get(usize::from(lane)) else {
            return true;
        };
        let before = taken.range(..=span.end + bare).next_back();
        before.is_none_or(|(_, end)| *end + bare < span.start)
    }

    fn take(&mut self, lane: u16, span: Range<u32>) {
        let lane = usize::from(lane);
        if self.taken.len() <= lane {
            self.taken.resize_with(lane + 1, BTreeMap::new);
        }
        self.taken[lane].insert(span.start, span.end);
    }

    fn nearest(&self, span: &Range<u32>) -> Option<u16> {
        (SPINE + 1..MOST_LANES).find(|lane| self.is_free(*lane, span, BARE))
    }
}

fn span(strand: &Strand) -> Range<u32> {
    strand.begins..strand.ends.max(strand.begins)
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Seat {
    pub(super) row: usize,
    pub(super) lane: u16,
}

pub(super) trait Before {
    fn seat_of(&self, id: CommitId) -> Option<Seat>;
    fn lane_of_link(&self, link: &Link) -> Option<u16>;
}

impl Lanes {
    pub(super) fn lay(
        graph: &Graph,
        strands: &Strands,
        standings: &[Standing],
        first: &[u32],
        before: Option<(&dyn Before, bool)>,
    ) -> Self {
        let links = links_of(graph, strands);
        let seats: Vec<Option<Seat>> = (0..strands.all.len())
            .map(|at| remembered(graph, strands, at, &links, before?.0))
            .collect();
        let anew = before.is_some_and(|(before, chosen_anew)| {
            chosen_anew || a_branch_was_born(graph, strands, before)
        });
        let lanes = given(strands, &seats, &ranked(strands, first), anew);
        let dots: Vec<u16> = (0..row(graph.len()))
            .filter_map(|at| strands.owner(at).map(|owner| lanes[owner]))
            .collect();
        let (starts, lines) = drawn(strands, &lanes, standings);
        let widest = lines
            .iter()
            .map(|line| line.lane)
            .chain(dots.iter().copied());
        Self {
            width: widest.max().map_or(0, |lane| lane.min(MOST_LANES) + 1),
            dots,
            starts,
            lines,
            links: links
                .into_iter()
                .map(|(strand, link)| (link, lanes[strand]))
                .collect(),
        }
    }

    pub(super) fn lines(&self, at: usize) -> &[Line] {
        match (self.starts.get(at), self.starts.get(at + 1)) {
            (Some(from), Some(to)) => &self.lines[place(*from)..place(*to)],
            _ => &[],
        }
    }

    pub(super) fn lane_of_link(&self, link: &Link) -> Option<u16> {
        self.links.get(link).copied()
    }
}

fn links_of(graph: &Graph, strands: &Strands) -> HashMap<usize, Link> {
    let id = |at: u32| graph.commits[place(at)].id;
    let loose = strands
        .edges
        .iter()
        .filter(|edge| strands.all[edge.strand].first.is_none());
    loose
        .map(|edge| {
            let to = (edge.to != BEYOND).then(|| id(edge.to));
            (edge.strand, (id(edge.from), to))
        })
        .collect()
}

fn remembered(
    graph: &Graph,
    strands: &Strands,
    strand: usize,
    links: &HashMap<usize, Link>,
    before: &dyn Before,
) -> Option<Seat> {
    let Some(first) = strands.all[strand].first else {
        let link = links.get(&strand)?;
        let row = before.seat_of(link.0)?.row;
        let lane = before.lane_of_link(link)?;
        return Some(Seat { row, lane });
    };
    let mut at = Some(first);
    while let Some(here) = at.filter(|here| strands.owner(*here) == Some(strand)) {
        if let Some(seat) = before.seat_of(graph.commits[place(here)].id) {
            return Some(seat);
        }
        at = graph.first_parent(here);
    }
    None
}

fn a_branch_was_born(graph: &Graph, strands: &Strands, before: &dyn Before) -> bool {
    let is_known = |at: u32| before.seat_of(graph.commits[place(at)].id).is_some();
    let new = (0..row(graph.len())).take_while(|at| !is_known(*at));
    let mut owners = new.filter_map(|at| strands.owner(at));
    owners.any(|owner| {
        let mut at = strands.all[owner].first;
        while let Some(here) = at.filter(|here| strands.owner(*here) == Some(owner)) {
            if is_known(here) {
                return false;
            }
            at = graph.first_parent(here);
        }
        true
    })
}

fn ranked(strands: &Strands, first: &[u32]) -> Vec<usize> {
    let mut ranks = vec![first.len(); strands.all.len()];
    for (rank, tip) in first.iter().enumerate().rev() {
        let own = strands
            .owner(*tip)
            .filter(|owner| strands.all[*owner].first == Some(*tip));
        if let Some(own) = own {
            ranks[own] = rank;
        }
    }
    ranks
}

fn given(strands: &Strands, seats: &[Option<Seat>], ranks: &[usize], anew: bool) -> Vec<u16> {
    let mut room = Room::default();
    let mut lanes = vec![MOST_LANES; strands.all.len()];
    lanes[usize::from(SPINE)] = SPINE;
    let mut seated: Vec<(Seat, usize)> = Vec::new();
    let mut homeless = Vec::new();
    for (at, seat) in seats.iter().enumerate().skip(1) {
        let seat = seat.filter(|seat| (SPINE + 1..MOST_LANES).contains(&seat.lane));
        match seat.filter(|_| !anew) {
            Some(seat) => seated.push((seat, at)),
            None => homeless.push(at),
        }
    }
    seated.sort_unstable();
    for (seat, at) in seated {
        let span = span(&strands.all[at]);
        if room.is_free(seat.lane, &span, 0) {
            room.take(seat.lane, span);
            lanes[at] = seat.lane;
        } else {
            homeless.push(at);
        }
    }
    homeless.sort_unstable_by_key(|at| (ranks[*at], *at));
    let mut crowd = Vec::new();
    for at in homeless {
        let span = span(&strands.all[at]);
        match room.nearest(&span) {
            Some(lane) => {
                room.take(lane, span);
                lanes[at] = lane;
            }
            None => crowd.push(at),
        }
    }
    number_the_crowd(strands, crowd, &mut lanes);
    lanes
}

fn number_the_crowd(strands: &Strands, mut crowd: Vec<usize>, lanes: &mut [u16]) {
    crowd.sort_unstable_by_key(|at| (strands.all[*at].begins, *at));
    let mut taken: BinaryHeap<Reverse<(u32, u16)>> = BinaryHeap::new();
    let mut fresh = MOST_LANES;
    for at in crowd {
        let span = span(&strands.all[at]);
        let rests = |Reverse((ends, _)): &Reverse<(u32, u16)>| *ends + BARE < span.start;
        let lane = if taken.peek().is_some_and(rests) {
            taken.pop().map_or(fresh, |Reverse((_, lane))| lane)
        } else {
            fresh = fresh.saturating_add(1);
            fresh
        };
        taken.push(Reverse((span.end, lane)));
        lanes[at] = lane;
    }
}

fn drawn(strands: &Strands, lanes: &[u16], standings: &[Standing]) -> (Vec<u32>, Vec<Line>) {
    let rows = standings.len();
    let mut crowd = vec![0i64; rows + 1];
    let mut counts = vec![0i64; rows + 1];
    let last = |edge: &Edge| place(edge.to).min(rows);
    for edge in &strands.edges {
        let (from, to) = (place(edge.from), last(edge));
        counts[from] += 1;
        counts[from + 1] -= 1;
        if to < rows {
            counts[to] += 1;
            counts[to + 1] -= 1;
        }
        let crowded = lanes[edge.strand] > MOST_LANES;
        let sum = if crowded { &mut crowd } else { &mut counts };
        sum[from + 1] += 1;
        sum[to] -= 1;
    }
    for (at, _) in &strands.joins {
        counts[place(*at)] += 1;
        counts[place(*at) + 1] -= 1;
    }
    let mut starts = Vec::with_capacity(rows + 1);
    let mut crowded = Vec::new();
    let (mut total, mut here, mut packed) = (0u32, 0i64, 0i64);
    for at in 0..rows {
        starts.push(total);
        here += counts[at];
        packed += crowd[at];
        if packed > 0 {
            crowded.push(at);
        }
        total += u32::try_from(here).unwrap_or(0) + u32::from(packed > 0);
    }
    starts.push(total);
    let nothing = Line {
        lane: MOST_LANES,
        part: Part::Through,
        merges: false,
        far: false,
    };
    let mut lines = vec![nothing; place(total)];
    let mut next: Vec<u32> = starts.clone();
    let mut put = |at: usize, line: Line| {
        lines[place(next[at])] = line;
        next[at] += 1;
    };
    let line = |strand: usize, part: Part, far: bool| Line {
        lane: lanes[strand],
        part,
        merges: strands.all[strand].first.is_none(),
        far,
    };
    for edge in &strands.edges {
        let (from, to) = (place(edge.from), last(edge));
        let far = standings[from] == Standing::OnlyThere;
        put(from, line(edge.strand, Part::Below, far));
        if to < rows {
            put(to, line(edge.strand, Part::Above, far));
        }
        if lanes[edge.strand] < MOST_LANES {
            (from + 1..to).for_each(|at| put(at, line(edge.strand, Part::Through, far)));
        }
    }
    for (at, strand) in &strands.joins {
        let far = standings[place(*at)] == Standing::OnlyThere;
        put(place(*at), line(*strand, Part::Below, far));
    }
    for at in crowded {
        put(at, nothing);
    }
    for at in 0..rows {
        lines[place(starts[at])..place(starts[at + 1])].sort_unstable();
    }
    (starts, lines)
}
