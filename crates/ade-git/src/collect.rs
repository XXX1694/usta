use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use chrono::Local;

use crate::backup;
use crate::error::GitError;
use crate::hidden::unseen_edits;
use crate::lease::{self, Holders, Lease};
use crate::only_here::{OnlyHere, Sieve, brought};
use crate::pool::Pool;
use crate::repo;
use crate::run::{Git, args};
use crate::snapshot;

const KEPT: &str = "kept";
const STAMP: &str = "%Y-%m-%d %H-%M";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Collected {
    pub removed: Vec<u8>,
    pub kept_dirty: Vec<u8>,
    pub kept_files: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    MovedOut,
    Deleted,
}

enum Verdict {
    Remove,
    HasWork,
    HasFiles,
}

impl Pool {
    pub fn collect(&self, holders: &Holders, older_than: Duration) -> Result<Collected, GitError> {
        self.collect_after(holders, older_than, |_| {})
    }

    pub fn collect_after(
        &self,
        holders: &Holders,
        older_than: Duration,
        leave: impl Fn(&Path),
    ) -> Result<Collected, GitError> {
        let _guard = self.lock()?;
        Git::at(&self.repo).run(&["worktree", "prune"])?;
        let base = self.base()?;
        let mut collected = Collected::default();
        for index in self.indices()? {
            let Ok(path) = self.existing(index) else {
                continue;
            };
            let lease = lease::read(&self.lease_path(index))?;
            let held = lease.as_ref().is_some_and(|lease| holders.keeps(lease));
            if held || age(&path, lease.as_ref())? < older_than {
                continue;
            }
            match self.judge(index, &path, base.as_deref(), &leave)? {
                Verdict::HasWork => collected.kept_dirty.push(index),
                Verdict::HasFiles => collected.kept_files.push(index),
                Verdict::Remove => {
                    self.tear_down(index, &path)?;
                    collected.removed.push(index);
                }
            }
        }
        Ok(collected)
    }

    pub fn only_here(&self, index: u8, leave: impl Fn(&Path)) -> Result<OnlyHere, GitError> {
        let _guard = self.lock()?;
        let path = self.existing(index)?;
        let is_held = lease::read(&self.lease_path(index))?.is_some();
        if is_held || self.linked(&path).is_none() {
            return Ok(OnlyHere::default());
        }
        leave(&path);
        self.sieve(index, &path).finds()
    }

    pub fn remove(
        &self,
        index: u8,
        holders: &Holders,
        (agreed, fate): (&OnlyHere, Fate),
    ) -> Result<Option<PathBuf>, GitError> {
        let _guard = self.lock()?;
        let path = self.existing(index)?;
        let lease = lease::read(&self.lease_path(index))?;
        if lease.is_some_and(|lease| holders.keeps(&lease)) {
            return Err(GitError::SlotTaken(index));
        }
        if self.has_work(&path, self.base()?.as_deref())? {
            return Err(GitError::SlotDirty);
        }
        let found = self.sieve(index, &path).finds()?;
        if found != *agreed {
            return Err(GitError::ChangedMeanwhile(found.paths()));
        }
        let place = match fate {
            Fate::Deleted => None,
            Fate::MovedOut => Some(self.place_for(&path)?),
        };
        if let Some(place) = &place {
            let inside = self.worktrees_in(&path)?;
            found.move_to(&path, place)?;
            self.follow(&inside, place)?;
        }
        self.tear_down(index, &path)?;
        Ok(place)
    }

    fn sieve<'a>(&'a self, index: u8, path: &'a Path) -> Sieve<'a> {
        Sieve::new(&self.repo, path, brought::read(&self.brought_path(index)))
    }

    fn judge(
        &self,
        index: u8,
        path: &Path,
        base: Option<&str>,
        leave: impl Fn(&Path),
    ) -> Result<Verdict, GitError> {
        if self.has_work(path, base)? {
            return Ok(Verdict::HasWork);
        }
        if self.linked(path).is_none() {
            return Ok(Verdict::Remove);
        }
        leave(path);
        Ok(match self.sieve(index, path).finds_any()? {
            true => Verdict::HasFiles,
            false => Verdict::Remove,
        })
    }

    fn has_work(&self, path: &Path, base: Option<&str>) -> Result<bool, GitError> {
        let Some(repo) = self.linked(path) else {
            return Ok(fs::symlink_metadata(path.join(".git")).is_ok());
        };
        let is_edited = !snapshot::statuses(&repo)?.is_empty()
            || !unseen_edits(&Git::at(path), path, |_| true)?.is_empty();
        if is_edited {
            return Ok(true);
        }
        match base {
            Some(base) => Ok(snapshot::ahead(&repo, base)? > 0 && !snapshot::published(&repo)?),
            None => Ok(false),
        }
    }

    fn tear_down(&self, index: u8, path: &Path) -> Result<(), GitError> {
        match self.linked(path) {
            Some(repo) => {
                backup::hand_over(&repo::git_dir(&repo)?, &self.common)?;
                Git::at(&self.repo).run(&["worktree", "remove", repo::utf8(path)?])?;
            }
            None => fs::remove_dir_all(path)?,
        }
        lease::clear(&self.brought_path(index))?;
        lease::clear(&self.lease_path(index))
    }

    fn worktrees_in(&self, slot: &Path) -> Result<Vec<PathBuf>, GitError> {
        let list = Git::at(&self.repo).run(&["worktree", "list", "--porcelain", "-z"])?;
        let known = list.split(|byte| *byte == 0);
        Ok(known
            .filter_map(|line| line.strip_prefix(b"worktree "))
            .filter_map(|path| Path::new(OsStr::from_bytes(path)).strip_prefix(slot).ok())
            .filter(|inside| !inside.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .collect())
    }

    fn follow(&self, worktrees: &[PathBuf], place: &Path) -> Result<(), GitError> {
        let moved: Vec<PathBuf> = worktrees
            .iter()
            .map(|inside| place.join(inside))
            .filter(|path| path.is_dir())
            .collect();
        if moved.is_empty() {
            return Ok(());
        }
        let moved: Vec<&str> = moved
            .iter()
            .map(|path| repo::utf8(path))
            .collect::<Result<_, _>>()?;
        Git::at(&self.repo).run(&args(&[&["worktree", "repair"], &moved]))?;
        Ok(())
    }

    fn place_for(&self, slot: &Path) -> Result<PathBuf, GitError> {
        let branch = self.linked(slot).map(|repo| repo::branch(&repo));
        let name = branch.transpose()?.flatten().unwrap_or_default();
        let name = name.replace('/', "-");
        let named = format!("{name} {}", Local::now().format(STAMP));
        let shelf = self.home.join(KEPT);
        fs::create_dir_all(&shelf)?;
        let mut place = shelf.join(named.trim());
        let mut number = 2;
        while let Err(error) = fs::create_dir(&place) {
            if error.kind() != std::io::ErrorKind::AlreadyExists {
                return Err(error.into());
            }
            place = shelf.join(format!("{} {number}", named.trim()));
            number += 1;
        }
        Ok(place)
    }
}

fn age(path: &Path, lease: Option<&Lease>) -> Result<Duration, GitError> {
    let touched = fs::symlink_metadata(path)?.modified()?;
    let latest = lease.map_or(touched, |lease| lease.taken_at().max(touched));
    Ok(SystemTime::now()
        .duration_since(latest)
        .unwrap_or(Duration::ZERO))
}
