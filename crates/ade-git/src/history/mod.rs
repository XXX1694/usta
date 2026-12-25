mod commit;
mod detail;
mod graph;
mod lanes;
mod log;
mod place;
mod refs;
mod seen;
mod standing;
mod strands;
mod walk;
mod watch;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub use commit::{Commit, CommitId};
pub use detail::{CommitDetail, commit_detail};
pub use lanes::{Line, MOST_LANES, Part};
pub use log::{End, Log, Telling, log_after, read_log};
pub use place::{begin_branch, commit_page, create_branch, find_commit};
pub use refs::{Name, NameKind};
pub use seen::{MOST_OPEN, View};
pub use standing::{Distance, Standing};
pub use watch::{watch_for_git, watch_history};

use graph::Graph;
use lanes::{Before, Lanes, Seat};
use seen::Pick;
use strands::Strands;

pub struct History {
    graph: Graph,
    lanes: Lanes,
    standings: Vec<Standing>,
    names: HashMap<u32, Vec<Name>>,
    texts: Vec<String>,
    here: Option<Name>,
    homes: HashMap<PathBuf, PathBuf>,
    head: Option<CommitId>,
    distances: HashMap<String, Distance>,
    own: HashMap<u32, u32>,
    folded: usize,
    every: bool,
    end: End,
    unborn: Option<String>,
    served: bool,
}

impl Log {
    pub fn seen(&self, view: &View, before: Option<&History>) -> History {
        let Pick {
            here,
            homes,
            first,
            names,
            folded,
        } = self.picked(view);
        let head = here.as_ref().map(|name| name.at).or(self.refs.head);
        let tips: Vec<CommitId> = names
            .iter()
            .filter(|name| view.every || name.kind != NameKind::Tag)
            .map(|name| name.at)
            .chain(head)
            .collect();
        let graph = Graph::by_date(&self.walked(&tips));
        let row_of = |id: Option<CommitId>| id.and_then(|id| graph.row_of(id));
        let copy = here.as_ref().and_then(|name| self.refs.copy_of(name));
        let standings: Vec<Standing> = graph
            .commits
            .iter()
            .map(|commit| self.standing(commit.id))
            .collect();
        let texts: Vec<String> = match view.every {
            true => Vec::new(),
            false => names.iter().map(|name| name.text.clone()).collect(),
        };
        let is_other = |before: &History| {
            let stands = |name: &Option<Name>| name.as_ref().map(|name| name.text.clone());
            before.texts != texts || stands(&before.here) != stands(&here)
        };
        let anew = before.is_some_and(is_other);
        let ran_down = |from: u32, to: Option<u32>| {
            let id = |at: u32| graph.commits[graph::place(at)].id;
            let before = before.filter(|_| !anew)?;
            match to {
                Some(to) => before
                    .lanes
                    .lane_of_link(&(id(from), Some(id(to))))
                    .map(|_| true),
                None => before.runs_down(id(from)),
            }
        };
        let upstream = row_of(copy.map(|name| name.at));
        let strands = Strands::of(&graph, row_of(head), upstream, &ran_down);
        let first: Vec<u32> = first
            .into_iter()
            .filter_map(|id| graph.row_of(id))
            .collect();
        let lanes = Lanes::lay(
            &graph,
            &strands,
            &standings,
            &first,
            before.map(|before| (before as &dyn Before, anew)),
        );
        let mut named: HashMap<u32, Vec<Name>> = HashMap::new();
        for name in &names {
            if let Some(at) = graph.row_of(name.at) {
                named.entry(at).or_default().push(name.clone());
            }
        }
        History {
            unborn: self.refs.unborn.clone().filter(|_| here.is_none()),
            end: self.end_of(&graph),
            own: self.own_parts(&graph, &names),
            distances: self.distances(&names),
            graph,
            lanes,
            standings,
            names: named,
            texts,
            here,
            homes,
            head,
            folded,
            every: view.every,
            served: self.refs.has_server(),
        }
    }
}

impl History {
    pub fn len(&self) -> usize {
        self.graph.len()
    }

    pub fn is_empty(&self) -> bool {
        self.graph.len() == 0
    }

    pub fn is_whole(&self) -> bool {
        self.end != End::Reading
    }

    pub fn end(&self) -> End {
        self.end
    }

    pub fn unborn(&self) -> Option<&str> {
        self.unborn.as_deref()
    }

    pub fn has_server(&self) -> bool {
        self.served
    }

    pub fn folded(&self) -> usize {
        self.folded
    }

    pub fn shows_every_branch(&self) -> bool {
        self.every
    }

    pub fn commit(&self, at: usize) -> Option<&Arc<Commit>> {
        self.graph.commits.get(at)
    }

    pub fn commits(&self) -> &[Arc<Commit>] {
        &self.graph.commits
    }

    pub fn place_of(&self, id: CommitId) -> Option<usize> {
        self.graph.row_of(id).map(graph::place)
    }

    pub fn lane(&self, at: usize) -> u16 {
        self.lanes.dots.get(at).copied().unwrap_or_default()
    }

    pub fn lines(&self, at: usize) -> &[Line] {
        self.lanes.lines(at)
    }

    fn runs_down(&self, id: CommitId) -> Option<bool> {
        let at = self.place_of(id)?;
        let lane = self.lane(at);
        let mut lines = self.lines(at).iter();
        Some(lines.any(|line| line.lane == lane && line.part == Part::Below))
    }

    pub fn width(&self) -> u16 {
        self.lanes.width
    }

    pub fn standing(&self, at: usize) -> Standing {
        self.standings.get(at).copied().unwrap_or_default()
    }

    pub fn names(&self, at: usize) -> &[Name] {
        let names = self.names.get(&graph::row(at));
        names.map_or(&[], Vec::as_slice)
    }

    pub fn own_part_ends(&self, tip: usize) -> usize {
        let ends = self.own.get(&graph::row(tip));
        ends.map_or(tip, |ends| graph::place(*ends))
    }

    pub fn here(&self) -> Option<&Name> {
        self.here.as_ref()
    }

    pub fn branch(&self) -> Option<&str> {
        let here = self.here.as_ref()?;
        (here.kind == NameKind::Branch).then_some(here.text.as_str())
    }

    pub fn home_of(&self, folder: &Path) -> Option<&Path> {
        self.homes.get(folder).map(PathBuf::as_path)
    }

    pub fn head(&self) -> Option<CommitId> {
        self.head
    }

    pub fn distance(&self) -> Option<Distance> {
        self.distance_of(self.here.as_ref()?)
    }

    pub fn distance_of(&self, name: &Name) -> Option<Distance> {
        let is_local = name.kind == NameKind::Branch;
        is_local.then(|| self.distances.get(&name.text).copied())?
    }
}

impl Before for History {
    fn seat_of(&self, id: CommitId) -> Option<Seat> {
        let row = self.place_of(id)?;
        let lane = self.lane(row);
        Some(Seat { row, lane })
    }

    fn lane_of_link(&self, link: &(CommitId, Option<CommitId>)) -> Option<u16> {
        self.lanes.lane_of_link(link)
    }
}
