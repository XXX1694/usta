mod face;
mod keys;
mod lights;

use std::ops::Range;
use std::path::{Path, PathBuf};

use ade_files::{Span, Spans};
use ade_lsp::Lead;
use ade_vim::{Ask, Did, Key, Mode, News, Scroll, View, Vim};
use ade_words as say;
use gpui_kit::component::input::{EditorState, Redo, RopeExt as _, Undo};
use gpui_kit::{
    App, ClipboardItem, Context, Entity, Focusable as _, KeystrokeEvent, Subscription, Window,
};

pub(super) use self::face::{block, told_mode};
use self::keys::{is_for_the_window, key_of};
use self::lights::Lit;
use super::document::Document;
use super::page::CodePage;
use crate::cockpit::CenterView;
use crate::prefs;
use crate::toasts::{self, Toast};

const A_TAB: &str = "\t";

#[derive(Default)]
pub(in crate::editor) struct Pilot {
    vim: Vim,
    lit: Option<Lit>,
    left: Option<Left>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Left {
    path: PathBuf,
    chosen: Range<usize>,
    cursor: usize,
}

fn told(news: &News) -> String {
    match news {
        News::NotFound(words) => say::code::not_found(words),
        News::NotAPattern(words) => say::vim::not_a_pattern(words),
        News::NotACommand(words) => say::vim::not_a_command(words),
        News::Replaced { places, lines } => {
            say::vim::replaced(*lines, say::code::so_many_places(*places))
        }
    }
}

fn stands(field: &EditorState, path: &Path) -> Left {
    Left {
        path: path.to_owned(),
        chosen: field.selected_range(),
        cursor: field.cursor(),
    }
}

fn half_a_page(field: &EditorState) -> usize {
    let height = field.line_height().map_or(0., f32::from);
    let seen = f32::from(field.input_bounds().size.height);
    match height > 0. {
        true => (seen / height / 2.) as usize,
        false => 0,
    }
}

fn unit_of(field: &EditorState) -> String {
    let tab = field.indent_tab_size();
    match tab.hard_tabs {
        true => A_TAB.to_owned(),
        false => " ".repeat(tab.tab_size),
    }
}

fn scrolls(field: &Entity<EditorState>, to: Scroll, cx: &mut App) {
    field.update(cx, |field, cx| {
        let Some(height) = field
            .line_height()
            .map(|height| f64::from(f32::from(height)))
        else {
            return;
        };
        let line = field.text().offset_to_point(field.cursor()).row;
        let row = field.display_map().buffer_line_to_display_row(line) as f64;
        let seen = f64::from(f32::from(field.input_bounds().size.height));
        let above = match to {
            Scroll::Top => 0.,
            Scroll::Middle => (seen - height) / 2.,
            Scroll::Bottom => seen - height,
        };
        field.set_scroll_y_f64((above - row * height).min(0.), cx);
    });
}

pub(super) fn hears_first(cx: &mut Context<CodePage>) -> Subscription {
    let page = cx.weak_entity();
    cx.intercept_keystrokes(move |event, window, cx| {
        page.update(cx, |page, cx| page.catches_a_key(event, window, cx))
            .ok();
    })
}

impl CodePage {
    pub(in crate::editor) fn follows_the_choice_of_vim(&mut self, cx: &mut Context<Self>) {
        let is_wanted = prefs::current(cx).vim_keys;
        if is_wanted != self.pilot.is_some() {
            let before = std::mem::replace(&mut self.pilot, is_wanted.then(Pilot::default));
            if let Some(lit) = before.and_then(|pilot| pilot.lit) {
                lit.goes_out(cx);
            }
            cx.notify();
        }
    }

    pub fn mode_of_vim(&self) -> Option<(Mode, String)> {
        let vim = &self.pilot.as_ref()?.vim;
        Some((vim.mode(), vim.typed()))
    }

