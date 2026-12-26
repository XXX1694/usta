use std::path::{Path, PathBuf};

use ade_git::Checkpoints;
use gpui_kit::{App, AppContext as _, Context, Entity};

use super::CodePage;
use crate::editor::document::Document;

impl CodePage {
    pub(super) fn is_saved_by_hand(&self, document: &Entity<Document>, cx: &mut Context<Self>) {
        let read = document.read(cx);
        let (path, real) = (read.path().to_owned(), read.real().map(Path::to_owned));
        self.cockpit.update(cx, |cockpit, cx| {
            cockpit.a_person_saved(std::slice::from_ref(&path), cx);
        });
        kept_as_saved(vec![real.unwrap_or(path)], cx);
    }

    pub(super) fn are_saved_by_hand(&self, files: Vec<PathBuf>, cx: &mut Context<Self>) {
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.a_person_saved(&files, cx));
        kept_as_saved(files, cx);
    }
}

fn kept_as_saved(files: Vec<PathBuf>, cx: &App) {
    if files.is_empty() {
        return;
    }
    cx.background_spawn(async move {
        let folder = files.first().and_then(|file| file.parent());
        let Some(folder) = folder.map(Path::to_owned) else {
            return;
        };
        if let Err(error) = Checkpoints::are_saved_by_hand(&folder, &files) {
            tracing::debug!(%error, "a point does not know what was saved by hand");
        }
    })
    .detach();
}
