use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::checkpoint::{Checkpoints, Keepsake};
use crate::error::GitError;
use crate::history::CommitId;
use crate::lease;
use crate::pool::Pool;
use crate::repo;
use crate::run::Git;
use crate::snapshot;

const MOST_NAMED: usize = 20;
const BEGAN_FROM: [&str; 6] = [
    "BISECT_START",
    "MERGE_AUTOSTASH",
    "rebase-merge/orig-head",
    "rebase-merge/autostash",
    "rebase-apply/orig-head",
    "rebase-apply/autostash",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StaysFor {
    InUse,
    Changed,
    NotSaved(String),
    OwnFiles(Vec<String>),
    LooseCommits,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Retired {
    Left,
    WasGone,
    Stays(StaysFor),
}

#[cfg(target_os = "macos")]
fn somebody_stands_in(folder: &Path) -> bool {
    crate::processes::stand_in(folder)
}

#[cfg(not(target_os = "macos"))]
fn somebody_stands_in(_: &Path) -> bool {
    false
}

fn stands_on(path: &Path) -> Result<Vec<CommitId>, GitError> {
    let own = repo::git_dir(&repo::open(path)?)?;
    let mut all = Vec::from_iter(CommitId::head_of(path)?);
    for name in BEGAN_FROM {
        match fs::read_to_string(own.join(name)) {
            Ok(commit) => all.extend(CommitId::parse(commit.trim())),
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(all)
}

fn is_only_here(path: &Path, commit: &str) -> Result<bool, GitError> {
    let held_by_none = [
        "rev-list",
        "--max-count=1",
        commit,
        "--not",
        "--branches",
        "--remotes",
        "--tags",
    ];
    Ok(!Git::at(path).run(&held_by_none)?.is_empty())
}

fn has_loose_commits(path: &Path) -> Result<bool, GitError> {
    for commit in stands_on(path)? {
        if is_only_here(path, &commit.to_string())? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn move_out(from: &Path, to: &Path, file: &str) -> Result<(), GitError> {
    let file = repo::relative(file)?;
    let target = to.join(file);
    if let Some(above) = target.parent() {
        fs::create_dir_all(above)?;
    }
    match fs::rename(from.join(file), target) {
        Err(error) if error.kind() != ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}

pub fn forget_branch(project: &Path, branch: &str, head: &str) -> Result<bool, GitError> {
    let branch = repo::revision(branch)?;
    let git = Git::at(project);
    let name = format!("refs/heads/{branch}");
    let tip = git.text(&["rev-parse", "--verify", "--quiet", &name]);
    if tip.is_ok_and(|tip| tip != head) || !snapshot::has_branch(&repo::open(project)?, branch)? {
        return Ok(false);
    }
    let published = [
        "for-each-ref",
        "--count=1",
        "--contains",
        head,
        "refs/remotes",
    ];
    if !git.run(&published)?.is_empty() {
        return Ok(false);
    }
    git.succeeds(&["branch", "--quiet", "-D", branch])
}

const KEPT_BRANCH: &str = "task/kept";

impl Pool {
    fn keepsake_of(
        &self,
        (index, path): (u8, &Path),
        holder: &str,
        rests_on: &str,
    ) -> Result<Keepsake, GitError> {
        let lease = lease::read(&self.lease_path(index))?;
        let made = lease.filter(|lease| lease.made_its_branch);
        let points = Checkpoints::of(path, holder)?;
        let mut kept = points.keep_for_long(&self.repo, rests_on)?;
        kept.made_its_branch = made.is_some_and(|made| kept.branch == Some(made.branch));
        Ok(kept)
    }

    pub fn keeps_for_long(
        &self,
        holder: &str,
        rests_on: &str,
    ) -> Result<Option<Keepsake>, GitError> {
        let _guard = self.lock()?;
        let Some(index) = self.held_by(holder)? else {
            return Ok(None);
        };
        let path = self.existing(index)?;
        self.keepsake_of((index, &path), holder, rests_on).map(Some)
    }

    fn still_has(&self, commit: Option<&str>) -> Result<Option<CommitId>, GitError> {
        let Some(commit) = commit.and_then(CommitId::parse) else {
            return Ok(None);
        };
        let wanted = commit.to_string() + "^{commit}";
        let look = ["rev-parse", "--verify", "--quiet", &wanted];
        let is_here = Git::at(&self.repo).succeeds(&look)?;
        Ok(is_here.then_some(commit))
    }

    pub fn brings_back(
        &self,
        holder: &str,
        kept: &Keepsake,
        base: &str,
        seed: &[String],
    ) -> Result<(u8, PathBuf), GitError> {
        let known = self.copy_of(holder)?;
        let is_new = known.is_none();
        let (index, path) = match known {
            Some(known) => known,
            None => {
                let slot = match kept.branch.as_deref() {
                    Some(branch) => self.acquire(holder, branch, base, seed)?,
                    None => {
                        let from = self.still_has(kept.head.as_deref())?;
                        self.acquire_new(holder, KEPT_BRANCH, (base, from), seed)?
                    }
                };
                (slot.index, slot.path)
            }
        };
        Checkpoints::returns(&self.repo, holder, kept, (&path, is_new))?;
        Ok((index, path))
    }

    pub fn needs_no_keepsake(&self, holder: &str, kept: &Keepsake) -> Result<bool, GitError> {
        let Some((_, path)) = self.copy_of(holder)? else {
            return Ok(false);
        };
        let is_the_same = Checkpoints::of(&path, holder)?.print()? == kept.print;
        if is_the_same {
            Checkpoints::forget_keepsakes(&self.repo, holder)?;
        }
        Ok(is_the_same)
    }

    fn gives_branches_to_loose_commits(
        &self,
        path: &Path,
    ) -> Result<Vec<(String, String)>, GitError> {
        let mut made = Vec::new();
        for commit in stands_on(path)? {
            let commit = commit.to_string();
            if is_only_here(path, &commit)? {
                let branch = snapshot::free_branch(&self.repo, KEPT_BRANCH)?;
                Git::at(&self.repo).run(&["branch", &branch, &commit])?;
                made.push((commit, branch));
            }
        }
        Ok(made)
    }

    pub fn takes_away(
        &self,
        index: u8,
        holder: &str,
        rests_on: &str,
        leave: impl Fn(&Path),
    ) -> Result<Keepsake, GitError> {
        let _guard = self.lock()?;
        let path = self.existing(index)?;
        let lease = lease::read(&self.lease_path(index))?;
        let is_its_own = lease.is_some_and(|lease| lease.holder == holder);
        if !is_its_own || somebody_stands_in(&path) {
            return Err(GitError::SlotTaken(index));
        }
        let made = self.gives_branches_to_loose_commits(&path)?;
        self.takes_its_own_away(index, &path)?;
        leave(&path);
        let mut kept = self.keepsake_of((index, &path), holder, rests_on)?;
        let of_the_head = made
            .into_iter()
            .find(|(commit, _)| Some(commit) == kept.head.as_ref());
        if let Some((_, branch)) = of_the_head {
            (kept.branch, kept.made_its_branch) = (Some(branch), true);
        }
        let own = self.sieve(index, &path).finds()?;
        if !own.is_empty() || !kept.left_out.is_empty() {
            let place = self.place_for(&path)?;
            own.move_to(&path, &place)?;
            for file in std::mem::take(&mut kept.left_out) {
                move_out(&path, &place, file.trim_end_matches('/'))?;
            }
        }
        self.tears_down_what_is_saved(index, &path)?;
        Ok(kept)
    }

    fn why_it_stays(
        &self,
        (index, path): (u8, &Path),
        holder: &str,
        kept: &Keepsake,
        leave: impl Fn(&Path),
    ) -> Result<Option<StaysFor>, GitError> {
        if somebody_stands_in(path) {
            return Ok(Some(StaysFor::InUse));
        }
        if let Some(file) = kept.left_out.first() {
            return Ok(Some(StaysFor::NotSaved(file.clone())));
        }
        let points = Checkpoints::of(path, holder)?;
        let stands_at = Git::at(path).text(&["rev-parse", "--verify", "--quiet", "HEAD"]);
        if points.print()? != kept.print || stands_at.ok() != kept.head {
            return Ok(Some(StaysFor::Changed));
        }
        if !Checkpoints::has_keepsake(&self.repo, holder, &kept.point)? {
            return Ok(Some(StaysFor::NotSaved(kept.point.clone())));
        }
        if has_loose_commits(path)? {
            return Ok(Some(StaysFor::LooseCommits));
        }
        self.takes_its_own_away(index, path)?;
        leave(path);
        let own = self.sieve(index, path).finds()?;
        if own.is_empty() {
            return Ok(None);
        }
        self.equip(index, path, &[])?;
        let named = own.found.into_iter().take(MOST_NAMED);
        Ok(Some(StaysFor::OwnFiles(named.map(|it| it.path).collect())))
    }

    pub fn retire(
        &self,
        index: u8,
        holder: &str,
        kept: &Keepsake,
        leave: impl Fn(&Path),
    ) -> Result<Retired, GitError> {
        let _guard = self.lock()?;
        let path = match self.existing(index) {
            Ok(path) => path,
            Err(GitError::NoSuchSlot(_)) => return Ok(Retired::WasGone),
            Err(error) => return Err(error),
        };
        let lease = lease::read(&self.lease_path(index))?;
        if !lease.is_some_and(|lease| lease.holder == holder) {
            return Ok(Retired::WasGone);
        }
        if let Some(why) = self.why_it_stays((index, &path), holder, kept, leave)? {
            return Ok(Retired::Stays(why));
        }
        self.tears_down_what_is_saved(index, &path)?;
        Ok(Retired::Left)
    }
}
