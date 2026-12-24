use std::fs;

use super::{FEWEST_SLOTS, Fit, MOST_SLOTS, Pool, Slot};
use crate::error::GitError;
use crate::history::CommitId;
use crate::only_here::brought::{self, Brought};
use crate::recycle;
use crate::run::Git;
use crate::snapshot::{self, free_branch};
use crate::{lease, repo, seed};

const TRIES: usize = 5;

pub(crate) struct Ground<'a> {
    pub(crate) branch: &'a str,
    pub(crate) start: &'a str,
    pub(crate) is_new: bool,
}

impl Pool {
    pub fn acquire(
        &self,
        holder: &str,
        branch: &str,
        base: &str,
        seed: &[String],
    ) -> Result<Slot, GitError> {
        self.acquire_from(holder, branch, (base, None), seed)
    }

    pub fn acquire_from(
        &self,
        holder: &str,
        branch: &str,
        (base, from): (&str, Option<CommitId>),
        seed: &[String],
    ) -> Result<Slot, GitError> {
        let from = from.map(|from| from.to_string());
        let ground = Ground {
            branch,
            start: from.as_deref().unwrap_or(base),
            is_new: from.is_some(),
        };
        self.take(holder, &ground, base, seed)
    }

    pub fn acquire_new(
        &self,
        holder: &str,
        wanted: &str,
        (base, from): (&str, Option<CommitId>),
        seed: &[String],
    ) -> Result<Slot, GitError> {
        let from = from.map(|from| from.to_string());
        let start = from.as_deref().unwrap_or(base);
        for _ in 0..TRIES {
            let ground = Ground {
                branch: &free_branch(&self.repo, wanted)?,
                start,
                is_new: true,
            };
            match self.take(holder, &ground, base, seed) {
                Err(GitError::BranchExists(_)) => {}
                taken => return taken,
            }
        }
        Err(GitError::BranchExists(wanted.to_owned()))
    }

    fn take(
        &self,
        holder: &str,
        ground: &Ground<'_>,
        base: &str,
        seed: &[String],
    ) -> Result<Slot, GitError> {
        let _guard = self.lock()?;
        let branch = self.checked_branch(ground.branch)?;
        let base = repo::revision(base)?;
        if ground.is_new && snapshot::has_branch(&repo::open(&self.repo)?, branch)? {
            return Err(GitError::BranchExists(branch.to_owned()));
        }
        let indices = self.indices()?;
        for &index in &indices {
            let lease = lease::read(&self.lease_path(index))?;
            if lease.is_some_and(|lease| lease.holder == holder) {
                return self.describe(index, Some(base));
            }
        }
        let mut some_keep = false;
        for &index in &indices {
            let path = self.existing(index)?;
            match self.fit(index, &path, base, ground)? {
                Fit::Free => {
                    recycle::recycle(self, &path, ground)?;
                    return self.lease_out(index, holder, branch, base);
                }
                Fit::Keeps => some_keep = true,
                Fit::Busy => {}
            }
        }
        let free = (FEWEST_SLOTS..=MOST_SLOTS)
            .find(|index| fs::symlink_metadata(self.slot_path(*index)).is_err())
            .filter(|_| indices.len() < usize::from(self.max_slots));
        let Some(index) = free else {
            return Err(match some_keep {
                true => GitError::PoolKeeps,
                false => GitError::PoolFull,
            });
        };
        self.create(index, ground, seed)?;
        self.lease_out(index, holder, branch, base)
    }

    fn create(&self, index: u8, ground: &Ground<'_>, seed: &[String]) -> Result<(), GitError> {
        let path = self.slot_path(index);
        let target = repo::utf8(&path)?;
        let branch = ground.branch;
        let main = Git::at(&self.repo);
        main.run(&["worktree", "prune"])?;
        if !ground.is_new && snapshot::has_branch(&repo::open(&self.repo)?, branch)? {
            main.run(&["worktree", "add", "--quiet", target, branch])?;
        } else {
            let add = ["worktree", "add", "--quiet", "-b", branch, target];
            main.run(&[add.as_slice(), &[ground.start]].concat())?;
        }
        let folders = seed::seed(&self.repo, &path, seed);
        brought::write(&self.brought_path(index), &Brought::of(folders))
    }
}
