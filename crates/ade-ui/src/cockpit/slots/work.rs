use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ade_bridge::Installer;
use ade_core::{SessionId, Store, time};
use ade_git::{CommitId, GitError, Holders, Lent, MergeOutcome, OnlyHere, Pool, Slot};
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
    pub(super) hooks: Option<Installer>,
    pub(super) store: Option<Arc<Store>>,
}

impl Yard {
    pub(super) fn pool(&self) -> Result<Option<Pool>, GitError> {
        Pool::find(&self.root, &self.home, self.limit)
    }

    pub(super) fn takes_its_hooks_from(&self, worktree: &Path) {
        let taken = self.hooks.as_ref().map(|hooks| hooks.remove(worktree));
        if let Some(Err(error)) = taken {
            tracing::warn!(%error, "Claude Code hooks were not removed from an unused worktree");
        }
    }
}

impl Yard {
    fn port_of(&self, worktree: &Path) -> Option<Lent> {
        let lent = ade_git::port_of(self.store.as_ref()?, worktree);
        lent.unwrap_or_else(|error| {
            tracing::warn!(%error, "the worktree got no port");
            None
        })
    }

    pub(super) fn frees_the_ports(&self) {
        let freed = self.store.as_deref().map(ade_git::free_ports_of_the_gone);
        if let Some(Err(error)) = freed {
            tracing::warn!(%error, "the ports of removed worktrees were not freed");
        }
    }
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
            if let Some(port) = equipped.port {
                self.lends(&equipped.slot.path, port, cx);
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
    port: Option<Lent>,
    without_hooks: Option<Trouble>,
}

fn equip(slot: Slot, yard: &Yard) -> Equipped {
    let without_hooks = yard.hooks.as_ref().and_then(|hooks| {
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
        port: yard.port_of(&slot.path),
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
    let nothing_yet = Worktrees {
        repository: true,
        has_commits,
        base,
        free_branch,
        is_listed: yard.root.join(ade_git::INCLUDE_LIST).exists(),
        stay: match measure {
            true => ade_git::stays_in_the_project(&yard.root).unwrap_or_default(),
            false => Vec::new(),
        },
        ..Worktrees::default()
    };
    let Some(pool) = yard.pool()? else {
        return Ok(nothing_yet);
    };
    pool.settle(in_use)?;
    pool.collect_after(in_use, STALE, |worktree| {
        yard.takes_its_hooks_from(worktree);
    })?;
    let slots = pool.slots()?.into_iter();
    let slots = slots.map(|slot| describe(yard, &pool, slot, measure));
    Ok(Worktrees {
        slots: slots.collect(),
        taken_out: match measure {
            true => pool.taken_out()?,
            false => Vec::new(),
        },
        ..nothing_yet
    })
}

pub(super) fn has_room(yard: &Yard) -> Result<bool, GitError> {
    let Some(pool) = yard.pool()? else {
        return Ok(true);
    };
    let slots = pool.slots()?;
    if slots.len() < usize::from(yard.limit) {
        return Ok(true);
    }
    let base = base_of(&yard.root)?;
    let mut ready = slots
        .iter()
        .map(|slot| pool.recyclable(slot.index, &base).unwrap_or_default());
    Ok(ready.any(|is_ready| is_ready))
}

fn describe(yard: &Yard, pool: &Pool, slot: Slot, measure: bool) -> SlotRow {
    let is_unused = slot.holder.is_none() && slot.keeps_only_saved_work();
    let only_here = match measure && is_unused {
        true => only_here(yard, pool, slot.index).unwrap_or_default(),
        false => OnlyHere::default(),
    };
    SlotRow {
        bytes: measure.then(|| pool.usage(slot.index).ok()).flatten(),
        only_here,
        slot,
    }
}

pub(super) fn only_here(yard: &Yard, pool: &Pool, index: u8) -> Result<OnlyHere, GitError> {
    pool.only_here(index, |worktree| yard.takes_its_hooks_from(worktree))
}

pub(super) fn prepare(
    yard: &Yard,
    session: SessionId,
    (written, from): (&str, Option<CommitId>),
    in_use: &Holders,
) -> Result<Equipped, GitError> {
    let pool = Pool::new(&yard.root, &yard.home, yard.limit)?;
    pool.settle(in_use)?;
    let base = base_of(&yard.root)?;
    let seed = ade_git::ignored_directories(&yard.root)?;
    let holder = session.to_string();
    let taken = match written.is_empty() {
        true => {
            let wanted = branch_of_a_session(session);
            pool.acquire_new(&holder, &wanted, (&base, from), &seed)
        }
        false => pool.acquire_from(&holder, written, (&base, from), &seed),
    };
    match taken {
        Ok(slot) => Ok(equip(slot, yard)),
        Err(GitError::PoolFull) if pool.hides_edits_of_nobody_here(in_use)? => {
            Err(GitError::PoolKeeps)
        }
        Err(refused) => Err(refused),
    }
}

pub(super) fn reclaim(
    yard: &Yard,
    index: u8,
    holder: &str,
    branch: &str,
) -> Result<Equipped, GitError> {
    let pool = yard.pool()?.ok_or(GitError::NoSuchSlot(index))?;
    let base = base_of(&yard.root)?;
    let slot = pool.reacquire(index, holder, branch, &base)?;
    Ok(equip(slot, yard))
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
