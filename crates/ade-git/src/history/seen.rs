use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::commit::{Commit, CommitId};
use super::graph::{BEYOND, Graph, place};
use super::log::{End, Log};
use super::refs::{Name, NameKind, ORIGIN};
use super::standing::Standing;
use super::strands::leads_to;

pub const MOST_OPEN: usize = 4;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct View {
    pub open: Option<PathBuf>,
    pub at_work: Vec<PathBuf>,
    pub named: Vec<String>,
    pub since: i64,
    pub every: bool,
}

impl View {
    pub fn of_every_branch() -> Self {
        Self {
            every: true,
            ..Self::default()
        }
    }
}

pub(super) struct Pick {
    pub(super) here: Option<Name>,
    pub(super) homes: HashMap<PathBuf, PathBuf>,
    pub(super) first: Vec<CommitId>,
    pub(super) names: Vec<Name>,
    pub(super) folded: usize,
}

struct Reach<'a> {
    log: &'a Log,
    spine: Option<u32>,
    copy: Option<u32>,
    reached: Vec<bool>,
    heads: Vec<u32>,
    chosen: Vec<usize>,
}

impl Reach<'_> {
    fn holds(&self, id: CommitId) -> bool {
        self.log.place_of(id).is_some_and(|at| self.reached[at])
    }

    fn take(&mut self, name: usize) {
        if self.chosen.contains(&name) {
            return;
        }
        let Some(tip) = self.log.graph.row_of(self.log.refs.names[name].at) else {
            return;
        };
        if !self.reached[place(tip)] && !self.open(tip) {
            return;
        }
        self.chosen.push(name);
    }

    fn take_first_of(&mut self, names: Vec<usize>) {
        for name in names {
            self.take(name);
            if !self.heads.is_empty() {
                return;
            }
        }
    }

    fn open(&mut self, tip: u32) -> bool {
        let mut found = vec![tip];
        self.reached[place(tip)] = true;
        let mut met = HashSet::new();
        let mut next = 0;
        while let Some(at) = found.get(next).copied() {
            next += 1;
            for parent in self.log.graph.parents(at).iter().copied() {
                if parent == BEYOND {
                    continue;
                }
                if !self.reached[place(parent)] {
                    self.reached[place(parent)] = true;
                    found.push(parent);
                } else if self.heads.contains(&parent) {
                    met.insert(parent);
                }
            }
        }
        if let Some(spine) = self.spine {
            let goes_on = self.copy == Some(tip) && leads_to(&self.log.graph, tip, spine);
            if !goes_on {
                met.remove(&spine);
            }
        }
        if self.heads.len() - met.len() >= MOST_OPEN {
            for at in found {
                self.reached[place(at)] = false;
            }
            return false;
        }
        self.heads.retain(|head| !met.contains(head));
        self.heads.push(tip);
        true
    }
}

impl Log {
    fn checked_out_around(&self, folder: &Path) -> Option<&Name> {
        let real = folder.canonicalize();
        let folder = real.as_deref().unwrap_or(folder);
        let around = |name: &&Name| {
            let own = name.folder.as_deref();
            own.is_some_and(|own| folder.starts_with(own))
        };
        let length = |name: &&Name| name.folder.as_ref().map(|own| own.components().count());
        self.refs.names.iter().filter(around).max_by_key(length)
    }

    fn index_of(&self, name: Option<&Name>) -> Option<usize> {
        let name = name?;
        self.refs.names.iter().position(|known| known == name)
    }

    pub(super) fn picked(&self, view: &View) -> Pick {
        let checked_out = self.refs.names.iter().find(|name| name.here);
        let open = view.open.as_deref();
        let open = open.and_then(|folder| Some((folder, self.checked_out_around(folder)?)));
        let here = open.map(|(_, name)| name).or(checked_out);
        let at_work: Vec<(&Path, &Name)> = view
            .at_work
            .iter()
            .filter_map(|folder| Some((folder.as_path(), self.checked_out_around(folder)?)))
            .collect();
        let home =
            |(folder, name): &(&Path, &Name)| Some(((*folder).to_owned(), name.folder.clone()?));
        let homes = at_work.iter().chain(&open).filter_map(home).collect();
        let mut reach = Reach {
            log: self,
            spine: here.and_then(|name| self.graph.row_of(name.at)),
            copy: here
                .and_then(|name| self.refs.copy_of(name))
                .and_then(|copy| self.graph.row_of(copy.at)),
            reached: vec![false; self.len()],
            heads: Vec::new(),
            chosen: Vec::new(),
        };
        let mut first: Vec<Option<&Name>> = Vec::new();
        for name in [here, checked_out] {
            first.extend([name, name.and_then(|name| self.refs.copy_of(name))]);
        }
        let mine: Vec<usize> = first
            .iter()
            .filter_map(|name| self.index_of(*name))
            .collect();
        first.extend(at_work.iter().map(|(_, name)| Some(*name)));
        for name in first.into_iter().filter_map(|name| self.index_of(name)) {
            reach.take(name);
        }
        let mut firsts = reach.chosen.clone();
        firsts.sort_by_key(|at| (!mine.contains(at), *at));
        for name in self.lately(view.since) {
            if !reach.holds(self.refs.names[name].at) {
                reach.take(name);
            }
        }
        if reach.heads.is_empty() {
            reach.take_first_of(self.when_nothing_is_there());
        }
        for (at, name) in self.refs.names.iter().enumerate() {
            if name.kind == NameKind::Branch && view.named.contains(&name.text) {
                reach.take(at);
            }
        }
        let folded = self.folded(&reach.chosen);
        let shown = |(at, name): (usize, &Name)| {
            let is_drawn = match name.kind {
                NameKind::Tag => reach.holds(name.at),
                _ => reach.chosen.contains(&at),
            };
            (view.every || is_drawn).then(|| Name {
                here: Some(name) == here,
                ..name.clone()
            })
        };
        Pick {
            here: here.cloned(),
            homes,
            first: firsts.iter().map(|at| self.refs.names[*at].at).collect(),
            names: self
                .refs
                .names
                .iter()
                .enumerate()
                .filter_map(shown)
                .collect(),
            folded,
        }
    }