    pub(in crate::editor) fn catches_a_key(
        &mut self,
        event: &KeystrokeEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.follows_the_choice_of_vim(cx);
        if self.pilot.is_none()
            || self.cockpit.read(cx).view() != CenterView::Code
            || is_for_the_window(&event.keystroke, cx)
        {
            return;
        }
        let Some(front) = self.front().cloned() else {
            return;
        };
        let Some(field) = front.read(cx).field().cloned() else {
            return;
        };
        let read = field.read(cx);
        if !read.focus_handle(cx).is_focused(window) || read.is_composing() {
            return;
        }
        let path = front.read(cx).path().to_owned();
        let here = stands(read, &path);
        let text = read.text().to_string();
        let (half, indent) = (half_a_page(read), unit_of(read));
        let Some(pilot) = &mut self.pilot else {
            return;
        };
        if pilot.left.as_ref() != Some(&here) {
            pilot.vim.is_moved(here.chosen.clone(), here.cursor);
        }
        let Some(key) = key_of(&event.keystroke, pilot.vim.wants_a_letter()) else {
            return;
        };
        if key == Key::Esc && pilot.vim.is_at_rest() {
            return;
        }
        let clipboard = pilot
            .vim
            .wants_the_clipboard()
            .then(|| cx.read_from_clipboard());
        let clipboard = clipboard.flatten().and_then(|item| item.text());
        let view = View {
            text: &text,
            cursor: here.cursor,
            half_a_page: half,
            indent: &indent,
            clipboard: clipboard.as_deref(),
        };
        let did = pilot.vim.takes(key, &view);
        if !did.is_taken {
            pilot.left = None;
            return;
        }
        cx.stop_propagation();
        self.lets_the_agent_go(cx);
        self.offers_no_more(cx);
        self.lands(&front, &field, (did, &text), window, cx);
        self.lights_what_vim_found(&field, cx);
        let left = stands(field.read(cx), &path);
        if let Some(pilot) = &mut self.pilot {
            pilot.left = Some(left);
        }
        cx.notify();
    }

    fn lands(
        &mut self,
        document: &Entity<Document>,
        field: &Entity<EditorState>,
        (did, text): (Did, &str),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if document.read(cx).is_only_read() && did.edit.is_some() {
            return;
        }
        if let Some((old, new)) = did.edit
            && let Ok(edits) = Spans::new(vec![Span { old, new }], text)
        {
            document.update(cx, |document, cx| document.replaces(&edits, window, cx));
        }
        let (cursor, chosen) = (did.cursor, did.selection);
        let is_back = chosen.as_ref().is_some_and(|chosen| chosen.start == cursor);
        let chosen = chosen.unwrap_or(cursor..cursor);
        field.update(cx, |field, cx| {
            field.set_selected_range_with_direction(chosen, is_back, cx);
        });
        document.update(cx, |document, cx| {
            document.shows_a_place(&(cursor..cursor), cx);
        });
        for ask in did.asks {
            self.does_what_vim_asks(ask, field, window, cx);
        }
    }

    fn stands_where_it_was_undone(
        &self,
        field: &Entity<EditorState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (page, field) = (cx.weak_entity(), field.clone());
        window.defer(cx, move |_, cx| {
            field.update(cx, |field, cx| {
                let start = field.selected_range().start;
                field.set_selected_range(start..start, cx);
            });
            page.update(cx, |page, cx| {
                let path = page.path_in_front().map(Path::to_owned);
                if let (Some(pilot), Some(path)) = (&mut page.pilot, path) {
                    pilot.left = Some(stands(field.read(cx), &path));
                    let start = field.read(cx).cursor();
                    pilot.vim.is_moved(start..start, start);
                }
            })
            .ok();
        });
    }

    fn does_what_vim_asks(
        &mut self,
        ask: Ask,
        field: &Entity<EditorState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let front = self.path_in_front().map(Path::to_owned);
        match ask {
            Ask::Undo(times) => {
                for _ in 0..times {
                    window.dispatch_action(Box::new(Undo), cx);
                }
                self.stands_where_it_was_undone(field, window, cx);
            }
            Ask::Redo(times) => {
                for _ in 0..times {
                    window.dispatch_action(Box::new(Redo), cx);
                }
                self.stands_where_it_was_undone(field, window, cx);
            }
            Ask::Save => self.save_by_key(window, cx),
            Ask::SaveAll => self.saves_everything(window, cx),
            Ask::Close => self.close_the_front(window, cx),
            Ask::CloseAnyway => {
                if let Some(front) = front {
                    self.throws_away(&front, window, cx);
                }
            }
            Ask::SaveAndClose => {
                if let Some(front) = front {
                    self.saves_and_closes(&front, window, cx);
                }
            }
            Ask::Scroll(to) => scrolls(field, to, cx),
            Ask::Definition => self.leads(Lead::Definition, window, cx),
            Ask::GoBack => self.walks_the_trail(true, window, cx),
            Ask::GoAhead => self.walks_the_trail(false, window, cx),
            Ask::Copy(text) => cx.write_to_clipboard(ClipboardItem::new_string(text)),
            Ask::Tell(news) => toasts::push(Toast::info(told(&news)), window, cx),
        }
    }
}
