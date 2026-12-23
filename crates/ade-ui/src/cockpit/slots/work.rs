use std::path::{Path, PathBuf};
use std::time::Duration;

use ade_bridge::Installer;
use ade_git::{GitError, Holders, MergeOutcome, Pool, Slot};
use gpui_kit::Context;

use super::{SlotRow, Worktrees};
use crate::cockpit::review::{GitNote, sentence};
use crate::cockpit::{Cockpit, Trouble};
use crate::format::counted;

const STALE: Duration = Duration::from_secs(14 * 24 * 60 * 60);
const HOOK_SETTINGS: &str = ".claude/settings.local.json";
const UNHOOKED: &str = "Claude Code hooks are missing in the worktree";
const LISTED_CONFLICTS: usize = 3;

#[derive(Clone)]
pub(super) struct Yard {
    pub(super) root: PathBuf,
    pub(super) home: PathBuf,
    pub(super) limit: u8,
}

impl Cockpit {
    pub(super) fn settle_slot(
        &mut self,
        equipped: Result<Equipped, GitError>,
        cx: &mut Context<Self>,
    ) -> Result<Slot, GitError> {
        equipped.map(|equipped| {
            if let Some(trouble) = equipped.without_hooks {
                self.report(trouble, cx);
            }
            equipped.slot
        })
    }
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
        GitError::SlotTaken(_) => {
            "This worktree holds another session's work now. Merge or finish that one first."
                .to_owned()
        }
        GitError::NoSuchSlot(_) => "This session's worktree was removed.".to_owned(),
        other => sentence(&other.to_string()),
    }
}

fn base_of(root: &Path) -> Result<String, GitError> {
    if let Some(base) = ade_git::default_branch(root)? {
        return Ok(base);
    }
    ade_git::snapshot(root)?.branch.ok_or(GitError::Detached)
}

pub(super) struct Equipped {
    slot: Slot,
    without_hooks: Option<Trouble>,
}

fn equip(slot: Slot, hooks: Option<&Installer>) -> Equipped {
    let without_hooks = hooks.and_then(|hooks| {
        let failed = hooks.install(&slot.path).err().map(|error| {
            tracing::warn!(%error, slot = %slot.path.display(), "Claude Code hooks were not installed in the worktree");
            Trouble::new(
                format!("hooks-{}", slot.path.display()),
                UNHOOKED,
                format!(
                    "Usta will not show what the agent does there until {HOOK_SETTINGS} is fixed. {error}"
                ),
            )
        });
        if let Err(error) = ade_git::exclude(&slot.path, HOOK_SETTINGS) {
            tracing::warn!(%error, "the hook settings are not excluded from git in the worktree");
        }
        failed
    });
    Equipped {
        slot,
        without_hooks,
    }
}

pub(super) fn survey(yard: &Yard, in_use: &Holders, measure: bool) -> Result<Worktrees, GitError> {
    if !ade_git::is_repository(&yard.root) {
        return Ok(Worktrees::default());
    }
    let base = base_of(&yard.root).ok();
    let has_commits = ade_git::has_commits(&yard.root);
    let Some(pool) = Pool::find(&yard.root, &yard.home, yard.limit)? else {
        return Ok(Worktrees {
            repository: true,
            has_commits,
            base,
            slots: Vec::new(),
        });
    };
    pool.settle(in_use)?;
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
        has_commits,
        base,
        slots,
    })
}

pub(super) fn prepare(
    yard: &Yard,
    holder: &str,
    branch: &str,
    in_use: &Holders,
    hooks: Option<&Installer>,
) -> Result<Equipped, GitError> {
    let pool = Pool::new(&yard.root, &yard.home, yard.limit)?;
    pool.settle(in_use)?;
    let base = base_of(&yard.root)?;
    let seed = ade_git::ignored_directories(&yard.root)?;
    let slot = pool.acquire(holder, branch, &base, &seed)?;
    Ok(equip(slot, hooks))
}

pub(super) fn reclaim(
    yard: &Yard,
    index: u8,
    holder: &str,
    branch: &str,
    hooks: Option<&Installer>,
) -> Result<Equipped, GitError> {
    let pool =
        Pool::find(&yard.root, &yard.home, yard.limit)?.ok_or(GitError::NoSuchSlot(index))?;
    let base = base_of(&yard.root)?;
    let slot = pool.reacquire(index, holder, branch, &base)?;
    Ok(equip(slot, hooks))
}

pub(super) fn merge(yard: &Yard, index: u8) -> Result<GitNote, GitError> {
    let pool = Pool::new(&yard.root, &yard.home, yard.limit)?;
    let base = base_of(&yard.root)?;
    let note = match pool.merge(index, &base)? {
        MergeOutcome::Merged { commit } => GitNote {
            text: format!("Merged into {base} as {commit}."),
            failed: false,
            undo: None,
        },
        MergeOutcome::UpToDate => GitNote {
            text: format!("{base} already has everything from this worktree."),
            failed: false,
            undo: None,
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
                undo: None,
            }
        }
    };
    Ok(note)
}

pub(super) fn tidy(yard: &Yard, in_use: &Holders) -> Result<(), GitError> {
    let Some(pool) = Pool::find(&yard.root, &yard.home, yard.limit)? else {
        return Ok(());
    };
    pool.settle(in_use)?;
    pool.collect(in_use, Duration::ZERO).map(|_| ())
}
