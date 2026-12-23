mod commit;
mod detail;
mod graph;
mod lanes;
mod place;
mod refs;
mod standing;
mod strands;
mod walk;
mod watch;

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

pub use commit::{Commit, CommitId};
pub use detail::{CommitDetail, commit_detail};
pub use lanes::{Line, MOST_LANES, Part, TINTS};
pub use place::{commit_page, create_branch, find_commit};
pub use refs::{Name, NameKind};
pub use standing::{Distance, Standing};
pub use watch::watch_history;

use crate::error::GitError;
use crate::repo;
use graph::Graph;
use lanes::{Before, Lanes, Place, Seat};
use refs::Refs;
use strands::Strands;
use walk::Walk;

pub const FIRST_PART: usize = 400;
pub const MOST_COMMITS: usize = 200_000;
const OBJECT_CACHE: usize = 4 * 1024 * 1024;

pub struct History {
    commits: Vec<Arc<Commit>>,
    places: HashMap<CommitId, u32>,
    lanes: Lanes,
    standings: Vec<Standing>,
    apart: HashMap<u32, u32>,
    names: HashMap<u32, Vec<Name>>,
    refs: Refs,
    distance: Option<Distance>,
    whole: bool,
    authors: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Telling {
    pub commits: Vec<Commit>,
    pub names: Vec<Name>,
    pub head: Option<CommitId>,
    pub branch: Option<String>,
    pub upstream: Option<CommitId>,
}

impl History {
    pub fn told(telling: Telling, before: Option<&History>) -> Self {
        let found: Vec<Arc<Commit>> = telling.commits.into_iter().map(Arc::new).collect();
        let refs = Refs {
            names: telling.names,
            head: telling.head,
            branch: telling.branch,
            upstream: telling.upstream,
            shallow: Vec::new(),
        };
        Self::laid(&found, refs, true, before)
    }

    fn laid(found: &[Arc<Commit>], refs: Refs, whole: bool, before: Option<&History>) -> Self {
        let graph = Graph::by_date(found);
        let row_of = |id: Option<CommitId>| id.and_then(|id| graph.row_of(id));
        let strands = Strands::of(&graph, row_of(refs.head), row_of(refs.upstream));
        let (standings, distance) = standing::standings(&graph, &refs);
        let before = before.map(|before| before as &dyn Before);
        let lanes = Lanes::lay(&graph, &strands, &standings, before);
        let apart = standing::apart(&graph, &refs, &standings);
        let mut names: HashMap<u32, Vec<Name>> = HashMap::new();
        for name in &refs.names {
            if let Some(at) = graph.row_of(name.at) {
                names.entry(at).or_default().push(name.clone());
            }
        }
        let Graph {
            commits, places, ..
        } = graph;
        let several = |pair: &[Arc<Commit>]| pair[0].author != pair[1].author;
        Self {
            authors: commits.windows(2).any(several),
            commits,
            places,
            lanes,
            standings,
            apart,
            names,
            refs,
            distance,
            whole,
        }
    }

    pub fn len(&self) -> usize {
        self.commits.len()
    }

    pub fn is_empty(&self) -> bool {
        self.commits.is_empty()
    }

    pub fn is_whole(&self) -> bool {
        self.whole
    }

    pub fn has_several_authors(&self) -> bool {
        self.authors
    }

    pub fn commit(&self, at: usize) -> Option<&Arc<Commit>> {
        self.commits.get(at)
    }

    pub fn commits(&self) -> &[Arc<Commit>] {
        &self.commits
    }

    pub fn place_of(&self, id: CommitId) -> Option<usize> {
        self.places.get(&id).map(|at| graph::place(*at))
    }

    pub fn lane(&self, at: usize) -> u16 {
        self.lanes.dots.get(at).map_or(0, |dot| dot.lane)
    }

    pub fn tint(&self, at: usize) -> u8 {
        self.lanes.dots.get(at).map_or(0, |dot| dot.tint)
    }

    pub fn lines(&self, at: usize) -> &[Line] {
        self.lanes.lines(at)
    }

    pub fn width(&self) -> u16 {
        self.lanes.width
    }

    pub fn standing(&self, at: usize) -> Standing {
        self.standings.get(at).copied().unwrap_or_default()
    }

    pub fn apart(&self, at: usize) -> u32 {
        let apart = self.apart.get(&graph::row(at));
        apart.copied().unwrap_or_default()
    }

    pub fn names(&self, at: usize) -> &[Name] {
        let names = self.names.get(&graph::row(at));
        names.map_or(&[], Vec::as_slice)
    }

    pub fn head(&self) -> Option<CommitId> {
        self.refs.head
    }

    pub fn branch(&self) -> Option<&str> {
        self.refs.branch.as_deref()
    }

    pub fn distance(&self) -> Option<Distance> {
        self.distance
    }

    pub fn is_shallow(&self) -> bool {
        !self.refs.shallow.is_empty()
    }
}

impl Before for History {
    fn seat_of(&self, id: CommitId) -> Option<Seat> {
        let row = self.place_of(id)?;
        let (lane, tint) = (self.lane(row), self.tint(row));
        Some(Seat { row, lane, tint })
    }

    fn place_of_link(&self, link: &(CommitId, Option<CommitId>)) -> Option<Place> {
        self.lanes.place_of_link(link)
    }
}

pub fn history(root: &Path, first: impl FnOnce(Arc<History>)) -> Result<Arc<History>, GitError> {
    let repo = opened(root)?;
    let refs = Refs::read(&repo)?;
    let unknown = |_: CommitId| None;
    let mut walk = Walk::from(&repo, &refs, &unknown)?;
    let mut more = walk.go_on(FIRST_PART)?;
    let mut part = None;
    if more {
        let laid = Arc::new(History::laid(&walk.found, refs.clone(), false, None));
        first(Arc::clone(&laid));
        part = Some(laid);
        more = walk.go_on(MOST_COMMITS)?;
    }
    let laid = History::laid(&walk.found, refs, !more, part.as_deref());
    Ok(Arc::new(laid))
}

pub fn history_after(root: &Path, before: &History) -> Result<Option<History>, GitError> {
    let repo = opened(root)?;
    let refs = Refs::read(&repo)?;
    if refs == before.refs {
        return Ok(None);
    }
    let known = |id: CommitId| {
        before
            .place_of(id)
            .map(|at| Arc::clone(&before.commits[at]))
    };
    let mut walk = Walk::from(&repo, &refs, &known)?;
    let more = walk.go_on(MOST_COMMITS)?;
    Ok(Some(History::laid(&walk.found, refs, !more, Some(before))))
}

fn opened(root: &Path) -> Result<gix::Repository, GitError> {
    let mut repo = repo::open(root)?;
    repo.object_cache_size_if_unset(OBJECT_CACHE);
    Ok(repo)
}
