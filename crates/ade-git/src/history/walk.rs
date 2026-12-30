use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::sync::Arc;

use super::commit::{Commit, CommitId};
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
    pub(super) broken: bool,
}

impl<'a> Walk<'a> {
    pub(super) fn from(
        repo: &'a gix::Repository,
        shallow: &[CommitId],
        tips: impl Iterator<Item = CommitId>,
        known: Known<'a>,
    ) -> Self {
        let mut walk = Self {
            repo,
            known,
            cut: shallow.iter().copied().collect(),
            authors: HashMap::new(),
            seen: HashSet::new(),
            queue: BinaryHeap::new(),
            waiting: HashMap::new(),
            turn: 0,
            found: Vec::new(),
            broken: false,
        };
        for tip in tips {
            walk.enter(tip);
        }
        walk
    }

    pub(super) fn go_on(&mut self, limit: usize) -> bool {
        while self.found.len() < limit {
            let Some((_, Reverse(turn))) = self.queue.pop() else {
                return false;
            };
            let Some(commit) = self.waiting.remove(&turn) else {
                continue;
            };
            for parent in &commit.parents {
                self.broken |= !self.enter(*parent);
            }
            self.found.push(commit);
        }
        !self.queue.is_empty()
    }

    fn enter(&mut self, id: CommitId) -> bool {
        if !self.seen.insert(id) {
            return true;
        }
        let commit = (self.known)(id).or_else(|| self.load(id).ok().flatten());
        let Some(commit) = commit else {
            return false;
        };
        self.queue.push((commit.seconds, Reverse(self.turn)));
        self.waiting.insert(self.turn, commit);
        self.turn += 1;
        true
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
        let author = match read.encoding {
            Some(_) => repo::written_in(name, read.encoding).into(),
            None => self.author(name),
        };
        Ok(Some(Arc::new(Commit {
            id,
            parents,
            subject: repo::written_in(read.message().summary().as_ref(), read.encoding).into(),
            author,
            seconds: read.committer().map_or(0, |committer| committer.seconds()),
        })))
    }

    fn author(&mut self, name: &gix::bstr::BStr) -> Arc<str> {
        if let Some(known) = self.authors.get(name as &[u8]) {
            return Arc::clone(known);
        }
        let kept: Arc<str> = repo::text(name).into();
        let key: &[u8] = name;
        self.authors.insert(key.into(), Arc::clone(&kept));
        kept
    }
}
