use std::path::Path;
use std::sync::Arc;

use ade_words as say;
use gpui_kit::{App, AppContext as _, Context, Window};

use super::CodePage;
use super::leaving::page;
use crate::command_palette::open_past;
use crate::editor::disk::past::turned_into;
use crate::toasts::{self, Toast};

pub(crate) fn takes_the_past(path: &Path, then: &str, window: &mut Window, cx: &mut App) {
    if let Some(page) = page(cx) {
        page.update(cx, |page, cx| page.turns_into(path, then, window, cx));
    }
}

impl CodePage {
    pub fn shows_past_versions(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(front) = self.front().map(|front| front.read(cx)) else {
            return;
        };
        let Some(text) = front.field().map(|field| field.read(cx).text().clone()) else {
            return;
        };
        let (disk, path) = (Arc::clone(&self.disk), front.path().to_owned());
        let read = cx.background_spawn({
            let path = path.clone();
            async move { disk.past_of(&path, &text.to_string()) }
        });
        let cockpit = self.cockpit.clone();
        cx.spawn_in(window, async move |_, cx| {
            let past = read.await;
            cx.update(|window, cx| match past.is_empty() {
                true => toasts::push(Toast::info(say::code::no_past_versions()), window, cx),
                false => open_past(&cockpit, &path, past, window, cx),
            })
            .ok();
        })
        .detach();
    }

    fn turns_into(&mut self, path: &Path, then: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(document) = self.document(path).cloned() else {
            return;
        };
        document.update(cx, |document, cx| {
            let now = document
                .field()
                .map(|field| field.read(cx).text().to_string());
            if let Some(edits) = now.and_then(|now| turned_into(&now, then)) {
                document.replaces(&edits, window, cx);
            }
        });
        self.takes_the_keyboard(window, cx);
    }
}
