use std::mem;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use ade_files::{Access, Basis, Draft, Drafts, Opened, Spans, Taken};
use gpui_kit::component::input::{EditorState, InputEvent};
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, AsyncApp, Context, Entity, Subscription, Task,
    WeakEntity, Window,
};

use super::disk::{self, Ask, Disk, Done, Read, Sheet, Shut, Wrote};
use super::reasons::Reason;

struct Page {
    field: Entity<EditorState>,
    basis: Basis,
    access: Access,
    trouble: Option<Reason>,
    is_left: bool,
    _hears: Subscription,
}

enum Body {
    Reading,
    Text(Box<Page>),
    Shut(Shut),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Saving {
    No,
    Now,
    AndAgain,
}

pub struct Document {
    path: PathBuf,
    disk: Arc<Disk>,
    is_private: bool,
    body: Body,
    is_edited: bool,
    saving: Saving,
    first_edit: Option<Instant>,
    drafting: Option<Task<()>>,
}

impl Document {
    pub fn open(path: &Path, disk: Arc<Disk>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let read = cx.background_spawn({
            let (path, disk) = (path.to_owned(), Arc::clone(&disk));
            async move { disk.read(&path) }
        });
        let handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            let read = read.await;
            back_in(&this, handle, cx, |this, window, cx| {
                this.arrives(read, window, cx);
            });
        })
        .detach();
        Self {
            path: path.to_owned(),
            disk,
            is_private: super::is_private(path),
            body: Body::Reading,
            is_edited: false,
            saving: Saving::No,
            first_edit: None,
            drafting: None,
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn field(&self) -> Option<&Entity<EditorState>> {
        Some(&self.page()?.field)
    }

    pub fn shut(&self) -> Option<&Shut> {
        match &self.body {
            Body::Shut(shut) => Some(shut),
            _ => None,
        }
    }

    pub fn is_edited(&self) -> bool {
        self.is_edited
    }

    pub fn is_only_read(&self) -> bool {
        self.page().is_some_and(|page| page.access != Access::Free)
    }

    pub fn asks_before_it_closes(&self) -> bool {
        self.is_edited && self.is_private
    }

    pub fn reasons(&self) -> Vec<Reason> {
        let page = match &self.body {
            Body::Reading => return Vec::new(),
            Body::Shut(Shut::TooLarge(bytes)) => return vec![Reason::TooLarge(*bytes)],
            Body::Shut(Shut::NotText) => return vec![Reason::NotText],
            Body::Shut(_) => return Vec::new(),
            Body::Text(page) => page,
        };
        let only_read = match page.access {
            Access::OnlyRead(why) => Some(Reason::OnlyRead(why)),
            Access::Free => None,
        };
        let left = page.is_left.then_some(Reason::LeftUnsaved);
        let private = self.is_private.then_some(Reason::Private);
        let all = [page.trouble, left, only_read, private];
        all.into_iter().flatten().collect()
    }

    fn page(&self) -> Option<&Page> {
        match &self.body {
            Body::Text(page) => Some(page),
            _ => None,
        }
    }

    fn arrives(&mut self, read: Read, window: &mut Window, cx: &mut Context<Self>) {
        self.body = match read {
            Read::Shut(shut) => Body::Shut(shut),
            Read::Text(sheet) => Body::Text(Box::new(self.laid_out(*sheet, window, cx))),
        };
        cx.notify();
    }

    fn laid_out(&mut self, sheet: Sheet, window: &mut Window, cx: &mut Context<Self>) -> Page {
        let Sheet {
            text,
            basis,
            access,
            trouble,
            is_left,
            cursor,
        } = sheet;
        self.is_edited = text != basis.text;
        let name = self.path.to_string_lossy();
        let field = cx.new(|cx| super::field(&name, text.to_string(), window, cx));
        field.update(cx, |field, cx| field.set_selected_range(cursor, cx));
        let hears = cx.subscribe(&field, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.changed(cx);
            }
        });
        Page {
            field,
            basis,
            access,
            trouble,
            is_left,
            _hears: hears,
        }
    }

    fn changed(&mut self, cx: &mut Context<Self>) {
        let Body::Text(page) = &mut self.body else {
            return;
        };
        let is_edited = *page.field.read(cx).text() != *page.basis.text;
        page.is_left &= is_edited;
        if !is_edited {
            page.trouble = page.trouble.filter(|reason| *reason == Reason::Gone);
        }
        let flips = mem::replace(&mut self.is_edited, is_edited) != is_edited;
        if is_edited {
            self.keeps_soon(cx);
        } else if flips {
            self.forgets(cx);
        }
        if flips {
            cx.notify();
        }
    }

    fn keeps_soon(&mut self, cx: &mut Context<Self>) {
        if self.is_private {
            return;
        }
        let now = cx.background_executor().now();
        let first = *self.first_edit.get_or_insert(now);
        let left = Drafts::due(first, now).saturating_duration_since(now);
        self.drafting = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(left).await;
            this.update(cx, |this, cx| this.keeps(cx)).ok();
        }));
    }

    pub fn keeps(&mut self, cx: &mut Context<Self>) {
        let Some(page) = self.page() else {
            return;
        };
        if !self.is_edited || self.is_private {
            return;
        }
        let field = page.field.read(cx);
        let (text, cursor) = (field.text().clone(), field.selected_range());
        let (disk, path) = (Arc::clone(&self.disk), self.path.clone());
        let basis = page.basis.clone();
        let turn = disk.next_turn();
        self.first_edit = None;
        cx.background_spawn(async move {
            let draft = Draft {
                path: &path,
                text: &text.to_string(),
                basis: &basis,
                cursors: &[cursor],
            };
            disk.keep(turn, &draft);
        })
        .detach();
    }

    fn forgets(&mut self, cx: &mut Context<Self>) {
        self.first_edit = None;
        self.drafting = None;
        let (disk, path) = (Arc::clone(&self.disk), self.path.clone());
        let turn = disk.next_turn();
        cx.background_spawn(async move { disk.forget(turn, &path) })
            .detach();
    }

    pub fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(page) = self.page() else {
            return;
        };
        let has_nothing_to_write = !self.is_edited && page.trouble.is_none();
        if has_nothing_to_write || page.access != Access::Free {
            return;
        }
        if self.saving != Saving::No {
            self.saving = Saving::AndAgain;
            return;
        }
        let text = page.field.read(cx).text().clone();
        let basis = page.basis.clone();
        let is_gone = page.trouble == Some(Reason::Gone);
        let (disk, path) = (Arc::clone(&self.disk), self.path.clone());
        self.saving = Saving::Now;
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
        let saving = mem::replace(&mut self.saving, Saving::No);
        let Body::Text(page) = &mut self.body else {
            return;
        };
        match wrote {
            Wrote::Refused(reason) => page.trouble = Some(reason),
            Wrote::Saved(done) => {
                let Done {
                    asked,
                    basis,
                    taken,
                } = *done;
                page.trouble = None;
                page.is_left = false;
                page.basis = basis;
                let now = page.field.read(cx).text().to_string();
                if let Some(edits) = disk::catch_up(&asked, &now, &page.basis.text) {
                    bring(&page.field.clone(), &edits, window, cx);
                }
                if let Some(taken) = taken {
                    self.looks_again(taken, window, cx);
                }
                self.changed(cx);
            }
        }
        cx.notify();
        if saving == Saving::AndAgain {
            self.save(window, cx);
        }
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
            bring(&field, &edits, window, cx);
        }
    }

    pub fn discard(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let read = cx.background_spawn({
            let (path, disk) = (self.path.clone(), Arc::clone(&self.disk));
            async move { disk.read_afresh(&path) }
        });
        let handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            let Some(opened) = read.await else {
                return;
            };
            back_in(&this, handle, cx, |this, window, cx| {
                this.begins_anew(&opened, window, cx);
            });
        })
        .detach();
    }

    fn begins_anew(&mut self, opened: &Opened, window: &mut Window, cx: &mut Context<Self>) {
        let Body::Text(page) = &mut self.body else {
            return;
        };
        page.basis = Basis::found(opened);
        page.access = opened.access;
        page.trouble = None;
        page.is_left = false;
        let field = page.field.clone();
        let edits = Spans::between(&field.read(cx).text().to_string(), &opened.text);
        bring(&field, &edits, window, cx);
        self.changed(cx);
        cx.notify();
    }
}

fn back_in(
    this: &WeakEntity<Document>,
    window: AnyWindowHandle,
    cx: &mut AsyncApp,
    act: impl FnOnce(&mut Document, &mut Window, &mut Context<Document>),
) {
    let acts = |window: &mut Window, cx: &mut App| {
        this.update(cx, |this, cx| act(this, window, cx)).ok();
    };
    window.update(cx, |_, window, cx| acts(window, cx)).ok();
}

fn bring(field: &Entity<EditorState>, edits: &Spans, window: &mut Window, cx: &mut App) {
    field.update(cx, |field, cx| {
        let Some(whole) = edits.whole(&field.text().to_string()) else {
            return;
        };
        let Range { start, end } = field.selected_range();
        field.set_selected_range(whole.old, cx);
        field.replace(whole.new, window, cx);
        field.set_selected_range(edits.carry(start)..edits.carry(end), cx);
    });
}
