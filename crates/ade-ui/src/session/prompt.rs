use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

use ade_core::{EventId, TraceEvent, enclosed};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, FontWeight, ListAlignment, ListState, Pixels, Role,
    SharedString, TestSupportExt, TextRun, Window, div, list,
};

use super::SessionView;
use super::back;
use super::items::{body_of, hour};
use super::reader::to_the_end;
use super::sheet::rule;
use super::shelf::enclosed_files;
use crate::fill;
use crate::ids;
use crate::theme::layout;
use crate::tokens::{Type, face, inner_ring, radius, sheet, size, space};
use crate::widgets::{ROW_GROUP, inline_icon};

const ROW_CHARS: usize = 72;
const FOLDS_OVER: usize = 14;
const FOLDED_ROWS: usize = 11;
const PAGED_OVER: usize = 60;
const PAGE_SHARE: f32 = 0.5;
const CHAPTER_CHARS: usize = 180;
const MOST_LINES: f32 = 4.;
const LEAST_OF_THE_LAST: f32 = 0.4;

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

fn written(text: &str) -> impl Iterator<Item = &str> {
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

fn paragraphs(lines: impl IntoIterator<Item = SharedString>) -> Div {
    v_flex()
        .w_full()
        .gap(space::S1)
        .children(lines.into_iter().map(|line| div().w_full().child(line)))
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
            list(list_state.clone(), move |at, _, _| {
                div()
                    .w_full()
                    .pb(space::S1)
                    .children(lines.get(at).cloned())
                    .into_any_element()
            })
            .size_full(),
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
    let files = view.enclosed_in(event, cx);
    let long = folds(text);
    let open = long && view.is_expanded(key);
    let paste = view.pastes.get(&key).filter(|_| open);
    let said = match paste {
        Some(paste) => page(key, paste, window),
        None if long && !open => {
            paragraphs(beginning(text).into_iter().map(SharedString::from)).into_any_element()
        }
        None => paragraphs(written(text).map(|line| SharedString::from(line.to_owned())))
            .into_any_element(),
    };
    let chapter = opens_a_chapter(text);
    let at = hour(event, size::CHAPTER_LINE.px(), face::CHAPTER.px(), cx);
    let at = back::sign(view, event, at, window, cx);
    let column = view.sheet().measure(view.room.get());
    let narrower = chapter
        .then(|| written(text).next())
        .flatten()
        .and_then(|line| measure_of(line, column, window));
    view.sheet()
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
                .child(rule(cx.theme().input))
                .when(!text.is_empty(), |row| {
                    row.child(div().w_full().when_some(narrower, Div::max_w).child(said))
                })
                .when(long, |said| {
                    let keys = (view.rings(key, window), view.sighted(key));
                    said.child(more(key, ix, open, text, paste, keys, cx))
                })
                .when(!long, |said| said.children(view.sighted(key)))
                .when(!files.is_empty(), |row| {
                    let files = enclosed_files(view, key, &files, window, cx);
                    row.child(
                        div()
                            .w_full()
                            .when(!text.is_empty(), |files| files.pt(space::S2))
                            .child(files),
                    )
                })
                .test_support(),
        )
        .group(ROW_GROUP)
        .into_any_element()
}

fn balanced(whole: Pixels, column: Pixels) -> Option<Pixels> {
    let lines = (whole / column).ceil();
    let last = whole / column - (lines - 1.);
    if !(2. ..=MOST_LINES).contains(&lines) || last > LEAST_OF_THE_LAST {
        return None;
    }
    Some(((whole + sheet::LONG_WORD * (lines - 1.)) / lines).min(column))
}

fn measure_of(text: &str, column: Pixels, window: &Window) -> Option<Pixels> {
    let mut face = window.text_style().font();
    face.weight = FontWeight::MEDIUM;
    let run = TextRun {
        len: text.len(),
        font: face,
        color: window.text_style().color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let text = SharedString::from(text.to_owned());
    let line = window
        .text_system()
        .shape_line(text, face::CHAPTER.px(), &[run], None);
    balanced(line.width, column)
}

pub(super) fn opens_a_chapter(text: &str) -> bool {
    written(text).count() == 1 && text.chars().take(CHAPTER_CHARS + 1).count() <= CHAPTER_CHARS
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::*;

    #[test]
    fn a_last_line_of_one_word_is_shared_out() {
        let column = px(580.);
        assert_eq!(balanced(px(400.), column), None, "one line stays as it is");
        assert_eq!(balanced(px(1_000.), column), None, "the last line is long");
        let two = balanced(px(660.), column).unwrap();
        assert!(two < px(400.) && two * 2. > px(660.), "{two:?}");
        assert_eq!(
            balanced(px(8_000.), column),
            None,
            "a long text is no chapter"
        );
    }

    #[test]
    fn a_prompt_folds_by_what_it_takes_on_the_screen() {
        assert!(!folds(&"a line\n".repeat(FOLDS_OVER)));
        assert!(folds(&"a line\n".repeat(FOLDS_OVER + 1)));
        assert!(!folds(&"\n\n".repeat(100)), "empty lines are not drawn");
        assert!(folds(&"word ".repeat(400)), "one line can be long");
    }

    #[test]
    fn a_short_prompt_is_set_as_a_heading_and_a_long_one_as_text() {
        assert!(opens_a_chapter("Add Face ID to the sign-in screen"));
        assert!(!opens_a_chapter("one\ntwo"));
        assert!(!opens_a_chapter(&"слово ".repeat(60)));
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
