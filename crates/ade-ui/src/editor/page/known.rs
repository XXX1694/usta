use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_lsp::{Servers, Standing};
use gpui_kit::App;
use gpui_kit::component::input::{Rope, RopeExt as _};

use super::CodePage;
use super::leaving::page;
use crate::closed::Part;
use crate::editor::spot::{At, Spot};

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

pub(crate) fn shows_a_line(path: &Path, line: usize, cx: &mut App) {
    let Some(page) = page(cx).filter(|_| Part::Code.is_open()) else {
        return cx.reveal_path(path);
    };
    let spot = Spot {
        line,
        at: At::Start,
    };
    let cockpit = page.read(cx).cockpit.clone();
    cockpit.update(cx, |cockpit, cx| {
        cockpit.open_at(path.to_owned(), Some(spot), cx);
    });
}

pub(crate) fn lines_in_front(cx: &App) -> Option<usize> {
    let page = page(cx)?;
    let field = page.read(cx).front()?.read(cx).field()?;
    Some(field.read(cx).text().lines_len())
}

pub(crate) struct Speaker {
    pub(crate) path: PathBuf,
    pub(crate) servers: Option<Arc<Servers>>,
    pub(crate) standing: Option<Standing>,
}

pub(crate) fn speaker(cx: &App) -> Option<Speaker> {
    let page = page(cx)?;
    let page = page.read(cx);
    let path = page.path_in_front()?.to_owned();
    Some(Speaker {
        servers: page.tongues().servers().cloned(),
        standing: page.tongues().standing(&path).cloned(),
        path,
    })
}

pub(in crate::editor) fn unsaved_texts_of(page: &CodePage, cx: &App) -> Vec<(PathBuf, Rope)> {
    page.unsaved_texts(cx)
}

impl CodePage {
    pub(in crate::editor) fn opened_texts(&self, cx: &App) -> HashMap<PathBuf, Rope> {
        let all = self.opened.iter().filter_map(|(path, opened)| {
            let field = opened.document.read(cx).field()?;
            Some((path.clone(), field.read(cx).text().clone()))
        });
        all.collect()
    }

    fn unsaved_texts(&self, cx: &App) -> Vec<(PathBuf, Rope)> {
        let edited = self.opened.iter().filter_map(|(path, opened)| {
            let document = opened.document.read(cx);
            let field = document.field().filter(|_| document.is_edited())?;
            Some((path.clone(), field.read(cx).text().clone()))
        });
        edited.collect()
    }
}
