use std::path::Path;

use ade_words as say;
use gpui_kit::{Context, Window};

use super::CodePage;
use crate::dialogs::{self, Question, Weight};
use crate::editor::desk::How;
use crate::toasts::{self, Toast};

impl CodePage {
    pub(in crate::editor) fn saves_everything(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let edited = self.opened.values().map(|opened| opened.document.clone());
        let edited = edited.filter(|document| document.read(cx).is_edited());
        for document in edited.collect::<Vec<_>>() {
            document.update(cx, |document, cx| document.save(window, cx));
        }
    }

    pub fn close_the_front(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.path_in_front().map(Path::to_owned) {
            Some(front) => self.close(&front, window, cx),
            None if self.is_hunting() => self.hunts_no_more(window, cx),
            None => self
                .cockpit
                .update(cx, |cockpit, cx| cockpit.leave_code(cx)),
        }
    }

    pub fn close(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        let asks = self
            .document(path)
            .is_some_and(|document| document.read(cx).would_be_lost());
        if asks {
            self.asks_to_close(path, window, cx);
        } else {
            self.closes(path, window, cx);
        }
    }

    fn asks_to_close(&self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let is_private = self
            .document(path)
            .is_some_and(|document| document.read(cx).is_private());
        let note = match is_private {
            true => say::code::private_file(),
            false => say::code::lost_unless_saved(),
        };
        let question = Question {
            title: say::code::save_question(name).into(),
            note: note.into(),
            answer: say::code::save(),
            weight: Weight::Usual,
        };
        let (saves, throws) = (cx.weak_entity(), cx.weak_entity());
        let (saved, thrown) = (path.to_owned(), path.to_owned());
        dialogs::ask_with_another_way(
            question,
            say::code::do_not_save(),
            window,
            cx,
            move |window, cx| {
                saves
                    .update(cx, |page, cx| page.saves_and_closes(&saved, window, cx))
                    .ok();
            },
            move |window, cx| {
                throws
                    .update(cx, |page, cx| page.throws_away(&thrown, window, cx))
                    .ok();
            },
        );
    }

    pub(in crate::editor) fn saves_and_closes(
        &mut self,
        path: &Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(document) = self.document(path).cloned() else {
            return;
        };
        let saved = document.update(cx, |document, cx| document.saves(window, cx));
        let path = path.to_owned();
        cx.spawn_in(window, async move |page, cx| {
            let is_saved = saved.await;
            cx.update(|window, cx| {
                page.update(cx, |page, cx| match is_saved {
                    true => page.closes(&path, window, cx),
                    false => page.open(&path, How::ToStay, window, cx),
                })
                .ok();
            })
            .ok();
        })
        .detach();
    }

    pub(in crate::editor) fn throws_away(
        &mut self,
        path: &Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(thrown) = self.opened.remove(path) {
            self.disk.leave(path);
            thrown
                .document
                .update(cx, |document, cx| document.forgets(cx));
        }
        self.closes(path, window, cx);
    }

    fn closes(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        self.desk.close(path);
        self.lets_go(path, window, cx);
        if self.desk.front().is_some() || self.hunt.is_some() {
            self.is_hunting |= self.desk.front().is_none();
            self.takes_the_keyboard(window, cx);
        } else {
            self.cockpit
                .update(cx, |cockpit, cx| cockpit.leave_code(cx));
        }
        self.remembers_soon(cx);
        cx.notify();
    }

    fn tells_it_is_kept(path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        let name = path.file_name().unwrap_or(path.as_os_str());
        let (page, path) = (cx.weak_entity(), path.to_owned());
        let toast = Toast::info(say::code::closed_unsaved())
            .title(name.to_string_lossy().into_owned())
            .key(path.to_string_lossy().into_owned())
            .on_click(move |window, cx| {
                page.update(cx, |page, cx| page.open(&path, How::ToStay, window, cx))
                    .ok();
            });
        toasts::push(toast, window, cx);
    }

    pub(super) fn lets_go(&mut self, path: &Path, window: &Window, cx: &mut Context<Self>) {
        let Some(opened) = self.opened.remove(path) else {
            return;
        };
        self.speaks_no_more_of(path);
        let kept = opened
            .document
            .update(cx, |document, cx| document.keeps(cx));
        let path = path.to_owned();
        self.let_go.insert(path.clone(), opened);
        cx.spawn_in(window, async move |page, cx| {
            let is_kept = kept.await;
            cx.update(|window, cx| {
                page.update(cx, |page, cx| page.has_let_go(&path, is_kept, window, cx))
                    .ok();
            })
            .ok();
        })
        .detach();
    }

    fn has_let_go(
        &mut self,
        path: &Path,
        is_kept: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(opened) = self.let_go.get(path) else {
            return;
        };
        let document = opened.document.read(cx);
        if document.is_safe() {
            if document.is_edited() {
                Self::tells_it_is_kept(path, window, cx);
            }
            self.let_go.remove(path);
            self.disk.leave(path);
        } else if !is_kept {
            self.open(path, How::ToStay, window, cx);
            self.asks_to_close(path, window, cx);
        }
    }
}
