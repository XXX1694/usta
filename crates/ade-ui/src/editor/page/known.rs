use std::path::PathBuf;

use gpui_kit::App;
use gpui_kit::component::input::{Rope, RopeExt as _};

use super::CodePage;
use super::leaving::page;

pub(crate) fn recent_files(cx: &App) -> Vec<PathBuf> {
    let page = page(cx);
    page.map(|page| page.read(cx).desk.recent().to_vec())
        .unwrap_or_default()
}

pub(crate) fn unsaved_texts(cx: &App) -> Vec<(PathBuf, Rope)> {
    let page = page(cx);
    page.map(|page| page.read(cx).unsaved_texts(cx))
        .unwrap_or_default()
}

pub(crate) fn lines_in_front(cx: &App) -> Option<usize> {
    let page = page(cx)?;
    let field = page.read(cx).front()?.read(cx).field()?;
    Some(field.read(cx).text().lines_len())
}

impl CodePage {
    fn unsaved_texts(&self, cx: &App) -> Vec<(PathBuf, Rope)> {
        let edited = self.opened.iter().filter_map(|(path, opened)| {
            let document = opened.document.read(cx);
            let field = document.field().filter(|_| document.is_edited())?;
            Some((path.clone(), field.read(cx).text().clone()))
        });
        edited.collect()
    }
}
