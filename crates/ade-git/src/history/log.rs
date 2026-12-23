use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use super::commit::{Commit, CommitId};
use super::graph::{self, Graph};
use super::refs::{Name, Refs};
use super::standing::{self, Distance, Standing};
use super::walk::Walk;
use crate::error::GitError;
use crate::repo;

pub const FIRST_PART: usize = 400;
pub const MOST_COMMITS: usize = 200_000;
const OBJECT_CACHE: usize = 4 * 1024 * 1024;

pub struct Log {
    pub(super) graph: Graph,
    pub(super) standings: Vec<Standing>,
    pub(super) refs: Refs,
    pub(super) whole: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Telling {
    pub commits: Vec<Commit>,
    pub names: Vec<Name>,
    pub trunk: Option<String>,
}

impl Log {
    fn of(found: &[Arc<Commit>], refs: Refs, whole: bool) -> Self {
        let graph = Graph::by_date(found);
        let standings = standing::standings(&graph, &refs);
        Self {
            graph,
            standings,
            refs,
            whole,
        }
    }

    pub fn told(telling: Telling) -> Self {
        let found: Vec<Arc<Commit>> = telling.commits.into_iter().map(Arc::new).collect();
        let head = telling.names.iter().find(|name| name.here);
        let refs = Refs {
            head: head.map(|name| name.at),
            names: telling.names,
            trunk: telling.trunk,
            shallow: Vec::new(),
        };
        Self::of(&found, refs, true)
    }

    pub fn len(&self) -> usize {
        self.graph.len()
    }

    pub fn is_empty(&self) -> bool {
        self.graph.len() == 0
    }

    pub fn is_whole(&self) -> bool {
        self.whole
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

    pub fn names(&self) -> &[Name] {
        &self.refs.names
    }

    pub fn standing(&self, id: CommitId) -> Standing {
        let at = self.place_of(id);
        at.and_then(|at| self.standings.get(at).copied())
            .unwrap_or_default()
    }

    pub(super) fn distances(&self, names: &[Name]) -> HashMap<String, Distance> {
        let distance = |name: &Name| {
            let copy = self.refs.copy_of(name)?;
            let (here, there) = (self.graph.row_of(name.at)?, self.graph.row_of(copy.at)?);
            let distance = standing::distance(&self.graph, here, there);
            Some((name.text.clone(), distance))
        };
        names.iter().filter_map(distance).collect()
    }
}

pub fn read_log(root: &Path, first: impl FnOnce(Arc<Log>)) -> Result<Arc<Log>, GitError> {
    let repo = opened(root)?;
    let refs = Refs::read(&repo)?;
    let unknown = |_: CommitId| None;
    let mut walk = Walk::from(&repo, &refs, &unknown)?;
    let mut more = walk.go_on(FIRST_PART)?;
    if more {
        first(Arc::new(Log::of(&walk.found, refs.clone(), false)));
        more = walk.go_on(MOST_COMMITS)?;
    }
    Ok(Arc::new(Log::of(&walk.found, refs, !more)))
}

pub fn log_after(root: &Path, before: &Log) -> Result<Option<Log>, GitError> {
    let repo = opened(root)?;
    let refs = Refs::read(&repo)?;
    if refs == before.refs {
        return Ok(None);
    }
    let known = |id: CommitId| {
        let at = before.place_of(id)?;
        before.commit(at).map(Arc::clone)
    };
    let mut walk = Walk::from(&repo, &refs, &known)?;
    let more = walk.go_on(MOST_COMMITS)?;
    Ok(Some(Log::of(&walk.found, refs, !more)))
}

fn opened(root: &Path) -> Result<gix::Repository, GitError> {
    let mut repo = repo::open(root)?;
    repo.object_cache_size_if_unset(OBJECT_CACHE);
    Ok(repo)
}
