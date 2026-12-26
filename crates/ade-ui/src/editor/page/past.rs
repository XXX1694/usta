use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_files::Spans;
use ade_words as say;
use gpui_kit::{App, AppContext as _, Context, Window};

use super::CodePage;
use super::leaving::page;
use crate::command_palette::open_past;
use crate::editor::desk::How;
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
        let path = front.path().to_owned();
        if let Some(typed) = self.typed_in(&path, cx) {
            self.looks_back(path, Some(typed), window, cx);
        }
    }

    pub(crate) fn shows_past_of_a_file(
        &mut self,
        path: &Path,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open(path, How::ToStay, window, cx);
        let typed = self.typed_in(path, cx);
        self.looks_back(path.to_owned(), typed, window, cx);
    }

    fn typed_in(&self, path: &Path, cx: &App) -> Option<String> {
        let field = self.document(path)?.read(cx).field()?;
        Some(field.read(cx).text().to_string())
    }

    fn looks_back(
        &mut self,
        path: PathBuf,
        typed: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let disk = Arc::clone(&self.disk);
        let read = cx.background_spawn({
            let path = path.clone();
            async move {
                let on_disk = || Some(disk.read_afresh(&path)?.text.to_string());
                let text = typed.or_else(on_disk);
                text.map_or_else(Vec::new, |text| disk.past_of(&path, &text))
            }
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
            if let Some(now) = now {
                document.replaces(&Spans::between(&now, then), window, cx);
            }
        });
        self.takes_the_keyboard(window, cx);
    }
}
