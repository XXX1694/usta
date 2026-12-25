use std::mem;
use std::sync::Arc;
use std::time::Duration;

use ade_files::{Access, Taken};
use gpui_kit::{AppContext as _, Context, Task, Window};
use tokio::sync::oneshot;

use super::{Body, Document, Happening, back_in};
use crate::editor::disk::{self, Ask, Done, Late, NotNow, Wrote};
use crate::editor::reasons::{Reason, Unsaved};

const MOST_TRIES: usize = 8;
const TRIES_AGAIN_AFTER: Duration = Duration::from_millis(200);

#[derive(Default)]
pub(super) struct Saving {
    is_under_way: bool,
    is_asked_again: bool,
    tries: usize,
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

    pub fn is_only_gone(&self) -> bool {
        let trouble = self.page().and_then(|page| page.trouble);
        !self.is_edited && trouble == Some(Reason::Gone)
    }

    pub fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_kept_from_saving(cx) {
            return;
        }
        let Some(page) = self.page() else {
            return;
        };
        let is_as_it_was = !self.is_edited && page.trouble.is_none();
        let has_nothing_to_write = is_as_it_was && !self.is_of_a_merge();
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
            disk.write(&Ask {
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
            Wrote::Refused(Reason::NotSaved(Unsaved::ChangedThere))
                if self.saving.tries < MOST_TRIES =>
            {
                self.saving.tries += 1;
                self.contest.waits_to_be_saved();
                self.looking.asks_again();
            }
            Wrote::Refused(reason) => {
                self.saving.tries = 0;
                page.trouble = Some(reason);
            }
            Wrote::Saved(done) => {
                let Done { basis, taken } = *done;
                self.saving.tries = 0;
                page.trouble = None;
                page.is_left = false;
                self.stands_on(basis);
                self.contest.closes();
                if let Some(taken) = taken {
                    self.looks_again(taken, window, cx);
                }
                self.changed(cx);
                cx.emit(Happening::Saved);
            }
        }
        cx.notify();
        if mem::take(&mut self.saving.is_asked_again) {
            self.save(window, cx);
        }
        self.looks_if_asked(window, cx);
        self.tells_whether_it_was_saved();
    }

    pub(super) fn tells_whether_it_was_saved(&mut self) {
        if self.saving.is_under_way || self.contest.is_to_be_saved() {
            return;
        }
        let is_saved = !self.is_edited;
        for waits in self.saving.waiting.drain(..) {
            waits.send(is_saved).ok();
        }
    }

    fn looks_again(&self, taken: Taken, window: &Window, cx: &mut Context<Self>) {
        let Some(basis) = self.page().map(|page| page.basis.clone()) else {
            return;
        };
        let (disk, path) = (Arc::clone(&self.disk), self.path.clone());
        let handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            let clock = cx.background_executor().clone();
            let (taken, basis) = (Arc::new(taken), Arc::new(basis));
            clock.timer(Taken::LOOK_AGAIN_AFTER).await;
            loop {
                let ours = this.read_with(cx, |this, cx| {
                    let text = this.page()?.field.read(cx).text();
                    Some(text.clone())
                });
                let Some(ours) = ours.ok().flatten() else {
                    return;
                };
                let (taken, basis) = (Arc::clone(&taken), Arc::clone(&basis));
                let (disk, path) = (Arc::clone(&disk), path.clone());
                let looked = cx.background_spawn(async move {
                    let ours = ours.to_string();
                    let lines = match disk::came_late(&basis, &taken, &ours) {
                        Late::Lines(lines) => Some(lines),
                        Late::Nothing => None,
                        Late::TooMuch(late) => {
                            tracing::warn!("a late text of a large file was only put aside");
                            disk.puts_aside(&path, &basis, &late.text);
                            None
                        }
                    };
                    (ours, lines)
                });
                let (ours, Some(late)) = looked.await else {
                    return;
                };
                let mut is_taken = Ok(());
                back_in(&this, handle, cx, |this, window, cx| {
                    is_taken = this.takes(&ours, &late, window, cx);
                });
                if is_taken.is_ok() {
                    return;
                }
                clock.timer(TRIES_AGAIN_AFTER).await;
            }
        })
        .detach();
    }

    fn takes(
        &mut self,
        asked: &str,
        wanted: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), NotNow> {
        let Some(field) = self.field().cloned() else {
            return Ok(());
        };
        let now = field.read(cx).text().to_string();
        if let Some(edits) = disk::catch_up(asked, &now, wanted)? {
            self.brings(&edits, window, cx);
        }
        Ok(())
    }
}
