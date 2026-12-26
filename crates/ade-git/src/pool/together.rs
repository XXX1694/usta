use std::path::PathBuf;

use super::acquire::Ground;
use super::{Fit, MOST_SLOTS, Pool, Slot};
use crate::error::GitError;
use crate::history::CommitId;
use crate::run::Git;
use crate::{lease, repo, usage};

pub struct Wanted {
    pub holder: String,
    pub branch: String,
}

impl Pool {
    pub(crate) fn held_by(&self, holder: &str) -> Result<Option<u8>, GitError> {
        for index in self.indices()? {
            let lease = lease::read(&self.lease_path(index))?;
            if lease.is_some_and(|lease| lease.holder == holder) {
                return Ok(Some(index));
            }
        }
        Ok(None)
    }

    pub fn copy_of(&self, holder: &str) -> Result<Option<(u8, PathBuf)>, GitError> {
        let _guard = self.lock()?;
        let index = self.held_by(holder)?;
        let found = index.map(|index| Ok((index, self.existing(index)?)));
        found.transpose()
    }

    fn free_from(&self, start: &str, base: &str) -> Result<usize, GitError> {
        let indices = self.indices()?;
        let ground = Ground {
            branch: start,
            start,
            is_new: true,
        };
        let most = usize::from(self.max_slots.min(MOST_SLOTS));
        let mut free = most.saturating_sub(indices.len());
        for index in indices {
            let path = self.existing(index)?;
            if self.fit(index, &path, base, &ground)? == Fit::Free {
                free += 1;
            }
        }
        Ok(free)
    }

    pub fn free_for(&self, start: &CommitId) -> Result<usize, GitError> {
        let _guard = self.lock()?;
        let start = start.to_string();
        let base = self.base()?.unwrap_or_else(|| start.clone());
        self.free_from(&start, &base)
    }

    pub fn weight_of_a_copy(&self) -> Result<u64, GitError> {
        if let Some(index) = self.indices()?.first() {
            return usage::bytes(&self.existing(*index)?);
        }
        let list = ["ls-files", "-z", "--cached"];
        let told = Git::at(&self.repo).run(&list)?;
        let told = String::from_utf8_lossy(&told);
        let files = told.split('\0').filter(|path| !path.is_empty());
        let sizes = files.filter_map(|path| self.repo.join(path).symlink_metadata().ok());
        Ok(sizes.map(|about| about.len()).sum())
    }

    pub fn acquire_together(
        &self,
        wanted: &[Wanted],
        start: &CommitId,
        seed: &[String],
    ) -> Result<Vec<Slot>, GitError> {
        let _guard = self.lock()?;
        let start = start.to_string();
        let base = self.base()?.unwrap_or_else(|| start.clone());
        let mut missing = Vec::new();
        for one in wanted {
            if self.held_by(&one.holder)?.is_none() {
                missing.push(one.holder.as_str());
            }
        }
        let free = self.free_from(&start, &base)?;
        if free < missing.len() {
            let needed = missing.len();
            return Err(GitError::TooFewSlots { needed, free });
        }
        let mut taken = Vec::with_capacity(wanted.len());
        for one in wanted {
            if let Some(index) = self.held_by(&one.holder)? {
                taken.push(self.describe(index, Some(&base))?);
                continue;
            }
            let ground = Ground {
                branch: &one.branch,
                start: &start,
                is_new: true,
            };
            match self.takes_locked(&one.holder, &ground, &base, seed) {
                Ok(slot) => taken.push(slot),
                Err(error) => {
                    self.gives_back(&missing, &start);
                    return Err(error);
                }
            }
        }
        Ok(taken)
    }

    fn gives_back(&self, holders: &[&str], start: &str) {
        for holder in holders {
            let _ = self.gives_one_back(holder, start);
        }
    }

    fn gives_one_back(&self, holder: &str, start: &str) -> Result<(), GitError> {
        let Some(index) = self.held_by(holder)? else {
            return Ok(());
        };
        let path = self.existing(index)?;
        self.takes_its_own_away(index, &path)?;
        let branch = self.linked(&path).map(|repo| repo::branch(&repo));
        if let Some(branch) = branch.transpose()?.flatten() {
            let slot = Git::at(&path);
            slot.run(&["switch", "--quiet", "--detach", start])?;
            slot.run(&["branch", "--quiet", "-D", &branch])?;
        }
        self.let_go(index, &path)
    }
}
