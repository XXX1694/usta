use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use super::commit::{Commit, CommitId};
use super::graph::{self, Graph};
use super::refs::{Name, Refs};
use super::standing::{self, Distance, Reached, Standing};
use super::walk::{Known, Walk};
use crate::error::GitError;
use crate::repo;

pub const FIRST_PART: usize = 400;
const NEAR: usize = 100;
pub const MOST_COMMITS: usize = 200_000;
const OBJECT_CACHE: usize = 4 * 1024 * 1024;

pub struct Log {
    pub(super) graph: Graph,
    reached: Reached,
    pub(super) refs: Refs,
    pub(super) end: End,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum End {
    #[default]
    First,
    Reading,
    Shallow,
    TooLong,
    Broken,
}

#[derive(Clone, Debug, Default)]
pub struct Telling {
    pub commits: Vec<Commit>,
    pub names: Vec<Name>,
    pub trunk: Option<String>,
}

impl Log {
    fn of(found: &[Arc<Commit>], aside: &HashSet<CommitId>, refs: Refs, end: End) -> Self {
        let graph = Graph::by_date(found);
        let reached = standing::reached(&graph, &refs, aside);
        Self {
            graph,
            reached,
            refs,
            end,
        }
    }

    fn read(
        repo: &gix::Repository,
        refs: Refs,
        most: usize,
        known: Known<'_>,
        first: impl FnOnce(Self),
    ) -> Self {
        let mut walk = Walk::from(repo, &refs.shallow, refs.tips(), known);
        let mut more = walk.go_on(FIRST_PART.min(most));
        if more {
            let (found, aside) = with_where_i_am(repo, &refs, known, &walk.found);
            first(Self::of(&found, &aside, refs.clone(), End::Reading));
            more = walk.go_on(most);
        }
        let end = match (more, walk.broken) {
            (true, _) => End::TooLong,
            (_, true) => End::Broken,
            _ if !refs.shallow.is_empty() => End::Shallow,
            _ => End::First,
        };
        if more {
            let (found, aside) = with_where_i_am(repo, &refs, known, &walk.found);
            return Self::of(&found, &aside, refs, end);
        }
        Self::of(&walk.found, &HashSet::new(), refs, end)
    }

    pub fn told(telling: Telling) -> Self {
        let found: Vec<Arc<Commit>> = telling.commits.into_iter().map(Arc::new).collect();
        let refs = Refs::told(telling.names, telling.trunk);
        Self::of(&found, &HashSet::new(), refs, End::First)
    }

    pub fn len(&self) -> usize {
        self.graph.len()
    }

    pub fn is_empty(&self) -> bool {
        self.graph.len() == 0
    }

    pub fn is_whole(&self) -> bool {
        self.end != End::Reading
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
        at.map_or_else(Standing::default, |at| self.reached.standing(at))
    }

    pub fn has_server(&self) -> bool {
        self.refs.has_server()
    }

    pub fn has_only_origin(&self) -> bool {
        self.refs.has_only_origin()
    }

    pub fn is_on_origin(&self, id: CommitId) -> bool {
        self.place_of(id)
            .is_some_and(|at| self.reached.is_on_origin(at))
    }

    pub(super) fn distances(&self, names: &[Name]) -> HashMap<String, Distance> {
        if self.end == End::Reading {
            return HashMap::new();
        }
        let distance = |name: &Name| {
            let copy = self.refs.copy_of(name)?;
            let (here, there) = (self.graph.row_of(name.at)?, self.graph.row_of(copy.at)?);
            let distance = standing::distance(&self.graph, here, there)?;
            Some((name.text.clone(), distance))
        };
        names.iter().filter_map(distance).collect()
    }
}

fn with_where_i_am(
    repo: &gix::Repository,
    refs: &Refs,
    known: Known<'_>,
    found: &[Arc<Commit>],
) -> (Vec<Arc<Commit>>, HashSet<CommitId>) {
    let mut have: HashSet<CommitId> = found.iter().map(|commit| commit.id).collect();
    let mut found = found.to_vec();
    let mut aside = HashSet::new();
    for tip in refs.checked_out() {
        if have.contains(&tip) {
            continue;
        }
        let mut near = Walk::from(repo, &refs.shallow, std::iter::once(tip), known);
        near.go_on(NEAR);
        let mut new = near.found;
        new.retain(|commit| have.insert(commit.id));
        aside.extend(new.iter().map(|commit| commit.id));
        found.extend(new);
    }
    (found, aside)
}

pub fn read_log(root: &Path, first: impl FnOnce(Arc<Log>)) -> Result<Arc<Log>, GitError> {
    read_up_to(root, MOST_COMMITS, first)
}

fn read_up_to(
    root: &Path,
    most: usize,
    first: impl FnOnce(Arc<Log>),
) -> Result<Arc<Log>, GitError> {
    let repo = opened(root)?;
    let refs = Refs::read(&repo)?;
    let log = Log::read(&repo, refs, most, &|_| None, |part| first(Arc::new(part)));
    Ok(Arc::new(log))
}

pub fn log_after(root: &Path, before: &Log) -> Result<Option<Log>, GitError> {
    let repo = opened(root)?;
    let refs = Refs::read(&repo)?;
    if refs == before.refs {
        return Ok(None);
    }
    let moved: HashSet<CommitId> = match refs.shallow == before.refs.shallow {
        true => HashSet::new(),
        false => {
            let edges = refs.shallow.iter().chain(&before.refs.shallow);
            edges.copied().collect()
        }
    };
    let known = |id: CommitId| {
        let at = before.place_of(id).filter(|_| !moved.contains(&id))?;
        before.commit(at).map(Arc::clone)
    };
    Ok(Some(Log::read(&repo, refs, MOST_COMMITS, &known, |_| ())))
}

fn opened(root: &Path) -> Result<gix::Repository, GitError> {
    let mut repo = repo::open(root).map_err(|error| match error {
        GitError::NotARepository(path) if has_git(root) => GitError::Unreadable(path),
        other => other,
    })?;
    repo.object_cache_size_if_unset(OBJECT_CACHE);
    Ok(repo)
}

fn has_git(root: &Path) -> bool {
    root.ancestors().any(|folder| folder.join(".git").exists())
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;
    use crate::history::View;

    #[test]
    fn a_history_that_is_too_long_says_so_and_keeps_where_i_am() {
        crate::isolate();
        let folder = tempfile::tempdir().unwrap();
        let git = |args: &[&str]| {
            let name = [
                "-c",
                "user.name=Usta",
                "-c",
                "user.email=usta@example.invalid",
            ];
            let mut command = Command::new("/usr/bin/git");
            command.current_dir(folder.path()).args(name).args(args);
            assert!(command.status().unwrap().success());
        };
        git(&["init", "--quiet", "-b", "main"]);
        for step in ["one", "two", "three", "four", "five"] {
            git(&["commit", "--quiet", "--allow-empty", "-m", step]);
        }
        git(&["checkout", "--quiet", "--detach", "main~4"]);
        let log = read_up_to(folder.path(), 2, |_| ()).unwrap();
        assert_eq!(log.end, End::TooLong);
        let seen = log.seen(&View::default(), None);
        assert_eq!(seen.end(), End::TooLong);
        assert_eq!(seen.distance(), None);
        assert!(
            seen.head()
                .is_some_and(|head| seen.place_of(head).is_some())
        );
        let whole = read_up_to(folder.path(), 5, |_| ()).unwrap();
        assert_eq!((whole.end, whole.len()), (End::First, 5));
    }
}
