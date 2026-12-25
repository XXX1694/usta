use std::path::PathBuf;

use ade_core::{ProjectId, SessionId};
use gpui_kit::{AppContext as _, Context};

use super::work;
use crate::cockpit::Cockpit;
use crate::cockpit::GitWork;
use crate::cockpit::review::GitNote;

struct MergePlace {
    project: ProjectId,
    index: u8,
    slot_root: PathBuf,
    session: Option<SessionId>,
    from_the_list: bool,
}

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
        let place = MergePlace {
            project,
            index,
            slot_root,
            session: Some(session),
            from_the_list: false,
        };
        self.merge_at(place, cx)
    }

    pub fn merge_worktree(
        &mut self,
        project: ProjectId,
        index: u8,
        cx: &mut Context<Self>,
    ) -> bool {
        let listed = self
            .worktrees(project)
            .and_then(|known| known.slots.iter().find(|row| row.slot.index == index))
            .map(|row| (row.slot.path.clone(), row.slot.holder.clone()));
        let Some((slot_root, holder)) = listed else {
            return false;
        };
        let session = self
            .state
            .sessions()
            .iter()
            .map(|session| session.id)
            .find(|id| holder.as_deref() == Some(id.to_string().as_str()));
        let place = MergePlace {
            project,
            index,
            slot_root,
            session,
            from_the_list: true,
        };
        self.merge_at(place, cx)
    }

    fn merge_at(&mut self, place: MergePlace, cx: &mut Context<Self>) -> bool {
        let MergePlace {
            project,
            index,
            slot_root,
            session,
            from_the_list,
        } = place;
        let Some(yard) = self.yard(project) else {
            return false;
        };
        if !self.begin_review(&slot_root, Some(GitWork::Merge)) {
            return false;
        }
        let main_root = yard.root.clone();
        let job = cx.background_spawn(async move { work::merge(&yard, index, session) });
        cx.spawn(async move |this, cx| {
            let merged = job.await;
            this.update(cx, |this, cx| {
                let note = merged.unwrap_or_else(|fault| GitNote::of(*fault));
                match note.fault.clone().filter(|_| from_the_list) {
                    Some(fault) => {
                        this.slots.problems.insert(project, fault.into());
                    }
                    None if from_the_list => {
                        this.slots.problems.remove(&project);
                    }
                    None => {}
                }
                this.finish_review(&slot_root, Some(note), cx);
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
