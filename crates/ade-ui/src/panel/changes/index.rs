use std::collections::HashMap;

use ade_core::SessionId;
use ade_git::FileDiff;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Pixels, Role, SharedString, TestSupportExt};

use super::head::file_place;
use super::shelf::Shown;
use crate::cockpit::GitView;
use crate::figures::stat;
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::panel::Panel;
use crate::tokens::{Type, size, space};
use crate::widgets::inline_icon;

const SEVERAL: usize = 4;
const SHORT: usize = 12;

#[derive(Default)]
pub(super) struct Index {
    turned: HashMap<SessionId, bool>,
}

impl Index {
    pub(super) fn forget(&mut self, session: SessionId) {
        self.turned.remove(&session);
    }

    fn is_open(&self, session: SessionId, files: usize) -> bool {
        let turned = self.turned.get(&session).copied();
        files <= SHORT || turned.unwrap_or_default()
    }

    fn rows(&self, session: SessionId, files: usize) -> usize {
        let is_listed = files >= SEVERAL && self.is_open(session, files);
        usize::from(files > SHORT) + if is_listed { files } else { 0 }
    }
}

fn height(rows: usize) -> Pixels {
    match rows {
        0 => Pixels::ZERO,
        rows => size::ROW_SM.px() * rows as f32 + space::S2,
    }
}

impl Panel {
    pub(super) fn index_rows(&self, session: SessionId, shown: &Shown) -> usize {
        match shown {
            Shown::Review(view) => self.review.index.rows(session, view.files.len()),
            Shown::Edits(_) => 0,
        }
    }

    pub(super) fn height_of_the_index(&self) -> Pixels {
        let shown = self.review.shelf.shown();
        let rows = shown.map(|(session, shown)| self.index_rows(*session, shown));
        height(rows.unwrap_or_default())
    }

    pub(super) fn place_in_the_index(&self, at: usize) -> Option<Pixels> {
        let (session, Shown::Review(view)) = self.review.shelf.shown()? else {
            return None;
        };
        let over = usize::from(view.files.len() > SHORT) + at;
        let is_open = self.review.index.is_open(*session, view.files.len());
        is_open.then(|| size::ROW_SM.px() * over as f32)
    }

    fn turn_the_index(&mut self, session: SessionId, opens: bool, cx: &mut Context<Self>) {
        self.review.index.turned.insert(session, opens);
        cx.notify();
    }

    fn lead_to_a_file(&mut self, at: usize, cx: &mut Context<Self>) {
        self.review.shelf.lead_to_the_file(at);
        cx.notify();
    }
}

fn row(
    at: usize,
    file: &FileDiff,
    is_viewed: bool,
    session: SessionId,
    cx: &Context<Panel>,
) -> AnyElement {
    let theme = cx.theme();
    let figures = ids::index_figures(session, &file.path);
    let hover = fill::hover(cx);
    let tick = is_viewed.then(|| inline_icon(IconName::Check).text_color(theme.muted_foreground));
    h_flex()
        .id(ids::index_file(&file.path))
        .w_full()
        .h(size::ROW_SM)
        .px(space::S5)
        .gap(space::S3)
        .cursor_pointer()
        .role(Role::Button)
        .aria_label(SharedString::from(file.path.clone()))
        .hover(move |row| row.bg(hover))
        .on_click(cx.listener(move |this, _, _, cx| this.lead_to_a_file(at, cx)))
        .child(file_place(
            ids::index_file_name(&file.path),
            &file.path,
            is_viewed,
            cx,
        ))
        .children(tick)
        .child(stat(&figures, file.added, file.removed, cx))
        .test_support()
        .into_any_element()
}

pub(super) fn index(
    panel: &Panel,
    session: SessionId,
    view: &GitView,
    contents: &[u64],
    cx: &Context<Panel>,
) -> Option<AnyElement> {
    let count = view.files.len();
    let rows = panel.review.index.rows(session, count);
    if rows == 0 {
        return None;
    }
    let is_open = rows > 1;
    let theme = cx.theme();
    let told = say::road::list();
    let chevron = inline_icon(match is_open {
        true => IconName::ChevronDown,
        false => IconName::ChevronRight,
    });
    let first = h_flex()
        .id(ids::CHANGES_INDEX)
        .w_full()
        .h(size::ROW_SM)
        .px(space::S5)
        .gap(space::S2)
        .type_meta()
        .text_color(theme.muted_foreground)
        .cursor_pointer()
        .role(Role::Button)
        .aria_label(told)
        .aria_expanded(is_open)
        .keyboard_stop(cx)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.turn_the_index(session, !is_open, cx);
        }))
        .child(told)
        .child(chevron)
        .test_support();
    let first = (count > SHORT).then_some(first);
    let files = view.files.iter().zip(contents).enumerate();
    let files = files.filter(|_| is_open).map(|(at, (file, content))| {
        let is_viewed = panel.is_viewed(session, &file.path, *content);
        row(at, file, is_viewed, session, cx)
    });
    let body = v_flex()
        .w_full()
        .h(height(rows))
        .flex_none()
        .overflow_hidden()
        .children(first)
        .children(files);
    Some(body.into_any_element())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_few_files_are_listed_and_many_stand_folded() {
        let mut index = Index::default();
        let session = SessionId::new();
        for (files, rows) in [(0, 0), (1, 0), (3, 0), (4, 4), (12, 12), (13, 1), (90, 1)] {
            assert_eq!(index.rows(session, files), rows, "{files} files");
        }
        index.turned.insert(session, true);
        assert_eq!(index.rows(session, 13), 14);
        index.forget(session);
        assert_eq!(index.rows(session, 13), 1);
    }
}
