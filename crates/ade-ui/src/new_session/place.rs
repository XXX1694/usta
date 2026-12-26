use std::sync::Arc;

use ade_core::ProjectId;
use ade_host::copies::branch_named_by;
use gpui_kit::{App, Context, Window};

use super::{NewSessionForm, Place, Written, task_link};
use crate::cockpit::Worktrees;
use crate::layout_memory;

pub(super) fn usual_place(project: Option<ProjectId>, cx: &App) -> Place {
    let kept = layout_memory::current(cx).in_worktrees;
    match project.is_some_and(|project| kept.contains(&project)) {
        true => Place::Worktree,
        false => Place::Folder,
    }
}

pub(super) fn remember_the_place(project: ProjectId, place: Place, cx: &mut App) {
    layout_memory::change(cx, |kept| {
        kept.in_worktrees.retain(|known| *known != project);
        if place == Place::Worktree {
            kept.in_worktrees.push(project);
        }
    });
}

impl NewSessionForm {
    pub(super) fn written_branch(&self, cx: &App) -> String {
        self.branch.read(cx).value().trim().to_owned()
    }

    pub(super) fn branch_name(&self, cx: &App) -> String {
        let written = self.written_branch(cx);
        match written.is_empty() {
            true => self.branch_on_offer(cx).unwrap_or_default(),
            false => written,
        }
    }

    fn branch_on_offer(&self, cx: &App) -> Option<String> {
        let free = self.worktrees(cx)?.free_branch.clone()?;
        let task = self.whole_task(cx).unwrap_or_default();
        Some(branch_named_by(&task).unwrap_or(free))
    }

    pub(super) fn has_written(
        &mut self,
        words: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.link = task_link::found_in(&words);
        cx.default_global::<Written>().words = words;
        self.look_for_an_issue(window, cx);
        self.name_the_branch(window, cx);
        cx.notify();
    }

    pub(super) fn name_the_branch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let free = self.branch_on_offer(cx);
        if self.offered_branch != free {
            self.offered_branch.clone_from(&free);
            let shown = free.unwrap_or_default();
            self.branch
                .update(cx, |branch, cx| branch.set_placeholder(shown, window, cx));
        }
    }

    pub(super) fn is_looking(&self, cx: &App) -> bool {
        let view = self.cockpit.read(cx);
        let looks = self
            .project
            .is_some_and(|project| view.is_surveying(project));
        let is_named = !self.written_branch(cx).is_empty();
        looks && (self.worktrees(cx).is_none() || !is_named)
    }

    pub(super) fn worktrees<'a>(&self, cx: &'a App) -> Option<&'a Arc<Worktrees>> {
        self.cockpit.read(cx).worktrees(self.project?)
    }

    pub(super) fn learn_worktrees(&self, cx: &mut Context<Self>) {
        if let Some(project) = self.project {
            self.cockpit.update(cx, |cockpit, cx| {
                cockpit.review_worktrees(project, false, cx);
            });
        }
    }

    pub(super) fn offers_worktree(&self, cx: &App) -> bool {
        self.worktrees(cx)
            .is_some_and(|known| known.repository && known.has_commits)
    }
}
