use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::error::GitError;
use crate::history::CommitId;
use crate::lease::{self, Holders, Lease};
use crate::recycle;
use crate::repo;
use crate::run::Git;
use crate::seed;
use crate::snapshot;
use crate::usage;

const FEWEST_SLOTS: u8 = 1;
const MOST_SLOTS: u8 = 4;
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
}

impl Slot {
    pub fn keeps_only_saved_work(&self) -> bool {
        !self.dirty && (self.ahead == 0 || self.published)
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
        let _guard = self.lock()?;
        let branch = self.checked_branch(branch)?;
        let base = repo::revision(base)?;
        if from.is_some() && snapshot::has_branch(&repo::open(&self.repo)?, branch)? {
            return Err(GitError::BranchExists(branch.to_owned()));
        }
        let from = from.map(|from| from.to_string());
        let start = from.as_deref().unwrap_or(base);
        let indices = self.indices()?;
        for &index in &indices {
            let lease = lease::read(&self.lease_path(index))?;
            if lease.is_some_and(|lease| lease.holder == holder) {
                return self.describe(index, Some(base));
            }
        }
        for &index in &indices {
            let path = self.existing(index)?;
            if self.can_recycle(index, &path, base)? {
                recycle::recycle(self, &path, branch, start)?;
                return self.lease_out(index, holder, branch, base);
            }
        }
        let free = (FEWEST_SLOTS..=MOST_SLOTS)
            .find(|index| fs::symlink_metadata(self.slot_path(*index)).is_err())
            .filter(|_| indices.len() < usize::from(self.max_slots));
        let Some(index) = free else {
            return Err(GitError::PoolFull);
        };
        self.create(index, branch, start, seed)?;
        self.lease_out(index, holder, branch, base)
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
        if !self.can_recycle(index, &path, base)? {
            return Err(GitError::SlotTaken(index));
        }
        recycle::recycle(self, &path, branch, base)?;
        self.lease_out(index, holder, branch, base)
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

    fn let_go(&self, index: u8, path: &Path) -> Result<(), GitError> {
        lease::clear(&self.lease_path(index))?;
        if let Ok(folder) = File::open(path) {
            let _ = folder.set_modified(SystemTime::now());
        }
        Ok(())
    }

    pub fn recyclable(&self, index: u8, base: &str) -> Result<bool, GitError> {
        let path = self.existing(index)?;
        self.can_recycle(index, &path, repo::revision(base)?)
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
                path,
                branch: None,
                holder,
                dirty: false,
                ahead: 0,
                published: false,
            });
        };
        let ahead = match base {
            Some(base) => snapshot::ahead(&repo, base)?,
            None => 0,
        };
        Ok(Slot {
            index,
            path,
            branch: repo::branch(&repo)?,
            holder,
            dirty: !snapshot::statuses(&repo)?.is_empty(),
            ahead,
            published: ahead > 0 && snapshot::published(&repo)?,
        })
    }

    fn can_recycle(&self, index: u8, path: &Path, base: &str) -> Result<bool, GitError> {
        if lease::read(&self.lease_path(index))?.is_some() {
            return Ok(false);
        }
        let Some(repo) = self.linked(path) else {
            return Ok(false);
        };
        let has_tracked_changes = snapshot::statuses(&repo)?
            .iter()
            .any(|file| !file.is_untracked());
        Ok(!has_tracked_changes
            && (snapshot::ahead(&repo, base)? == 0 || snapshot::published(&repo)?))
    }

    fn create(&self, index: u8, branch: &str, base: &str, seed: &[String]) -> Result<(), GitError> {
        let path = self.slot_path(index);
        let target = repo::utf8(&path)?;
        let main = Git::at(&self.repo);
        main.run(&["worktree", "prune"])?;
        if snapshot::has_branch(&repo::open(&self.repo)?, branch)? {
            main.run(&["worktree", "add", "--quiet", target, branch])?;
        } else {
            main.run(&["worktree", "add", "--quiet", "-b", branch, target, base])?;
        }
        seed::seed(&self.repo, &path, seed);
        Ok(())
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
