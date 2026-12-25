use std::path::PathBuf;
use std::sync::Arc;

use gpui_kit::{Context, Subscription, Task, Window};

use super::CodePage;
use crate::editor::disk::Disk;

pub(super) fn listens(disk: &Arc<Disk>, window: &Window, cx: &mut Context<CodePage>) -> Task<()> {
    let stirred = disk.stirred();
    cx.spawn_in(window, async move |page, cx| {
        let Some(mut stirred) = stirred else {
            return;
        };
        while let Some(paths) = stirred.recv().await {
            let heard = cx.update(|window, cx| {
                page.update(cx, |page, cx| page.stirs(&paths, window, cx))
                    .is_ok()
            });
            if !heard.unwrap_or_default() {
                return;
            }
        }
    })
}

pub(super) fn looks_on_return(window: &mut Window, cx: &mut Context<CodePage>) -> Subscription {
    cx.observe_window_activation(window, |page, window, _| {
        if window.is_window_active() {
            page.disk.look_now();
            page.seeks_the_missing_servers();
        }
    })
}

impl CodePage {
    fn stirs(&mut self, paths: &[PathBuf], window: &mut Window, cx: &mut Context<Self>) {
        for path in paths {
            if let Some(document) = self.document(path).cloned() {
                document.update(cx, |document, cx| document.looks(window, cx));
            }
        }
    }
}
