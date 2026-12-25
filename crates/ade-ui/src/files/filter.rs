use std::rc::Rc;
use std::sync::Arc;

use ade_files::index;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, Sizable as _, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, AppContext as _, Context, SharedString, TestSupportExt, Window, div};

use super::Files;
use super::model::{Row, filtered};
use crate::theme::layout;
use crate::tokens::{Type, size, space};
use crate::words::Words as _;
use crate::{fill, ids};

#[derive(Default)]
pub(super) struct Filter {
    typed: String,
    list: Option<Arc<index::Files>>,
    is_listing: bool,
    is_old: bool,
    with_ignored: bool,
    found: Option<Rc<Vec<Row>>>,
    count: usize,
}

impl Filter {
    pub(super) fn is_on(&self) -> bool {
        !self.typed.is_empty()
    }

    pub(super) fn rows(&self) -> Option<&Rc<Vec<Row>>> {
        self.found.as_ref().filter(|_| self.is_on())
    }

    pub(super) fn is_old(&mut self) {
        self.is_old = true;
    }

    fn looks(&mut self) {
        self.found = None;
        if let Some(list) = self.list.as_ref().filter(|_| !self.typed.is_empty()) {
            let (rows, count) = filtered(list, &self.typed);
            (self.found, self.count) = (Some(Rc::new(rows)), count);
        }
    }
}

impl Files {
    pub fn types(&mut self, letters: &str, cx: &mut Context<Self>) {
        self.filter.typed.push_str(letters);
        self.filters(cx);
    }

    pub(super) fn takes_a_letter_back(&mut self, cx: &mut Context<Self>) {
        self.filter.typed.pop();
        self.filters(cx);
    }

    pub(super) fn stops_filtering(&mut self, cx: &mut Context<Self>) {
        self.filter = Filter::default();
        self.lays(cx);
        self.brings_into_view();
    }

    pub(super) fn filters(&mut self, cx: &mut Context<Self>) {
        if self.filter.list.is_none() || self.filter.is_old {
            self.lists(cx);
        }
        self.filter.looks();
        self.lays(cx);
        let first = self.rows.iter().find(|row| !row.is_folder());
        if self.filter.is_on() {
            self.at = first.map(|row| row.path.clone());
            self.brings_into_view();
        }
    }

    fn lists(&mut self, cx: &mut Context<Self>) {
        if self.filter.is_listing {
            return;
        }
        (self.filter.is_listing, self.filter.is_old) = (true, false);
        let (root, with_ignored) = (self.model.root().to_owned(), self.filter.with_ignored);
        let list = cx.background_spawn(async move {
            match with_ignored {
                true => index::Files::with_ignored(&root),
                false => index::Files::under(&root),
            }
        });
        cx.spawn(async move |this, cx| {
            let list = list.await;
            this.update(cx, |files, cx| {
                files.filter.is_listing = false;
                if list.root == *files.model.root() && files.filter.is_on() {
                    files.filter.list = Some(Arc::new(list));
                    files.filters(cx);
                }
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn filter_line(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if !self.filter.is_on() {
            return None;
        }
        let quiet = fill::idle(cx);
        let count = self.filter.found.as_ref().map(|_| self.filter.count);
        let line = h_flex()
            .id(ids::FILES_FILTER)
            .flex_none()
            .h(size::ROW_SM)
            .mx(space::S2)
            .px(space::S3)
            .gap(space::S2)
            .border_b(layout::HAIRLINE)
            .border_color(cx.theme().primary)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .type_meta()
                    .text_color(cx.theme().foreground)
                    .child(SharedString::from(self.filter.typed.clone())),
            )
            .children(
                count.map(|count| div().type_note().text_color(quiet).child(count.to_string())),
            )
            .child(
                Button::new(ids::FILES_FILTER_CLEAR)
                    .ghost()
                    .xsmall()
                    .icon(IconName::X)
                    .text_color(quiet)
                    .tooltip(say::common::close())
                    .on_click(cx.listener(|files, _, _, cx| files.stops_filtering(cx))),
            )
            .test_support();
        Some(line.into_any_element())
    }

    pub(super) fn nothing(&self, _: &Window, cx: &Context<Self>) -> AnyElement {
        let words = match self.filter.is_on() {
            true if self.filter.found.is_none() => say::code::reading_dots().to_owned(),
            true => say::code::not_found(&self.filter.typed),
            false => say::code::nothing_here_yet().to_owned(),
        };
        let has_found_nothing = self.filter.is_on() && self.filter.found.is_some();
        let more = (has_found_nothing && !self.filter.with_ignored).then(|| {
            Button::new(ids::FILES_WITH_IGNORED)
                .label(say::code::search_ignored_too())
                .control(cx)
                .on_click(cx.listener(|files, _, _, cx| {
                    files.filter.with_ignored = true;
                    files.filter.list = None;
                    files.filters(cx);
                }))
        });
        let fresh = (!self.filter.is_on() && self.has_a_folder()).then(|| {
            Button::new(ids::FILES_FIRST)
                .label(say::code::new_file())
                .control(cx)
                .on_click(cx.listener(|files, _, window, cx| {
                    let root = files.model.root().to_owned();
                    files.names_a_new(&root, false, window, cx);
                }))
        });
        div()
            .px(space::S5)
            .py(space::S2)
            .flex()
            .flex_col()
            .items_start()
            .gap(space::S2)
            .type_note()
            .text_color(fill::idle(cx))
            .child(SharedString::from(words))
            .children(more)
            .children(fresh)
            .into_any_element()
    }
}
