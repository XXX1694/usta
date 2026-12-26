use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

use ade_core::{EventId, TraceEvent, enclosed};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::base::{ElementExt as _, SelectableText};
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::menu::ContextMenuExt as _;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, ListAlignment, ListState, Pixels, Role, SharedString,
    TestSupportExt, Window, div, list,
};

use super::SessionView;
use super::by_usta::{ink_of_the_rule, signed};
use super::chapter::{measure_of, opens_a_chapter};
use super::items::{body_of, hour};
use super::message_acts::{self, beside_the_hour};
use super::reader::to_the_end;
use super::sheet::rule;
use super::shelf::enclosed_files;
use crate::fill;
use crate::flight::flying;
use crate::ids;
use crate::motion::risen;
use crate::theme::layout;
use crate::tokens::{Type, face, inner_ring, radius, size, space};
use crate::widgets::{ROW_GROUP, inline_icon};

const ROW_CHARS: usize = 72;
const FOLDS_OVER: usize = 14;
const FOLDED_ROWS: usize = 11;
const PAGED_OVER: usize = 60;
const PAGE_SHARE: f32 = 0.5;

pub(super) struct Paste {
    lines: Rc<[SharedString]>,
    list: ListState,
    seen: Rc<Cell<(usize, Pixels)>>,
}

impl Paste {
    fn new(text: &str) -> Self {
        let lines: Rc<[SharedString]> = written(text)
            .map(|line| SharedString::from(line.to_owned()))
            .collect();
        Self {
            list: ListState::new(lines.len(), ListAlignment::Top, layout::LIST_OVERDRAW),
            lines,
            seen: Rc::default(),
        }
    }
}

pub(super) fn written(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter(|line| !line.trim().is_empty())
}

fn rows_of(line: &str) -> usize {
    line.chars().count().div_ceil(ROW_CHARS).max(1)
}

fn takes_over(text: &str, limit: usize) -> bool {
    let mut rows = 0;
    written(text).any(|line| {
        rows += rows_of(line);
        rows > limit
    })
}

pub(super) fn folds(text: &str) -> bool {
    takes_over(enclosed::opened(text).words, FOLDS_OVER)
}

fn cut(line: &str, rows: usize) -> String {
    let end = line
        .char_indices()
        .nth(rows * ROW_CHARS)
        .map_or(line.len(), |(at, _)| at);
    let kept = &line[..end];
    let whole = kept.rfind(char::is_whitespace).unwrap_or(end);
    format!("{}…", kept[..whole].trim_end())
}

fn beginning(text: &str) -> Vec<String> {
    let mut left = FOLDED_ROWS;
    let mut shown = Vec::new();
    for line in written(text) {
        let rows = rows_of(line);
        if rows > left {
            shown.push(cut(line, left));
            break;
        }
        shown.push(line.to_owned());
        left -= rows;
        if left == 0 {
            break;
        }
    }
    shown
}

fn all_of(text: &str) -> String {
    match written(text).count() {
        0 | 1 => say::session::show_all_characters(text.chars().count()),
        lines => say::session::show_all_lines(lines),
    }
}

fn selectable(key: EventId, at: usize, line: SharedString, cx: &App) -> SelectableText {
    SelectableText::new(ids::prompt_line(key, at), line)
        .document_order(at as u64)
        .selection_color(cx.theme().selection)
}

fn paragraphs(key: EventId, lines: impl IntoIterator<Item = SharedString>, cx: &App) -> AnyElement {
    let lines = lines.into_iter().enumerate();
    v_flex()
        .w_full()
        .gap(space::S1)
        .cursor_text()
        .children(lines.map(|(at, line)| div().w_full().child(selectable(key, at, line, cx))))
        .contain_text_selection(ids::prompt_words(key))
        .into_any_element()
}

impl SessionView {
    pub(super) fn keep_paste(&mut self, event: &TraceEvent) {
        let text = enclosed::opened(body_of(event)).words;
        if self.is_expanded(event.id) && takes_over(text, PAGED_OVER) {
            self.pastes
                .entry(event.id)
                .or_insert_with(|| Paste::new(text));
        }
    }

    fn enclosed_in(&self, event: &TraceEvent, cx: &App) -> Vec<PathBuf> {
        let files = enclosed::opened(body_of(event)).files;
        if files.is_empty() {
            return Vec::new();
        }
        let root = self.root_of(event.session_id, cx).unwrap_or_default();
        files.into_iter().map(|file| root.join(file)).collect()
    }

    pub(super) fn look_at_enclosed(&mut self, event: &TraceEvent, cx: &mut Context<Self>) {
        for file in self.enclosed_in(event, cx) {
            self.look_at(&file, cx);
        }
    }
}

