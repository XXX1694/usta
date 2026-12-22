use std::path::PathBuf;

use ade_core::{ProjectId, SessionId};
use gpui_kit::{AppContext as _, Context};

use super::work;
use crate::cockpit::Cockpit;
use crate::cockpit::review::GitNote;

impl Cockpit {
    pub fn can_merge_slot(&self, session: SessionId) -> bool {
        self.state.session(session).is_some_and(|session| {
            session.slot.is_some()
                && self
                    .git_of(session)
                    .is_some_and(|view| view.review() == crate::cockpit::Review::ReadyToMerge)
        })
    }

    pub fn merge_slot(&mut self, session: SessionId, cx: &mut Context<Self>) -> bool {
        let Some(known) = self.state.session(session) else {
            return false;
        };
        let (Some(project), Some(index)) = (known.project_id, known.slot) else {
            return false;
        };
        let slot_root = known.project_root.clone();
        self.merge_at(project, index, slot_root, false, cx)
    }

    pub fn merge_worktree(
        &mut self,
        project: ProjectId,
        index: u8,
        cx: &mut Context<Self>,
    ) -> bool {
        let listed = self.worktrees(project).and_then(|known| {
            known
                .slots
                .iter()
                .find(|row| row.slot.index == index)
                .map(|row| row.slot.path.clone())
        });
        match listed {
            Some(slot_root) => self.merge_at(project, index, slot_root, true, cx),
            None => false,
        }
    }

    fn merge_at(
        &mut self,
        project: ProjectId,
        index: u8,
        slot_root: PathBuf,
        from_the_list: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(yard) = self.yard(project) else {
            return false;
        };
        if !self.begin_review(&slot_root) {
            return false;
        }
        let main_root = yard.root.clone();
        let job = cx.background_spawn(async move { work::merge(&yard, index) });
        cx.spawn(async move |this, cx| {
            let merged = job.await;
            this.update(cx, |this, cx| {
                let note = merged.unwrap_or_else(|error| GitNote {
                    text: work::explain(&error),
                    failed: true,
                    undo: None,
                });
                if from_the_list && note.failed {
                    this.slots.problems.insert(project, note.text.clone());
                } else if from_the_list {
                    this.slots.problems.remove(&project);
                }
                this.finish_review(&slot_root, Some(note));
                this.refresh_git(&slot_root, cx);
                this.refresh_git(&main_root, cx);
                this.review_worktrees(project, from_the_list, cx);
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
        true
    }
}
