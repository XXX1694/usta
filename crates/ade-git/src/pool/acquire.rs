use std::fs;
use std::path::Path;

use super::{FEWEST_SLOTS, Fit, MOST_SLOTS, Pool, Slot};
use crate::error::GitError;
use crate::history::CommitId;
use crate::ignored::ignored_directories;
use crate::include::{LeftOut, Place, arrive, leave_no_empty_folder};
use crate::lease::Lease;
use crate::only_here::brought;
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

    pub fn hands_over(
        &self,
        index: u8,
        from: &[String],
        to: &str,
    ) -> Result<Option<Slot>, GitError> {
        let _guard = self.lock()?;
        self.existing(index)?;
        let lease = lease::read(&self.lease_path(index))?;
        let Some(lease) = lease.filter(|lease| from.contains(&lease.holder)) else {
            return Ok(None);
        };
        let base = self.base()?;
        let given = Lease::new(to, (&lease.branch, lease.made_its_branch));
        lease::write(&self.lease_path(index), &given)?;
        self.describe(index, base.as_deref()).map(Some)
    }

    pub fn reacquire(
        &self,
        index: u8,
        holder: &str,
        branch: &str,
        base: &str,
    ) -> Result<Slot, GitError> {
        let _guard = self.lock()?;
        let branch = self.checked_branch(branch)?;
        let base = repo::revision(base)?;
        let path = self.existing(index)?;
        let lease = lease::read(&self.lease_path(index))?;
        if lease.is_some_and(|lease| lease.holder == holder) {
            return self.describe(index, Some(base));
        }
        let ground = Ground {
            branch,
            start: base,
            is_new: false,
        };
        match self.fit(index, &path, base, &ground)? {
            Fit::Free => {}
            Fit::Busy => return Err(GitError::SlotTaken(index)),
            Fit::Keeps => return Err(GitError::SlotKeeps(index)),
        }
        recycle::recycle(self, index, &path, &ground)?;
        let left_out = self.equip(index, &path, &ignored_directories(&self.repo)?)?;
        Ok(Slot {
            left_out,
            ..self.lease_out(index, holder, (branch, ground.is_new), base)?
        })
    }

    fn take(
        &self,
        holder: &str,
        ground: &Ground<'_>,
        base: &str,
        seed: &[String],
    ) -> Result<Slot, GitError> {
        let _guard = self.lock()?;
        self.takes_locked(holder, ground, base, seed)
    }

    pub(super) fn takes_locked(
        &self,
        holder: &str,
        ground: &Ground<'_>,
        base: &str,
        seed: &[String],
    ) -> Result<Slot, GitError> {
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
                    recycle::recycle(self, index, &path, ground)?;
                    let left_out = self.equip(index, &path, seed)?;
                    return Ok(Slot {
                        left_out,
                        ..self.lease_out(index, holder, (branch, ground.is_new), base)?
                    });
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
        self.create(index, ground)?;
        let left_out = self.equip(index, &self.slot_path(index), seed)?;
        Ok(Slot {
            left_out,
            ..self.lease_out(index, holder, (branch, ground.is_new), base)?
        })
    }

    pub fn brings_along(&self, index: u8) -> Result<Vec<LeftOut>, GitError> {
        let _guard = self.lock()?;
        let path = self.existing(index)?;
        self.equip(index, &path, &[])
    }

    pub(crate) fn takes_its_own_away(&self, index: u8, path: &Path) -> Result<(), GitError> {
        let brought = brought::read(&self.brought_path(index));
        if brought.files.is_empty() || self.linked(path).is_none() {
            return Ok(());
        }
        for file in recycle::loose_files(path)? {
            let file = Path::new(&file);
            let place = path.join(file);
            if brought.holds_a_file(file, &place) {
                fs::remove_file(place)?;
                leave_no_empty_folder(path, file);
            }
        }
        Ok(())
    }

    pub(crate) fn equip(
        &self,
        index: u8,
        path: &Path,
        seed: &[String],
    ) -> Result<Vec<LeftOut>, GitError> {
        let record = self.brought_path(index);
        let mut brought = brought::read(&record);
        brought.takes(seed::seed(&self.repo, path, seed));
        let place = Place {
            project: &self.repo,
            slot: path,
            drafts: &self.drafts_path(index),
            room: seed::room_for_copies(&self.repo, path),
        };
        let left_out = arrive(&place, &mut brought.files);
        brought::write(&record, &brought)?;
        Ok(left_out)
    }

    fn create(&self, index: u8, ground: &Ground<'_>) -> Result<(), GitError> {
        lease::clear(&self.brought_path(index))?;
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
        Ok(())
    }
}
