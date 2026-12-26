use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::checkpoint::{Checkpoints, Keepsake};
use crate::error::GitError;
use crate::lease;
use crate::pool::Pool;
use crate::repo;
use crate::run::Git;
use crate::snapshot;

const MOST_NAMED: usize = 20;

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

fn has_loose_commits(path: &Path) -> Result<bool, GitError> {
    if repo::branch(&repo::open(path)?)?.is_some() {
        return Ok(false);
    }
    let holders = [
        "for-each-ref",
        "--count=1",
        "--contains=HEAD",
        "refs/heads",
        "refs/remotes",
        "refs/tags",
    ];
    Ok(Git::at(path).run(&holders)?.is_empty())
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
        if has_loose_commits(&path)? {
            let branch = snapshot::free_branch(&self.repo, KEPT_BRANCH)?;
            Git::at(&path).run(&["switch", "--quiet", "-c", &branch])?;
        }
        self.takes_its_own_away(index, &path)?;
        leave(&path);
        let points = Checkpoints::of(&path, holder)?;
        let mut kept = points.keep_for_long(&self.repo, rests_on)?;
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
