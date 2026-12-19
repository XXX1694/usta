use std::path::{Path, PathBuf};
use std::time::Duration;

use ade_bridge::Installer;
use ade_git::{GitError, MergeOutcome, Pool, Slot};

use super::{SlotRow, Worktrees};
use crate::cockpit::review::{GitNote, sentence};
use crate::format::counted;

const STALE: Duration = Duration::from_secs(14 * 24 * 60 * 60);
const HOOK_SETTINGS: &str = ".claude/settings.local.json";
const LISTED_CONFLICTS: usize = 3;

#[derive(Clone)]
pub(super) struct Yard {
    pub(super) root: PathBuf,
    pub(super) home: PathBuf,
    pub(super) limit: u8,
}

pub(super) fn explain(error: &GitError) -> String {
    match error {
        GitError::PoolFull => "Every worktree of this project is in use. Merge or finish one, \
                               or raise the limit in Project settings."
            .to_owned(),
        GitError::InvalidName(name) => format!("{name} cannot be used as a branch name."),
        GitError::MainNotReady(reason) => {
            format!("Not merged. The project folder is not ready: {reason}.")
        }
        other => sentence(&other.to_string()),
    }
}

fn base_of(root: &Path) -> Result<String, GitError> {
    if let Some(base) = ade_git::default_branch(root)? {
        return Ok(base);
    }
    ade_git::snapshot(root)?.branch.ok_or(GitError::Detached)
}

fn settle(pool: &Pool, in_use: &[String]) -> Result<(), GitError> {
    for slot in pool.slots()? {
        let left = slot
            .holder
            .as_ref()
            .is_some_and(|holder| !in_use.contains(holder));
        if left && !slot.dirty && slot.ahead == 0 {
            pool.release(slot.index)?;
        }
    }
    Ok(())
}

fn equip(slot: &Slot, hooks: Option<&Installer>) {
    let Some(hooks) = hooks else {
        return;
    };
    if let Err(error) = hooks.install(&slot.path) {
        tracing::warn!(%error, slot = %slot.path.display(), "Claude Code hooks were not installed in the worktree");
    }
    if let Err(error) = ade_git::exclude(&slot.path, HOOK_SETTINGS) {
        tracing::warn!(%error, "the hook settings are not excluded from git in the worktree");
    }
}

pub(super) fn survey(yard: &Yard, in_use: &[String], measure: bool) -> Result<Worktrees, GitError> {
    if !ade_git::is_repository(&yard.root) {
        return Ok(Worktrees::default());
    }
    let base = base_of(&yard.root).ok();
    let Some(pool) = Pool::find(&yard.root, &yard.home, yard.limit)? else {
        return Ok(Worktrees {
            repository: true,
            base,
            slots: Vec::new(),
        });
    };
    settle(&pool, in_use)?;
    pool.collect(in_use, STALE)?;
    let slots = pool
        .slots()?
        .into_iter()
        .map(|slot| SlotRow {
            bytes: measure.then(|| pool.usage(slot.index).ok()).flatten(),
            slot,
        })
        .collect();
    Ok(Worktrees {
        repository: true,
        base,
        slots,
    })
}

pub(super) fn prepare(
    yard: &Yard,
    holder: &str,
    branch: &str,
    in_use: &[String],
    hooks: Option<&Installer>,
) -> Result<Slot, GitError> {
    let pool = Pool::new(&yard.root, &yard.home, yard.limit)?;
    settle(&pool, in_use)?;
    let base = base_of(&yard.root)?;
    let seed = ade_git::ignored_directories(&yard.root)?;
    let slot = pool.acquire(holder, branch, &base, &seed)?;
    equip(&slot, hooks);
    Ok(slot)
}

pub(super) fn reclaim(
    yard: &Yard,
    index: u8,
    holder: &str,
    branch: &str,
    hooks: Option<&Installer>,
) -> Result<Slot, GitError> {
    let pool =
        Pool::find(&yard.root, &yard.home, yard.limit)?.ok_or(GitError::NoSuchSlot(index))?;
    let base = base_of(&yard.root)?;
    let slot = pool.reacquire(index, holder, branch, &base)?;
    equip(&slot, hooks);
    Ok(slot)
}

pub(super) fn merge(yard: &Yard, index: u8) -> Result<GitNote, GitError> {
    let pool = Pool::new(&yard.root, &yard.home, yard.limit)?;
    let base = base_of(&yard.root)?;
    let note = match pool.merge(index, &base)? {
        MergeOutcome::Merged { commit } => GitNote {
            text: format!("Merged into {base} as {commit}."),
            failed: false,
        },
        MergeOutcome::UpToDate => GitNote {
            text: format!("{base} already has everything from this worktree."),
            failed: false,
        },
        MergeOutcome::Conflicts(files) => {
            let mut listed: Vec<&str> = files
                .iter()
                .take(LISTED_CONFLICTS)
                .map(String::as_str)
                .collect();
            if files.len() > LISTED_CONFLICTS {
                listed.push("…");
            }
            GitNote {
                text: format!(
                    "Not merged: {} conflict with {base} ({}). Nothing was changed.",
                    counted(files.len(), "file"),
                    listed.join(", ")
                ),
                failed: true,
            }
        }
    };
    Ok(note)
}

pub(super) fn tidy(yard: &Yard, in_use: &[String]) -> Result<(), GitError> {
    let Some(pool) = Pool::find(&yard.root, &yard.home, yard.limit)? else {
        return Ok(());
    };
    settle(&pool, in_use)?;
    pool.collect(in_use, Duration::ZERO).map(|_| ())
}
