use std::path::{Path, PathBuf};

use ade_git::Checkpoints;
use gpui_kit::{App, AppContext as _, Entity};

use crate::editor::document::Document;

pub(super) fn is_saved(document: &Entity<Document>, cx: &App) {
    let read = document.read(cx);
    let real = read.real().unwrap_or(read.path()).to_owned();
    are_saved(vec![real], cx);
}

pub(super) fn are_saved(files: Vec<PathBuf>, cx: &App) {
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