    fn lately(&self, since: i64) -> Vec<usize> {
        let time = |name: &Name| {
            let commit = self.commit(self.place_of(name.at)?)?;
            Some(commit.seconds).filter(|seconds| *seconds >= since)
        };
        let names = self.refs.names.iter().enumerate();
        let mut lately: Vec<(bool, Reverse<i64>, usize)> = names
            .filter(|(_, name)| match name.kind {
                NameKind::Branch | NameKind::Detached => true,
                NameKind::Server => !self.refs.is_a_copy(name),
                NameKind::Tag => false,
            })
            .filter_map(|(at, name)| {
                Some((name.kind == NameKind::Server, Reverse(time(name)?), at))
            })
            .collect();
        lately.sort_unstable();
        lately.into_iter().map(|(_, _, at)| at).collect()
    }

    fn when_nothing_is_there(&self) -> Vec<usize> {
        let trunk = |name: &Name| {
            let own = name.kind == NameKind::Branch && Some(&name.text) == self.refs.trunk.as_ref();
            let theirs = self
                .refs
                .trunk
                .as_ref()
                .map(|trunk| format!("{ORIGIN}{trunk}"));
            own || name.kind == NameKind::Server && Some(&name.text) == theirs.as_ref()
        };
        let names = self.refs.names.iter().enumerate();
        let trunks = names.filter(|(_, name)| trunk(name)).map(|(at, _)| at);
        trunks.chain(self.lately(i64::MIN)).collect()
    }

    pub(super) fn end_of(&self, graph: &Graph) -> End {
        let is_cut = |at: u32| match self.end {
            End::Shallow => {
                let id = graph.commits[place(at)].id;
                self.refs.shallow.contains(&id)
            }
            _ => graph.parents(at).contains(&BEYOND),
        };
        match self.end {
            End::First | End::Reading => self.end,
            _ if (0..super::graph::row(graph.len())).any(is_cut) => self.end,
            _ => End::First,
        }
    }

    fn folded(&self, chosen: &[usize]) -> usize {
        let names = self.refs.names.iter().enumerate();
        names
            .filter(|(at, _)| !chosen.contains(at))
            .filter(|(_, name)| match name.kind {
                NameKind::Branch | NameKind::Detached => true,
                NameKind::Server => !self.refs.is_a_copy(name),
                NameKind::Tag => false,
            })
            .count()
    }

    pub(super) fn walked(&self, tips: &[CommitId]) -> Vec<Arc<Commit>> {
        let mut seen = vec![false; self.len()];
        let mut queue: BinaryHeap<(i64, Reverse<usize>, u32)> = BinaryHeap::new();
        let mut turn = 0;
        let mut enter = |queue: &mut BinaryHeap<(i64, Reverse<usize>, u32)>, at: u32| {
            if at != BEYOND && !std::mem::replace(&mut seen[place(at)], true) {
                let seconds = self.graph.commits[place(at)].seconds;
                queue.push((seconds, Reverse(turn), at));
                turn += 1;
            }
        };
        for tip in tips.iter().filter_map(|id| self.graph.row_of(*id)) {
            enter(&mut queue, tip);
        }
        let mut found = Vec::new();
        while let Some((_, _, at)) = queue.pop() {
            for parent in self.graph.parents(at) {
                enter(&mut queue, *parent);
            }
            found.push(Arc::clone(&self.graph.commits[place(at)]));
        }
        found
    }

    pub(super) fn own_parts(&self, graph: &Graph, names: &[Name]) -> HashMap<u32, u32> {
        let ground = self.ground();
        let mut reached: Option<Vec<bool>> = None;
        let mut parts = HashMap::new();
        for name in names.iter().filter(|name| name.folder.is_some()) {
            let Some(tip) = graph.row_of(name.at) else {
                continue;
            };
            let is_ground = ground.iter().any(|known| known.text == name.text);
            let mut at = tip;
            let ends = loop {
                let id = graph.commits[place(at)].id;
                let is_own = if is_ground {
                    self.standing(id) == Standing::OnlyHere
                } else {
                    let reached = reached.get_or_insert_with(|| self.reach_of(&ground));
                    !self.place_of(id).is_some_and(|at| reached[at])
                };
                if !is_own {
                    break at;
                }
                match graph.first_parent(at) {
                    Some(parent) => at = parent,
                    None => break at + 1,
                }
            };
            parts.insert(tip, ends);
        }
        parts
    }

    fn ground(&self) -> Vec<&Name> {
        let trunk = |name: &&Name| {
            name.kind == NameKind::Branch && Some(&name.text) == self.refs.trunk.as_ref()
        };
        let names = self.refs.names.iter();
        let local = names.filter(|name| name.here || trunk(name));
        local
            .flat_map(|name| [Some(name), self.refs.copy_of(name)])
            .flatten()
            .collect()
    }

    fn reach_of(&self, names: &[&Name]) -> Vec<bool> {
        let mut reached = vec![false; self.len()];
        let tips = names.iter().filter_map(|name| self.graph.row_of(name.at));
        let mut waiting: Vec<u32> = tips.collect();
        while let Some(at) = waiting.pop() {
            if !std::mem::replace(&mut reached[place(at)], true) {
                let parents = self.graph.parents(at).iter().copied();
                waiting.extend(parents.filter(|parent| *parent != BEYOND));
            }
        }
        reached
    }
}
