use std::time::Duration;

use ade_core::SessionId;
use ade_git::{GitError, Holders, MergeOutcome, OnlyHere, Pool, Slot};
use ade_host::copies::{Equipped, HOOK_SETTINGS, Yard, base_of, branch_of_a_session};
use ade_words as say;
use gpui_kit::Context;

use super::{SlotRow, Worktrees};
use crate::cockpit::review::GitNote;
use crate::cockpit::{Cockpit, Trouble};
use crate::fault::{Doing, Fault, about_conflict, about_worktree};

const STALE: Duration = Duration::from_secs(14 * 24 * 60 * 60);

impl Cockpit {
    pub(super) fn settle_slot(
        &mut self,
        equipped: Result<Equipped, Box<Fault>>,
        cx: &mut Context<Self>,
    ) -> Result<Slot, Box<Fault>> {
        equipped.map(|equipped| {
            let worktree = equipped.slot.path.display();
            if let Some(error) = &equipped.without_hooks {
                let trouble = Trouble::new(
                    format!("hooks-{worktree}"),
                    say::cockpit::claude_code_hooks_are(),
                    say::cockpit::usta_will_not_show(HOOK_SETTINGS, error),
                );
                self.report(trouble, cx);
            }
            if let Some(port) = equipped.port {
                self.lends(&equipped.slot.path, port, cx);
            }
            self.is_given(&equipped.slot.path, equipped.base, cx);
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
            Ok(GitNote::done(say::cockpit::merged_into(&base, commit)))
        }
        MergeOutcome::UpToDate => Ok(GitNote::said(say::cockpit::already_has_everything(&base))),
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
