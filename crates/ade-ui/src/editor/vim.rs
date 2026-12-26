mod face;
mod keys;
mod lights;
mod steps;

use std::collections::HashMap;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ade_files::{Span, Spans};
use ade_lsp::Lead;
use ade_vim::{Ask, Did, Key, Mode, News, Scroll, View, Vim};
use ade_words as say;
use gpui_kit::component::input::{EditorState, Rope, RopeExt as _};
use gpui_kit::{
    App, ClipboardItem, Context, Entity, Focusable as _, KeystrokeEvent, Subscription, Window,
};

pub(super) use self::face::{block, told_mode};
use self::keys::{is_for_a_menu, is_for_the_window, key_of};
use self::lights::Lit;
use self::steps::{Stops, Way};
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
    stops: HashMap<PathBuf, Stops>,
    left: Option<Left>,
    typed_in: Option<PathBuf>,
    read: Option<Copied>,
    own: Option<Spans>,
}

struct Copied {
    path: PathBuf,
    turn: u64,
    text: Arc<str>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Left {
    path: PathBuf,
    chosen: Range<usize>,
    cursor: usize,
    length: usize,
}

impl Pilot {
    fn reads(&mut self, path: &Path, turn: u64, now: &Rope) -> Arc<str> {
        let is_known = |known: &&Copied| {
            known.path == path && known.turn == turn && known.text.len() == now.len()
        };
        if let Some(known) = self.read.as_ref().filter(is_known) {
            return Arc::clone(&known.text);
        }
        let text: Arc<str> = now.to_string().into();
        self.read = Some(Copied {
            path: path.to_owned(),
            turn,
            text: Arc::clone(&text),
        });
        text
    }

    fn stops_in(&mut self, path: &Path) -> &mut Stops {
        self.stops.entry(path.to_owned()).or_default()
    }

    fn is_carried(&mut self, path: &Path, edits: &Spans) {
        let is_own = self.own.take_if(|own| own == edits).is_some();
        if is_own || self.vim.mode() != Mode::Insert {
            return;
        }
        if let Some(left) = self.left.as_mut().filter(|left| left.path == path) {
            left.is_carried(edits);
            self.vim.is_carried(|place| edits.carry(place));
        }
    }
}

impl Left {
    fn is_carried(&mut self, edits: &Spans) {
        let grown = |span: &Span| span.new.len().cast_signed() - span.old.len().cast_signed();
        let grown: isize = edits.iter().map(grown).sum();
        self.length = self.length.saturating_add_signed(grown);
        self.cursor = edits.carry(self.cursor);
        self.chosen = edits.carry(self.chosen.start)..edits.carry(self.chosen.end);
    }

    fn has_only_typed(&self, now: &Self) -> bool {
        let moved = now.cursor.cast_signed() - self.cursor.cast_signed();
        let grown = now.length.cast_signed() - self.length.cast_signed();
        self.path == now.path && now.chosen.is_empty() && moved == grown
    }

    fn is_still(&self, field: &EditorState) -> bool {
        self.chosen == field.selected_range() && self.cursor == field.cursor()
    }
}

fn types(key: Key) -> bool {
    matches!(key, Key::Letter(_) | Key::Enter | Key::Back | Key::Delete)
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
        length: field.text().len(),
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

    pub(in crate::editor) fn hears_what_was_brought(
        &mut self,
        document: &Entity<Document>,
        edits: &Spans,
        cx: &App,
    ) {
        if let Some(pilot) = &mut self.pilot {
            pilot.is_carried(document.read(cx).path(), edits);
        }
    }

    pub(in crate::editor) fn is_pressed_by_the_mouse(&mut self) {
        if let Some(pilot) = &mut self.pilot {
            pilot.typed_in = None;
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
            || self.mending().is_some() && is_for_a_menu(&event.keystroke)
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
        let (path, turn) = (front.read(cx).path().to_owned(), front.read(cx).turn());
        let here = stands(read, &path);
        let before = read.text().clone();
        let (half, indent) = (half_a_page(read), unit_of(read));
        let Some(pilot) = &mut self.pilot else {
            return;
        };
        let text = pilot.reads(&path, turn, &before);
        let typed_in = pilot.typed_in.take();
        let has_typed = pilot.vim.mode() == Mode::Insert
            && (typed_in.is_some_and(|typed_in| typed_in == path)
                || pilot
                    .left
                    .as_ref()
                    .is_some_and(|left| left.has_only_typed(&here)));
        if !has_typed && pilot.left.as_ref() != Some(&here) {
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
        let was_typing = pilot.vim.mode() == Mode::Insert;
        let did = pilot.vim.takes(key, &view);
        if !did.is_taken {
            pilot.left = Some(here);
            pilot.typed_in = types(key).then_some(path);
            return;
        }
        if !was_typing && (did.edit.is_some() || pilot.vim.mode() == Mode::Insert) {
            pilot.stops_in(&path).begins(before);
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
            if let Some(pilot) = &mut self.pilot {
                pilot.own = Some(edits).filter(|edits| !edits.is_empty());
            }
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

    fn does_what_vim_asks(
        &mut self,
        ask: Ask,
        field: &Entity<EditorState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let front = self.path_in_front().map(Path::to_owned);
        match ask {
            Ask::Undo(times) => self.walks_the_steps((Way::Back, times), field, window, cx),
            Ask::Redo(times) => self.walks_the_steps((Way::Again, times), field, window, cx),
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