fn page(key: EventId, paste: &Paste, window: &Window) -> AnyElement {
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
                            .children(line.map(|line| selectable(key, at, line, cx)))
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

fn more(
    key: EventId,
    ix: usize,
    open: bool,
    text: &str,
    paged: Option<&Paste>,
    keys: (bool, Option<impl IntoElement>),
    cx: &Context<SessionView>,
) -> Div {
    let theme = cx.theme();
    let hover = fill::hover(cx);
    let (ringed, sight) = keys;
    let (label, icon) = if open {
        (say::session::show_less().to_owned(), IconName::ChevronDown)
    } else {
        (all_of(text), IconName::ChevronRight)
    };
    let scrolls = paged.map(|paste| {
        div()
            .min_w_0()
            .truncate()
            .type_caption()
            .text_color(theme.muted_foreground)
            .child(SharedString::from(to_the_end(paste.lines.len())))
    });
    let fold = h_flex()
        .id(ids::prompt_more(key))
        .h(size::ROW_SM)
        .mx(-space::S2)
        .px(space::S2)
        .gap(space::S1)
        .rounded(radius::MD)
        .type_meta()
        .text_color(theme.muted_foreground)
        .role(Role::Button)
        .aria_label(label.clone())
        .aria_expanded(open)
        .cursor_pointer()
        .relative()
        .hover(move |style| style.bg(hover))
        .when(ringed, |fold| fold.shadow(inner_ring(theme.ring)))
        .children(sight)
        .on_click(cx.listener(move |view, _, _, cx| view.toggle(key, ix, cx)))
        .child(SharedString::from(label))
        .child(inline_icon(icon))
        .test_support();
    h_flex()
        .w_full()
        .pt(space::S1)
        .justify_between()
        .gap(space::S3)
        .child(fold)
        .children(scrolls)
}

pub(super) fn prompt(
    view: &SessionView,
    ix: usize,
    event: &TraceEvent,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let key = event.id;
    let text = enclosed::opened(body_of(event)).words;
    let coming = view.coming(key, text, window, cx);
    let is_sent = !view.is_given(key);
    let files = view.enclosed_in(event, cx);
    let long = folds(text);
    let open = long && view.is_expanded(key);
    let paste = view.pastes.get(&key).filter(|_| open);
    let said = match paste {
        Some(paste) => page(key, paste, window),
        None if long && !open => {
            let lines = beginning(text).into_iter().map(SharedString::from);
            paragraphs(key, lines, cx)
        }
        None => {
            let lines = written(text).map(|line| SharedString::from(line.to_owned()));
            paragraphs(key, lines, cx)
        }
    };
    let chapter = opens_a_chapter(text);
    let at = match (is_sent, view.sheet().annotated()) {
        (true, true) => {
            let at = hour(event, size::CHAPTER_LINE.px(), face::CHAPTER.px(), cx);
            beside_the_hour(view, event, at, window, cx)
        }
        (true, false) => {
            let at = hour(event, size::META_LINE.px(), face::NOTE.px(), cx);
            beside_the_hour(view, event, at, window, cx)
        }
        (false, true) => hour(event, size::CHAPTER_LINE.px(), face::CHAPTER.px(), cx),
        (false, false) => div().into_any_element(),
    };
    let (beside, whole) = match coming.air {
        Some(_) => (coming.ink, 1.0),
        None => (1.0, coming.ink),
    };
    let at = match beside < 1.0 {
        true => div().opacity(beside).child(at).into_any_element(),
        false => at,
    };
    let said = match coming.air {
        Some(air) => flying(said, air).into_any_element(),
        None => said,
    };
    let ink = match view.is_what_broke_it(event, cx) {
        true => cx.theme().danger,
        false => ink_of_the_rule(text, cx),
    };
    let menu = message_acts::menu(cx.entity(), event);
    let column = view.sheet().measure(view.room.get());
    let narrower = chapter
        .then(|| written(text).next())
        .flatten()
        .and_then(|line| measure_of(line, column, window));
    let row = view
        .sheet()
        .row(
            Some(at),
            v_flex()
                .id(ids::prompt(key))
                .relative()
                .w_full()
                .min_w_0()
                .map(|said| {
                    if chapter {
                        said.type_chapter()
                    } else {
                        said.type_living()
                    }
                })
                .child(rule(ink).when(beside < 1.0, |rule| rule.opacity(beside)))
                .when(!text.is_empty(), |row| {
                    row.child(div().w_full().when_some(narrower, Div::max_w).child(said))
                })
                .when(long, |said| {
                    let keys = (view.rings(key, window), view.sighted(key));
                    said.child(more(key, ix, open, text, paste, keys, cx))
                })
                .when(!long, |said| said.children(view.sighted(key)))
                .children(signed(view, event, text, cx))
                .when(!files.is_empty(), |row| {
                    let files = enclosed_files(view, key, &files, window, cx);
                    row.child(
                        div()
                            .w_full()
                            .when(!text.is_empty(), |files| files.pt(space::S2))
                            .child(files),
                    )
                })
                .test_support()
                .map(|said| match is_sent {
                    true => said.context_menu(menu).into_any_element(),
                    false => said.into_any_element(),
                }),
        )
        .group(ROW_GROUP);
    match whole < 1.0 {
        true => risen(row, whole).into_any_element(),
        false => row.into_any_element(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_prompt_folds_by_what_it_takes_on_the_screen() {
        assert!(!folds(&"a line\n".repeat(FOLDS_OVER)));
        assert!(folds(&"a line\n".repeat(FOLDS_OVER + 1)));
        assert!(!folds(&"\n\n".repeat(100)), "empty lines are not drawn");
        assert!(folds(&"word ".repeat(400)), "one line can be long");
    }

    #[test]
    fn a_folded_prompt_begins_as_it_was_written() {
        let text = "one\n\ntwo\n".to_owned() + &"more\n".repeat(40);
        let shown = beginning(&text);
        assert_eq!(shown.len(), FOLDED_ROWS);
        assert_eq!(shown[..3], ["one", "two", "more"]);
        let endless = beginning(&"word ".repeat(400));
        assert_eq!(endless.len(), 1);
        assert!(endless[0].ends_with("word…"));
        assert!(endless[0].chars().count() <= FOLDED_ROWS * ROW_CHARS + 1);
        assert_eq!(beginning(&"ж".repeat(2_000)).len(), 1);
    }

    #[test]
    fn what_is_hidden_is_counted_in_lines_or_letters() {
        assert_eq!(all_of("a\n\nb\nc"), "Show all 3 lines");
        assert_eq!(all_of("abcd"), "Show all 4 characters");
    }
}
