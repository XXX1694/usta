mod acquire;

use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::error::GitError;
use crate::hidden::unseen_edits;
use crate::ignored::ignored_directories;
use crate::include::LeftOut;
use crate::lease::{self, Holders, Lease};
use crate::recycle;
use crate::repo;
use crate::run::Git;
use crate::snapshot;
use crate::usage;

pub(crate) use acquire::Ground;

const FEWEST_SLOTS: u8 = 1;
const MOST_SLOTS: u8 = 16;
pub const MOST_FOR_A_PERSON: u8 = 4;
const FNV_OFFSET: u32 = 0x811c_9dc5;
const FNV_PRIME: u32 = 0x0100_0193;

#[derive(Clone, Debug)]
pub struct Pool {
    pub(crate) repo: PathBuf,
    pub(crate) common: PathBuf,
    pub(crate) home: PathBuf,
    pub(crate) max_slots: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Slot {
    pub index: u8,
    pub path: PathBuf,
    pub branch: Option<String>,
    pub holder: Option<String>,
    pub dirty: bool,
    pub ahead: u32,
    pub published: bool,
    pub hides_edits: bool,
    pub left_out: Vec<LeftOut>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fit {
    Free,
    Busy,
    Keeps,
}

impl Slot {
    pub fn keeps_only_saved_work(&self) -> bool {
        !self.dirty && !self.hides_edits && (self.ahead == 0 || self.published)
    }
}

impl Pool {
    pub fn new(repo: &Path, home_root: &Path, max_slots: u8) -> Result<Pool, GitError> {
        let main = repo::open(repo)?.main_repo()?;
        let root = repo::root(&main)?;
        fs::create_dir_all(home_root)?;
        let home = home_root.canonicalize()?.join(project_key(&root));
        fs::create_dir_all(&home)?;
        Ok(Pool {
            common: repo::common_dir(&main)?,
            repo: root,
            home: home.canonicalize()?,
            max_slots: max_slots.clamp(FEWEST_SLOTS, MOST_SLOTS),
        })
    }

    pub fn find(repo: &Path, home_root: &Path, max_slots: u8) -> Result<Option<Pool>, GitError> {
        let main = repo::open(repo)?.main_repo()?;
        let root = repo::root(&main)?;
        let Ok(home_root) = home_root.canonicalize() else {
            return Ok(None);
        };
        let home = home_root.join(project_key(&root));
        if !home.is_dir() {
            return Ok(None);
        }
        Ok(Some(Pool {
            common: repo::common_dir(&main)?,
            repo: root,
            home: home.canonicalize()?,
            max_slots: max_slots.clamp(FEWEST_SLOTS, MOST_SLOTS),
        }))
    }

    pub fn home(&self) -> &Path {
        &self.home
    }

    pub fn slots(&self) -> Result<Vec<Slot>, GitError> {
        let base = self.base()?;
        self.indices()?
            .into_iter()
            .map(|index| self.describe(index, base.as_deref()))
            .collect()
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
        recycle::recycle(self, &path, &ground)?;
        let left_out = self.equip(index, &path, &ignored_directories(&self.repo)?)?;
        Ok(Slot {
            left_out,
            ..self.lease_out(index, holder, branch, base)?
        })
    }

    pub fn release(&self, index: u8, holder: &str) -> Result<bool, GitError> {
        let _guard = self.lock()?;
        let path = self.existing(index)?;
        let lease = lease::read(&self.lease_path(index))?;
        if !lease.is_some_and(|lease| lease.holder == holder) {
            return Ok(false);
        }
        self.let_go(index, &path)?;
        Ok(true)
    }

    pub fn settle(&self, holders: &Holders) -> Result<Vec<u8>, GitError> {
        let _guard = self.lock()?;
        let base = self.base()?;
        let mut released = Vec::new();
        for index in self.indices()? {
            let lease = lease::read(&self.lease_path(index))?;
            if !lease.is_some_and(|lease| !holders.keeps(&lease)) {
                continue;
            }
            let slot = self.describe(index, base.as_deref())?;
            if slot.keeps_only_saved_work() {
                self.let_go(index, &slot.path)?;
                released.push(index);
            }
        }
        Ok(released)
    }

    pub fn hides_edits_of_nobody_here(&self, holders: &Holders) -> Result<bool, GitError> {
        for slot in self.slots()? {
            let lease = lease::read(&self.lease_path(slot.index))?;
            if slot.hides_edits && !lease.is_some_and(|lease| holders.keeps(&lease)) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn let_go(&self, index: u8, path: &Path) -> Result<(), GitError> {
        lease::clear(&self.lease_path(index))?;
        if let Ok(folder) = File::open(path) {
            let _ = folder.set_modified(SystemTime::now());
        }
        Ok(())
    }

    pub fn recyclable(&self, index: u8, base: &str) -> Result<bool, GitError> {
        let path = self.existing(index)?;
        let base = repo::revision(base)?;
        let ground = Ground {
            branch: base,
            start: base,
            is_new: true,
        };
        Ok(self.fit(index, &path, base, &ground)? == Fit::Free)
    }

    pub fn usage(&self, index: u8) -> Result<u64, GitError> {
        usage::bytes(&self.existing(index)?)
    }

    pub(crate) fn slot_path(&self, index: u8) -> PathBuf {
        self.home.join(format!("slot-{index}"))
    }

    pub(crate) fn lease_path(&self, index: u8) -> PathBuf {
        self.home.join(format!("slot-{index}.lease"))
    }

    pub(crate) fn brought_path(&self, index: u8) -> PathBuf {
        self.home.join(format!("slot-{index}.brought.json"))
    }

    pub(crate) fn drafts_path(&self, index: u8) -> PathBuf {
        self.home.join(format!("slot-{index}.coming"))
    }

    pub(crate) fn lock(&self) -> Result<File, GitError> {
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.home.join("pool.lock"))?;
        file.lock()?;
        Ok(file)
    }

    pub(crate) fn indices(&self) -> Result<Vec<u8>, GitError> {
        let mut found = Vec::new();
        for entry in fs::read_dir(&self.home)? {
            let entry = entry?;
            let index = entry.file_name().to_str().and_then(slot_index);
            if let Some(index) = index
                && entry.file_type()?.is_dir()
            {
                found.push(index);
            }
        }
        found.sort_unstable();
        Ok(found)
    }

    pub(crate) fn existing(&self, index: u8) -> Result<PathBuf, GitError> {
        let path = self.slot_path(index);
        let meta = fs::symlink_metadata(&path).map_err(|_| GitError::NoSuchSlot(index))?;
        if !meta.is_dir() {
            return Err(GitError::OutsidePool(path));
        }
        let real = path.canonicalize()?;
        if real.parent() != Some(self.home.as_path()) || real.file_name() != path.file_name() {
            return Err(GitError::OutsidePool(path));
        }
        Ok(real)
    }

    pub(crate) fn linked(&self, path: &Path) -> Option<gix::Repository> {
        let repo = repo::open(path).ok()?;
        let same_root = repo::root(&repo).ok()? == path;
        let same_store = repo::common_dir(&repo).ok()? == self.common;
        let linked = repo.kind() == gix::repository::Kind::LinkedWorkTree;
        (same_root && same_store && linked).then_some(repo)
    }

    pub(crate) fn base(&self) -> Result<Option<String>, GitError> {
        let repo = repo::open(&self.repo)?;
        if let Some(name) = snapshot::default_branch_in(&repo)? {
            let candidates = [
                format!("refs/heads/{name}"),
                format!("refs/remotes/origin/{name}"),
            ];
            for candidate in candidates {
                if repo.try_find_reference(candidate.as_str())?.is_some() {
                    return Ok(Some(candidate));
                }
            }
        }
        Ok(repo.head()?.id().map(|id| id.detach().to_hex().to_string()))
    }

    fn describe(&self, index: u8, base: Option<&str>) -> Result<Slot, GitError> {
        let path = self.existing(index)?;
        let holder = lease::read(&self.lease_path(index))?.map(|lease| lease.holder);
        let Some(repo) = self.linked(&path) else {
            return Ok(Slot {
                index,
                dirty: has_git_entry(&path),
                path,
                branch: None,
                holder,
                ahead: 0,
                published: false,
                hides_edits: false,
                left_out: Vec::new(),
            });
        };
        let ahead = match base {
            Some(base) => snapshot::ahead(&repo, base)?,
            None => 0,
        };
        let hides_edits = hides_edits(&path)?;
        Ok(Slot {
            index,
            path,
            branch: repo::branch(&repo)?,
            holder,
            dirty: !snapshot::statuses(&repo)?.is_empty(),
            ahead,
            published: ahead > 0 && snapshot::published(&repo)?,
            hides_edits,
            left_out: Vec::new(),
        })
    }

    pub(crate) fn fit(
        &self,
        index: u8,
        path: &Path,
        base: &str,
        ground: &Ground<'_>,
    ) -> Result<Fit, GitError> {
        if lease::read(&self.lease_path(index))?.is_some() {
            return Ok(Fit::Busy);
        }
        let Some(repo) = self.linked(path) else {
            return Ok(Fit::Busy);
        };
        let has_tracked_changes = snapshot::statuses(&repo)?
            .iter()
            .any(|file| !file.is_untracked());
        if has_tracked_changes
            || (snapshot::ahead(&repo, base)? > 0 && !snapshot::published(&repo)?)
        {
            return Ok(Fit::Busy);
        }
        let sieve = self.sieve(index, path);
        Ok(match recycle::would_lose(&repo, path, ground, &sieve)? {
            true => Fit::Keeps,
            false => Fit::Free,
        })
    }

    fn lease_out(
        &self,
        index: u8,
        holder: &str,
        branch: &str,
        base: &str,
    ) -> Result<Slot, GitError> {
        lease::write(&self.lease_path(index), &Lease::new(holder, branch))?;
        self.describe(index, Some(base))
    }

    fn checked_branch<'a>(&self, branch: &'a str) -> Result<&'a str, GitError> {
        repo::revision(branch)?;
        let output = Git::at(&self.repo).output(&["check-ref-format", "--branch", branch])?;
        let normalized = String::from_utf8_lossy(&output.stdout);
        if output.status.success() && normalized.trim_end() == branch {
            Ok(branch)
        } else {
            Err(GitError::InvalidName(branch.to_owned()))
        }
    }
}

pub(crate) fn has_git_entry(slot: &Path) -> bool {
    fs::symlink_metadata(slot.join(".git")).is_ok()
}

pub(crate) fn hides_edits(slot: &Path) -> Result<bool, GitError> {
    Ok(!unseen_edits(&Git::at(slot), slot, |_| true)?.is_empty())
}

fn slot_index(name: &str) -> Option<u8> {
    let index: u8 = name.strip_prefix("slot-")?.parse().ok()?;
    (index >= FEWEST_SLOTS && format!("slot-{index}") == name).then_some(index)
}

pub(crate) fn project_key(root: &Path) -> String {
    let name: String = root
        .file_name()
        .map(|name| name.to_string_lossy())
        .unwrap_or_default()
        .chars()
        .map(|letter| {
            if letter.is_ascii_alphanumeric() || matches!(letter, '-' | '_' | '.') {
                letter
            } else {
                '-'
            }
        })
        .collect();
    let hash = root
        .as_os_str()
        .as_encoded_bytes()
        .iter()
        .fold(FNV_OFFSET, |hash, byte| {
            (hash ^ u32::from(*byte)).wrapping_mul(FNV_PRIME)
        });
    format!("{}-{hash:08x}", name.trim_matches('.'))
}
