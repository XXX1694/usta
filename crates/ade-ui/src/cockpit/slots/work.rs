use std::path::{Path, PathBuf};
use std::time::Duration;

use ade_bridge::Installer;
use ade_core::{SessionId, time};
use ade_git::{CommitId, GitError, Holders, MergeOutcome, Pool, Slot};
use chrono::Local;
use gpui_kit::Context;

use super::{SlotRow, Worktrees};
use crate::cockpit::review::GitNote;
use crate::cockpit::{Cockpit, Trouble};
use crate::fault::{Doing, Fault, about_conflict, about_worktree};

const STALE: Duration = Duration::from_secs(14 * 24 * 60 * 60);
const BRANCH_OF_A_DAY: &str = "task/%b-%d";
const LETTERS_OF_A_SESSION: usize = 4;
const HOOK_SETTINGS: &str = ".claude/settings.local.json";
const UNHOOKED: &str = "Claude Code hooks are missing in the worktree";

#[derive(Clone)]
pub(super) struct Yard {
    pub(super) root: PathBuf,
    pub(super) home: PathBuf,
    pub(super) limit: u8,
}

impl Cockpit {
    pub(super) fn settle_slot(
        &mut self,
        equipped: Result<Equipped, Box<Fault>>,
        cx: &mut Context<Self>,
    ) -> Result<Slot, Box<Fault>> {
        equipped.map(|equipped| {
            if let Some(trouble) = equipped.without_hooks {
                self.report(trouble, cx);
            }
            equipped.slot
        })
    }
}

pub(super) fn explain(error: &GitError, yard: &Yard, session: Option<SessionId>) -> Box<Fault> {
    let doing = Doing {
        root: yard.root.clone(),
        session,
        action: None,
    };
    Box::new(about_worktree(error, &doing))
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
            tracing::warn!(kind = %error.in_short(), "the hook settings are not excluded from git in the worktree");
        }
        failed
    });
    Equipped {
        slot,
        without_hooks,
    }
}

fn branch_of_a_session(session: SessionId) -> String {
    let today = time::now().with_timezone(&Local).format(BRANCH_OF_A_DAY);
    let own = session.as_uuid().simple().to_string();
    let letters = &own[own.len() - LETTERS_OF_A_SESSION..];
    format!("{today}-{letters}").to_lowercase()
}

pub(super) fn survey(
    yard: &Yard,
    coming: SessionId,
    in_use: &Holders,
    measure: bool,
) -> Result<Worktrees, GitError> {
    if !ade_git::is_repository(&yard.root) {
        return Ok(Worktrees::default());
    }
    let base = base_of(&yard.root).ok();
    let has_commits = ade_git::has_commits(&yard.root);
    let free_branch = ade_git::free_branch(&yard.root, &branch_of_a_session(coming)).ok();
    let Some(pool) = Pool::find(&yard.root, &yard.home, yard.limit)? else {
        return Ok(Worktrees {
            repository: true,
            has_commits,
            base,
            free_branch,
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
        free_branch,
        slots,
    })
}

pub(super) fn prepare(
    yard: &Yard,
    session: SessionId,
    (written, from): (&str, Option<CommitId>),
    in_use: &Holders,
    hooks: Option<&Installer>,
) -> Result<Equipped, GitError> {
    let pool = Pool::new(&yard.root, &yard.home, yard.limit)?;
    pool.settle(in_use)?;
    let base = base_of(&yard.root)?;
    let seed = ade_git::ignored_directories(&yard.root)?;
    let holder = session.to_string();
    let slot = match written.is_empty() {
        true => {
            let wanted = branch_of_a_session(session);
            pool.acquire_new(&holder, &wanted, (&base, from), &seed)?
        }
        false => pool.acquire_from(&holder, written, (&base, from), &seed)?,
    };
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

pub(super) fn merge(
    yard: &Yard,
    index: u8,
    session: Option<SessionId>,
) -> Result<GitNote, Box<Fault>> {
    let stopped = |error: GitError| explain(&error, yard, session);
    let pool = Pool::new(&yard.root, &yard.home, yard.limit).map_err(stopped)?;
    let base = base_of(&yard.root).map_err(stopped)?;
    match pool.merge(index, &base).map_err(stopped)? {
        MergeOutcome::Merged { commit } => {
            Ok(GitNote::done(format!("Merged into {base} as {commit}.")))
        }
        MergeOutcome::UpToDate => Ok(GitNote::said(format!(
            "{base} already has everything from this worktree."
        ))),
        MergeOutcome::Conflicts(files) => {
            let doing = Doing {
                root: yard.root.clone(),
                session,
                action: None,
            };
            Err(Box::new(about_conflict(&files, &base, &doing)))
        }
    }
}

pub(super) fn tidy(yard: &Yard, in_use: &Holders) -> Result<(), GitError> {
    let Some(pool) = Pool::find(&yard.root, &yard.home, yard.limit)? else {
        return Ok(());
    };
    pool.settle(in_use)?;
    pool.collect(in_use, Duration::ZERO).map(|_| ())
}
