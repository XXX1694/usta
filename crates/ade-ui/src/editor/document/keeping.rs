use std::sync::Arc;
use std::time::Instant;

use ade_files::{Draft, Drafts};
use gpui_kit::{AppContext as _, Context, Task};

use super::Document;

#[derive(Default)]
pub(super) struct Keeping {
    first_edit: Option<Instant>,
    due: Option<Task<()>>,
    edits: u64,
    kept: Option<u64>,
    has_failed: bool,
}

impl Keeping {
    pub(super) fn is_failing(&self) -> bool {
        self.has_failed
    }

    fn is_up_to_date(&self) -> bool {
        self.kept == Some(self.edits)
    }

    pub(super) fn edited(&mut self) {
        self.edits += 1;
    }
}

impl Document {
    pub(super) fn keeps_soon(&mut self, cx: &mut Context<Self>) {
        if self.is_private {
            return;
        }
        let now = cx.background_executor().now();
        let first = *self.keeping.first_edit.get_or_insert(now);
        let left = Drafts::due(first, now).saturating_duration_since(now);
        self.keeping.due = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(left).await;
            this.update(cx, |this, cx| this.keeps(cx).detach()).ok();
        }));
    }

    pub fn is_safe(&self) -> bool {
        !self.is_edited || self.keeping.is_up_to_date()
    }

    pub fn keeps(&mut self, cx: &mut Context<Self>) -> Task<bool> {
        let Some(page) = self.page().filter(|_| !self.is_safe()) else {
            return Task::ready(true);
        };
        if self.is_private {
            return Task::ready(false);
        }
        let field = page.field.read(cx);
        let (text, cursor) = (field.text().clone(), field.selected_range());
        let (disk, path) = (Arc::clone(&self.disk), self.path.clone());
        let basis = page.basis.clone();
        let turn = disk.next_turn();
        let edits = self.keeping.edits;
        self.keeping.first_edit = None;
        let kept = cx.background_spawn(async move {
            let draft = Draft {
                path: &path,
                text: &text.to_string(),
                basis: &basis,
                cursors: &[cursor],
            };
            disk.keep(turn, &draft)
        });
        cx.spawn(async move |this, cx| {
            let is_kept = kept.await;
            this.update(cx, |this, _| this.was_kept(edits, is_kept))
                .ok();
            is_kept
        })
    }

    pub fn settles(&mut self, cx: &mut Context<Self>) -> Task<bool> {
        let kept = self.keeps(cx);
        let Some(saved) = self.is_being_saved(cx) else {
            return kept;
        };
        cx.background_spawn(async move {
            let is_kept = kept.await;
            saved.await || is_kept
        })
    }

    fn was_kept(&mut self, edits: u64, is_kept: bool) {
        self.keeping.has_failed = !is_kept;
        if is_kept {
            self.keeping.kept = self.keeping.kept.max(Some(edits));
        }
    }

    pub fn forgets(&mut self, cx: &mut Context<Self>) {
        self.keeping.first_edit = None;
        self.keeping.due = None;
        self.keeping.kept = None;
        self.keeping.has_failed = false;
        let (disk, path) = (Arc::clone(&self.disk), self.path.clone());
        let turn = disk.next_turn();
        cx.background_spawn(async move { disk.forget(turn, &path) })
            .detach();
    }
}
