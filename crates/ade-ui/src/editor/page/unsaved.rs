use std::path::{Path, PathBuf};

use gpui_kit::{App, Context};

use super::CodePage;
use crate::editor::document::Document;

impl CodePage {
    fn unsaved(&self, cx: &App) -> Vec<PathBuf> {
        let is_unsaved = |path: &Path| {
            let document = self.document(path).map(|document| document.read(cx));
            document.map_or_else(|| self.is_left_unsaved(path), Document::is_edited)
        };
        let tabs = self.desk().tabs().iter().map(|tab| &tab.path);
        tabs.filter(|path| is_unsaved(path)).cloned().collect()
    }

    pub(in crate::editor) fn tells_what_is_unsaved(&self, cx: &mut Context<Self>) {
        let unsaved = self.unsaved(cx);
        if self.cockpit.read(cx).unsaved_files() == unsaved {
            return;
        }
        let cockpit = self.cockpit.clone();
        cx.defer(move |cx| {
            cockpit.update(cx, |cockpit, cx| cockpit.has_unsaved_files(unsaved, cx));
        });
    }
}
