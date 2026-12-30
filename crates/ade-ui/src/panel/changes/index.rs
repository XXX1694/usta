use std::collections::HashMap;

use ade_core::SessionId;
use ade_git::FileDiff;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Pixels, Role, SharedString, TestSupportExt, Window};

use super::head::file_place;
use super::shown::Shown;
use crate::cockpit::GitView;
use crate::figures::stat;
use crate::fill;
use crate::focus::Keyboard as _;
use crate::ids;
use crate::panel::Panel;
use crate::tokens::{Type, road, size, space};
use crate::widgets::inline_icon;

const SEVERAL: usize = 4;
const SHORT: usize = 12;
const FIRST: usize = 4;

#[derive(Default)]
pub(super) struct Index {
    turned: HashMap<SessionId, bool>,
    is_low: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Listing {
    Nothing,
    All,
    First,
    Folded,
    Unfolded,
}

impl Index {
    pub(super) fn forget(&mut self, session: SessionId) {
        self.turned.remove(&session);
    }

    pub(super) fn sees(&mut self, window: &Window) {
        self.is_low = window.viewport_size().height < road::LOW_WINDOW;
    }

    fn listing(&self, session: SessionId, files: usize) -> Listing {
        let is_turned = self.turned.get(&session).copied().unwrap_or_default();
        match files {
            0..SEVERAL => Listing::Nothing,
            _ if files > SHORT && is_turned => Listing::Unfolded,
            _ if files > SHORT => Listing::Folded,
            _ if self.is_low && files > FIRST + 1 && !is_turned => Listing::First,
            _ => Listing::All,
        }
    }

    fn rows(&self, session: SessionId, files: usize) -> usize {
        match self.listing(session, files) {
            Listing::Nothing => 0,
            Listing::All => files,
            Listing::First => FIRST + 1,
            Listing::Folded => 1,
            Listing::Unfolded => files + 1,
        }
    }

    fn place(&self, session: SessionId, files: usize, at: usize) -> Option<usize> {
        match self.listing(session, files) {
            Listing::Nothing => None,
            Listing::All => Some(at),
            Listing::First => (at < FIRST).then_some(at),
            Listing::Folded => None,
            Listing::Unfolded => Some(at + 1),
        }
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
        let place = self.review.index.place(*session, view.files.len(), at);
        place.map(|over| size::ROW_SM.px() * over as f32)
    }

    fn turn_the_index(&mut self, session: SessionId, opens: bool, cx: &mut Context<Self>) {
        self.review.index.turned.insert(session, opens);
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

fn turns(told: String, is_open: bool, session: SessionId, cx: &Context<Panel>) -> AnyElement {
    let told = SharedString::from(told);
    let chevron = inline_icon(match is_open {
        true => IconName::ChevronDown,
        false => IconName::ChevronRight,
    });
    h_flex()
        .id(ids::CHANGES_INDEX)
        .w_full()
        .h(size::ROW_SM)
        .px(space::S5)
        .gap(space::S2)
        .type_meta()
        .text_color(cx.theme().muted_foreground)
        .cursor_pointer()
        .role(Role::Button)
        .aria_label(told.clone())
        .aria_expanded(is_open)
        .keyboard_stop(cx)
        .on_click(cx.listener(move |this, _, _, cx| {
            this.turn_the_index(session, !is_open, cx);
        }))
        .child(told)
        .child(chevron)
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
    let listing = panel.review.index.listing(session, count);
    let (over, listed, under) = match listing {
        Listing::Nothing => return None,
        Listing::All => (None, count, None),
        Listing::First => (None, FIRST, Some(say::home::more(count - FIRST))),
        Listing::Folded => (Some(false), 0, None),
        Listing::Unfolded => (Some(true), count, None),
    };
    let over = over.map(|is_open| turns(say::road::list().to_owned(), is_open, session, cx));
    let under = under.map(|told| turns(told, false, session, cx));
    let files = view.files.iter().zip(contents).enumerate().take(listed);
    let files = files.map(|(at, (file, content))| {
        let is_viewed = panel.is_viewed(session, &file.path, *content);
        row(at, file, is_viewed, session, cx)
    });
    let body = v_flex()
        .w_full()
        .h(height(panel.review.index.rows(session, count)))
        .flex_none()
        .overflow_hidden()
        .children(over)
        .children(files.collect::<Vec<_>>())
        .children(under);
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
        assert_eq!(index.place(session, 3, 0), None);
        assert_eq!(index.place(session, 4, 0), Some(0));
        index.turned.insert(session, true);
        assert_eq!(index.rows(session, 13), 14);
        index.forget(session);
        assert_eq!(index.rows(session, 13), 1);
    }

    #[test]
    fn a_low_window_lists_four_and_says_how_many_are_left() {
        let mut index = Index {
            is_low: true,
            ..Index::default()
        };
        let session = SessionId::new();
        for (files, rows) in [(3, 0), (4, 4), (5, 5), (6, 5), (8, 5), (13, 1)] {
            assert_eq!(index.rows(session, files), rows, "{files} files");
        }
        assert_eq!(index.place(session, 8, 3), Some(3));
        assert_eq!(index.place(session, 8, 4), None);
        index.turned.insert(session, true);
        assert_eq!(index.rows(session, 8), 8);
        assert_eq!(index.place(session, 8, 7), Some(7));
    }
}
