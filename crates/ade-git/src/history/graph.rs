use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::sync::Arc;

use super::commit::{Commit, CommitId};

pub(super) const BEYOND: u32 = u32::MAX;

pub(super) struct Graph {
    pub(super) commits: Vec<Arc<Commit>>,
    pub(super) places: HashMap<CommitId, u32>,
    starts: Vec<u32>,
    links: Vec<u32>,
}

pub(super) fn row(place: usize) -> u32 {
    u32::try_from(place).unwrap_or(BEYOND)
}

pub(super) fn place(row: u32) -> usize {
    usize::try_from(row).unwrap_or(usize::MAX)
}

impl Graph {
    pub(super) fn by_date(found: &[Arc<Commit>]) -> Self {
        let commits = ordered(found);
        let places = placed(&commits);
        let mut starts = Vec::with_capacity(commits.len() + 1);
        let mut links = Vec::with_capacity(commits.len());
        starts.push(0);
        for commit in &commits {
            links.extend(linked(commit, &places));
            starts.push(row(links.len()));
        }
        Self {
            commits,
            places,
            starts,
            links,
        }
    }

    pub(super) fn len(&self) -> usize {
        self.commits.len()
    }

    pub(super) fn parents(&self, at: u32) -> &[u32] {
        let at = place(at);
        &self.links[place(self.starts[at])..place(self.starts[at + 1])]
    }

    pub(super) fn row_of(&self, id: CommitId) -> Option<u32> {
        self.places.get(&id).copied()
    }

    pub(super) fn first_parent(&self, at: u32) -> Option<u32> {
        let first = self.parents(at).first().copied();
        first.filter(|parent| *parent != BEYOND)
    }
}

fn placed(commits: &[Arc<Commit>]) -> HashMap<CommitId, u32> {
    let rows = commits.iter().enumerate();
    rows.map(|(at, commit)| (commit.id, row(at))).collect()
}

fn linked<'a>(
    commit: &'a Commit,
    places: &'a HashMap<CommitId, u32>,
) -> impl Iterator<Item = u32> + 'a {
    let rows = commit.parents.iter().enumerate();
    rows.filter(|(at, id)| !commit.parents[..*at].contains(id))
        .map(|(_, id)| places.get(id).copied().unwrap_or(BEYOND))
}

fn ordered(found: &[Arc<Commit>]) -> Vec<Arc<Commit>> {
    let places = placed(found);
    let mut children = vec![0u32; found.len()];
    for commit in found {
        for parent in linked(commit, &places).filter(|parent| *parent != BEYOND) {
            children[place(parent)] += 1;
        }
    }
    let mut ready = BinaryHeap::new();
    let mut turn = 0u32;
    let mut enter = |ready: &mut BinaryHeap<(i64, Reverse<u32>, u32)>, at: u32| {
        ready.push((found[place(at)].seconds, Reverse(turn), at));
        turn += 1;
    };
    for (at, waiting) in children.iter().enumerate() {
        if *waiting == 0 {
            enter(&mut ready, row(at));
        }
    }
    let mut commits = Vec::with_capacity(found.len());
    while let Some((_, _, at)) = ready.pop() {
        let commit = &found[place(at)];
        for parent in linked(commit, &places).filter(|parent| *parent != BEYOND) {
            let waiting = &mut children[place(parent)];
            *waiting -= 1;
            if *waiting == 0 {
                enter(&mut ready, parent);
            }
        }
        commits.push(Arc::clone(commit));
    }
    commits
}
