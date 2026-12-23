use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::sync::Arc;

use super::commit::{Commit, CommitId};
use super::refs::Refs;
use crate::error::GitError;
use crate::repo;

pub(super) type Known<'a> = &'a dyn Fn(CommitId) -> Option<Arc<Commit>>;

pub(super) struct Walk<'a> {
    repo: &'a gix::Repository,
    known: Known<'a>,
    cut: HashSet<CommitId>,
    authors: HashMap<Box<[u8]>, Arc<str>>,
    seen: HashSet<CommitId>,
    queue: BinaryHeap<(i64, Reverse<u32>)>,
    waiting: HashMap<u32, Arc<Commit>>,
    turn: u32,
    pub(super) found: Vec<Arc<Commit>>,
}

impl<'a> Walk<'a> {
    pub(super) fn from(
        repo: &'a gix::Repository,
        refs: &Refs,
        known: Known<'a>,
    ) -> Result<Self, GitError> {
        let mut walk = Self {
            repo,
            known,
            cut: refs.shallow.iter().copied().collect(),
            authors: HashMap::new(),
            seen: HashSet::new(),
            queue: BinaryHeap::new(),
            waiting: HashMap::new(),
            turn: 0,
            found: Vec::new(),
        };
        for tip in refs.tips() {
            walk.enter(tip)?;
        }
        Ok(walk)
    }

    pub(super) fn go_on(&mut self, limit: usize) -> Result<bool, GitError> {
        while self.found.len() < limit {
            let Some((_, Reverse(turn))) = self.queue.pop() else {
                return Ok(false);
            };
            let Some(commit) = self.waiting.remove(&turn) else {
                continue;
            };
            for parent in &commit.parents {
                self.enter(*parent)?;
            }
            self.found.push(commit);
        }
        Ok(!self.queue.is_empty())
    }

    fn enter(&mut self, id: CommitId) -> Result<(), GitError> {
        if !self.seen.insert(id) {
            return Ok(());
        }
        let commit = match (self.known)(id) {
            Some(commit) => Some(commit),
            None => self.load(id)?,
        };
        if let Some(commit) = commit {
            self.queue.push((commit.seconds, Reverse(self.turn)));
            self.waiting.insert(self.turn, commit);
            self.turn += 1;
        }
        Ok(())
    }

    fn load(&mut self, id: CommitId) -> Result<Option<Arc<Commit>>, GitError> {
        let Some(object) = self.repo.try_find_object(id.0)? else {
            return Ok(None);
        };
        if object.kind != gix::object::Kind::Commit {
            return Ok(None);
        }
        let commit = object.into_commit();
        let read = commit.decode()?;
        let parents = if self.cut.contains(&id) {
            Box::default()
        } else {
            read.parents().map(CommitId).collect()
        };
        let name = read.author().map(|author| author.name).unwrap_or_default();
        let author = match self.authors.get(name as &[u8]) {
            Some(known) => Arc::clone(known),
            None => {
                let kept: Arc<str> = repo::text(name).into();
                let key: &[u8] = name;
                self.authors.insert(key.into(), Arc::clone(&kept));
                kept
            }
        };
        Ok(Some(Arc::new(Commit {
            id,
            parents,
            subject: repo::text(read.message().summary().as_ref()).into(),
            author,
            seconds: read.committer().map_or(0, |committer| committer.seconds()),
        })))
    }
}
