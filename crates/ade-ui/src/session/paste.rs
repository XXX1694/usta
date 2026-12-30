use std::cell::Cell;
use std::rc::Rc;

use ade_core::EventId;
use gpui_kit::base::{ElementExt as _, SelectableText};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{ActiveTheme, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ListAlignment, ListState, Pixels, SharedString, TestSupportExt, Window, div,
    list,
};

use super::SessionView;
use super::find::{Marks, holds_it, styled};
use super::prompt::written;
use crate::ids;
use crate::theme::layout;
use crate::tokens::space;

const PAGE_SHARE: f32 = 0.5;

pub(super) struct Paste {
    lines: Rc<[SharedString]>,
    list: ListState,
    seen: Rc<Cell<(usize, Pixels)>>,
}

impl Paste {
    pub(super) fn new(text: &str) -> Self {
        let lines: Rc<[SharedString]> = written(text)
            .map(|line| SharedString::from(line.to_owned()))
            .collect();
        Self {
            list: ListState::new(lines.len(), ListAlignment::Top, layout::LIST_OVERDRAW),
            lines,
            seen: Rc::default(),
        }
    }
    pub(super) fn line_count(&self) -> usize {
        self.lines.len()
    }
}

fn selectable(
    key: EventId,
    at: usize,
    line: SharedString,
    marks: Marks,
    cx: &App,
) -> SelectableText {
    SelectableText::new(ids::prompt_line(key, at), line)
        .highlights(styled(marks, cx))
        .document_order(at as u64)
        .selection_color(cx.theme().selection)
}

pub(super) fn paragraphs(
    view: &SessionView,
    key: EventId,
    lines: impl IntoIterator<Item = SharedString>,
    cx: &App,
) -> AnyElement {
    let marker = view.marker(key);
    let lines = lines.into_iter().enumerate();
    v_flex()
        .w_full()
        .gap(space::S1)
        .cursor_text()
        .children(lines.map(|(at, line)| {
            let marks = marker.as_ref().map(|marker| marker.marks(&line));
            let marks = marks.unwrap_or_default();
            let sees = holds_it(&marks).then(|| view.sees_the_place()).flatten();
            div()
                .relative()
                .w_full()
                .child(selectable(key, at, line, marks, cx))
                .children(sees)
        }))
        .contain_text_selection(ids::prompt_words(key))
        .into_any_element()
}

pub(super) fn page(view: &SessionView, key: EventId, paste: &Paste, window: &Window) -> AnyElement {
    let marker = view.marker(key);
    let marks: Option<Vec<Marks>> = marker.map(|marker| {
        let lines = paste.lines.iter();
        lines.map(|line| marker.marks(line)).collect()
    });
    let here = marks.iter().flatten().position(holds_it);
    if let Some(here) = here.filter(|_| view.brings_the_line()) {
        paste.list.scroll_to_reveal_item(here);
    }
    let (lines, list_state, seen) = (paste.lines.clone(), paste.list.clone(), paste.seen.clone());
    let wheeled = paste.list.clone();
    div()
        .id(ids::prompt_page(key))
        .relative()
        .w_full()
        .h(window.viewport_size().height * PAGE_SHARE)
        .on_scroll(move |_, _, cx| {
            let top = wheeled.logical_scroll_top();
            let at = (top.item_ix, top.offset_in_item);
            if seen.replace(at) != at {
                cx.stop_propagation();
            }
        })
        .child(
            div()
                .size_full()
                .child(
                    list(list_state.clone(), move |at, _, cx| {
                        let line = lines.get(at).cloned();
                        div()
                            .w_full()
                            .pb(space::S1)
                            .cursor_text()
                            .children(line.map(|line| {
                                let marks = marks.as_ref().and_then(|all| all.get(at));
                                let marks = marks.cloned().unwrap_or_default();
                                selectable(key, at, line, marks, cx)
                            }))
                            .into_any_element()
                    })
                    .size_full(),
                )
                .contain_text_selection(ids::prompt_words(key)),
        )
        .test_support()
        .vertical_scrollbar(&list_state)
        .into_any_element()
}
