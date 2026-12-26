use std::path::{Path, PathBuf};

use ade_words as say;
use gpui_kit::{App, AsyncWindowContext, Context, Entity, Task, WeakEntity, Window};
use tokio::sync::oneshot;

use super::CodePage;
use super::leaving::page;
use crate::editor::desk::How;
use crate::editor::document::Document;

pub(crate) fn saves_these(files: Vec<PathBuf>, window: &mut Window, cx: &mut App) -> Task<bool> {
    match page(cx) {
        Some(page) => page.update(cx, |page, cx| page.saves_these(files, window, cx)),
        None => Task::ready(files.is_empty()),
    }
}

pub(crate) fn word_of_the_end(is_changing: bool, has_unsaved: bool) -> &'static str {
    match (is_changing, has_unsaved) {
        (true, _) => say::code::when_the_agent_stops(),
        (false, true) => say::code::save_and_finish_the_merge(),
        (false, false) => say::code::finish_the_merge(),
    }
}

async fn is_saved(page: &WeakEntity<CodePage>, path: &Path, cx: &mut AsyncWindowContext) -> bool {
    let begun = page.update_in(cx, |page, window, cx| {
        page.wakes(path, window, cx);
        let document = page.document(path)?.clone();
        Some((CodePage::once_read(&document, cx), document))
    });
    let Ok(Some((read, document))) = begun else {
        return false;
    };
    read.await;
    let saves = |window: &mut Window, cx: &mut App| {
        document.update(cx, |document, cx| document.saves(window, cx))
    };
    match cx.update(saves) {
        Ok(saved) => saved.await,
        Err(_) => false,
    }
}

impl CodePage {
    fn once_read(document: &Entity<Document>, cx: &mut Context<Self>) -> Task<()> {
        if !document.read(cx).is_being_read() {
            return Task::ready(());
        }
        let (tell, told) = oneshot::channel();
        let mut tell = Some(tell);
        let hears = cx.observe(document, move |_, document, cx| {
            let is_read = !document.read(cx).is_being_read();
            if let Some(tell) = tell.take_if(|_| is_read) {
                tell.send(()).ok();
            }
        });
        cx.spawn(async move |_, _| {
            told.await.ok();
            drop(hears);
        })
    }

    pub(super) fn saves_these(
        &mut self,
        files: Vec<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Task<bool> {
        cx.spawn_in(window, async move |page, cx| {
            for path in files {
                if is_saved(&page, &path, cx).await {
                    continue;
                }
                page.update_in(cx, |page, window, cx| {
                    page.open(&path, How::ToStay, window, cx);
                })
                .ok();
                return false;
            }
            true
        })
    }
}
