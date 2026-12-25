use std::mem;
use std::sync::Arc;

use ade_files::{Access, Taken};
use gpui_kit::{AppContext as _, Context, Task, Window};
use tokio::sync::oneshot;

use super::{Body, Document, back_in};
use crate::editor::disk::{self, Ask, Done, Wrote};
use crate::editor::reasons::{Reason, Unsaved};

#[derive(Default)]
pub(super) struct Saving {
    is_under_way: bool,
    is_asked_again: bool,
    waiting: Vec<oneshot::Sender<bool>>,
}

impl Saving {
    pub(super) fn is_under_way(&self) -> bool {
        self.is_under_way
    }
}

impl Document {
    pub fn saves(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Task<bool> {
        self.save(window, cx);
        let saved = self.is_being_saved(cx);
        saved.unwrap_or_else(|| Task::ready(!self.is_edited))
    }

    pub(super) fn is_being_saved(&mut self, cx: &mut Context<Self>) -> Option<Task<bool>> {
        if !self.saving.is_under_way {
            return None;
        }
        let (tell, told) = oneshot::channel();
        self.saving.waiting.push(tell);
        Some(cx.background_spawn(async move { told.await.unwrap_or(false) }))
    }

    pub fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_kept_from_saving(cx) {
            return;
        }
        let Some(page) = self.page() else {
            return;
        };
        let has_nothing_to_write = !self.is_edited && page.trouble.is_none();
        if has_nothing_to_write || page.access != Access::Free {
            return;
        }
        if self.saving.is_under_way {
            self.saving.is_asked_again = true;
            return;
        }
        let text = page.field.read(cx).text().clone();
        let basis = page.basis.clone();
        let is_gone = page.trouble == Some(Reason::Gone);
        let (disk, path) = (Arc::clone(&self.disk), self.path.clone());
        self.saving.is_under_way = true;
        let wrote = cx.background_spawn(async move {
            disk.write(Ask {
                path,
                text: text.to_string().into(),
                basis,
                is_gone,
            })
        });
        let handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            let wrote = wrote.await;
            back_in(&this, handle, cx, |this, window, cx| {
                this.wrote(wrote, window, cx);
            });
        })
        .detach();
    }

    fn wrote(&mut self, wrote: Wrote, window: &mut Window, cx: &mut Context<Self>) {
        self.saving.is_under_way = false;
        let Body::Text(page) = &mut self.body else {
            return;
        };
        match wrote {
            Wrote::Refused(Reason::NotSaved(Unsaved::ChangedThere)) => {
                self.contest.waits_for_a_choice();
                self.looking.asks_again();
            }
            Wrote::Refused(reason) => page.trouble = Some(reason),
            Wrote::Saved(done) => {
                let Done {
                    asked,
                    basis,
                    taken,
                } = *done;
                page.trouble = None;
                page.is_left = false;
                let field = page.field.clone();
                let now = field.read(cx).text().to_string();
                let edits = disk::catch_up(&asked, &now, &basis.text);
                self.stands_on(basis);
                self.contest.closes();
                if let Some(edits) = edits {
                    self.brings(&edits, window, cx);
                }
                if let Some(taken) = taken {
                    self.looks_again(taken, window, cx);
                }
                self.changed(cx);
            }
        }
        cx.notify();
        if mem::take(&mut self.saving.is_asked_again) {
            self.save(window, cx);
        }
        if !self.saving.is_under_way {
            let is_saved = !self.is_edited;
            for waits in self.saving.waiting.drain(..) {
                waits.send(is_saved).ok();
            }
        }
        self.looks_if_asked(window, cx);
    }

    fn looks_again(&self, taken: Taken, window: &Window, cx: &mut Context<Self>) {
        let Some(basis) = self.page().map(|page| page.basis.clone()) else {
            return;
        };
        let handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Taken::LOOK_AGAIN_AFTER)
                .await;
            let ours = this.read_with(cx, |this, cx| {
                let text = this.page()?.field.read(cx).text();
                Some(text.clone())
            });
            let Some(ours) = ours.ok().flatten() else {
                return;
            };
            let looked = cx.background_spawn(async move {
                let ours = ours.to_string();
                let late = disk::came_late(&basis, &taken, &ours)?;
                Some((ours, late))
            });
            let Some((ours, late)) = looked.await else {
                return;
            };
            back_in(&this, handle, cx, |this, window, cx| {
                this.takes(&ours, &late, window, cx);
            });
        })
        .detach();
    }

    fn takes(&mut self, asked: &str, wanted: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(field) = self.field().cloned() else {
            return;
        };
        let now = field.read(cx).text().to_string();
        if let Some(edits) = disk::catch_up(asked, &now, wanted) {
            self.brings(&edits, window, cx);
        }
    }
}
