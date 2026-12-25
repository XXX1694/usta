use std::time::Duration;

use ade_core::ProjectId;
use ade_git::{Fate, GitError, Holders, OnlyHere};
use ade_host::copies::Yard;
use gpui_kit::{AppContext as _, Context, Task};

use super::SlotRow;
use super::work::{self, explain};
use crate::cockpit::Cockpit;
use crate::editor::page::leaving;
use crate::fault::{Fault, about_a_changed_worktree};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftBehind {
    pub index: u8,
    pub branch: Option<String>,
    pub files: OnlyHere,
}

impl From<&SlotRow> for LeftBehind {
    fn from(row: &SlotRow) -> Self {
        Self {
            index: row.slot.index,
            branch: row.slot.branch.clone(),
            files: row.only_here.clone(),
        }
    }
}

impl Cockpit {
    pub fn tidy_worktrees(
        &mut self,
        project: ProjectId,
        cx: &mut Context<Self>,
    ) -> Task<Vec<LeftBehind>> {
        let Some(yard) = self.yard(project) else {
            return Task::ready(Vec::new());
        };
        let in_use = self.holders(cx);
        let job = cx.background_spawn(async move {
            tidy(&yard, &in_use).map_err(|error| explain(&error, &yard, None))
        });
        cx.spawn(async move |this, cx| {
            let tidied = job.await;
            this.update(cx, |this, cx| {
                leaving::servers_leave_what_is_gone(cx);
                this.cleared(project, tidied, cx)
            })
            .ok()
            .flatten()
            .unwrap_or_default()
        })
    }

    pub fn remove_worktree(
        &mut self,
        project: ProjectId,
        (left, fate): (LeftBehind, Fate),
        cx: &mut Context<Self>,
    ) -> Task<()> {
        let Some(yard) = self.yard(project) else {
            return Task::ready(());
        };
        let in_use = self.holders(cx);
        let rows = self
            .worktrees(project)
            .into_iter()
            .flat_map(|all| &all.slots);
        let folder = rows
            .map(|row| &row.slot)
            .find(|slot| slot.index == left.index);
        let servers_left = folder.and_then(|slot| leaving::servers_leave(&slot.path, cx));
        let job = cx.background_spawn(async move {
            if let Some(servers_left) = servers_left {
                servers_left.await.ok();
            }
            remove(&yard, &in_use, &left, fate).map_err(|error| match error {
                GitError::SlotTaken(_) | GitError::SlotDirty | GitError::ChangedMeanwhile(_) => {
                    Box::new(about_a_changed_worktree())
                }
                other => explain(&other, &yard, None),
            })
        });
        cx.spawn(async move |this, cx| {
            let removed = job.await;
            this.update(cx, |this, cx| this.cleared(project, removed, cx))
                .ok();
        })
    }

    fn cleared<T>(
        &mut self,
        project: ProjectId,
        done: Result<T, Box<Fault>>,
        cx: &mut Context<Self>,
    ) -> Option<T> {
        let done = match done {
            Ok(done) => {
                self.slots.problems.remove(&project);
                Some(done)
            }
            Err(fault) => {
                self.slots.problems.insert(project, (*fault).into());
                None
            }
        };
        self.review_worktrees(project, true, cx);
        cx.notify();
        done
    }
}

fn tidy(yard: &Yard, in_use: &Holders) -> Result<Vec<LeftBehind>, GitError> {
    let Some(pool) = yard.pool()? else {
        return Ok(Vec::new());
    };
    pool.settle(in_use)?;
    let collected = pool.collect_after(in_use, Duration::ZERO, |worktree| {
        yard.takes_its_hooks_from(worktree);
    })?;
    yard.frees_the_ports();
    yard.takes_the_bases_back();
    let slots = pool.slots()?.into_iter();
    slots
        .filter(|slot| collected.kept_files.contains(&slot.index))
        .map(|slot| {
            Ok(LeftBehind {
                index: slot.index,
                branch: slot.branch,
                files: work::only_here(yard, &pool, slot.index)?,
            })
        })
        .collect()
}

fn remove(yard: &Yard, in_use: &Holders, left: &LeftBehind, fate: Fate) -> Result<(), GitError> {
    let pool = yard.pool()?.ok_or(GitError::NoSuchSlot(left.index))?;
    pool.remove(left.index, in_use, (&left.files, fate))?;
    yard.frees_the_ports();
    yard.takes_the_bases_back();
    Ok(())
}
