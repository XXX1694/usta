mod face;
mod lines;
mod model;
mod stop;
mod stream;
mod swap;
mod tab;

use std::path::{Path, PathBuf};

use ade_files::search::{Ask, AskError, InFile, Search};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Context, Entity, FocusHandle, Focusable as _, KeyDownEvent, ScrollStrategy, Subscription,
    Task, UniformListScrollHandle, Window,
};

pub(super) use self::face::hunt;
pub use self::model::{Model, Row};
pub(crate) use self::stop::Stop;
pub(crate) use self::stream::{Quest, stream};
pub(super) use self::tab::{tab, width};
use super::page::{CodePage, known};
use super::spot::{At, Spot};
use crate::cockpit::CenterView;

const MOST_PLACES: usize = 10_000;

pub struct Hunt {
    root: PathBuf,
    words: Entity<InputState>,
    instead: Entity<InputState>,
    only_in: Entity<InputState>,
    except: Entity<InputState>,
    is_case_kept: bool,
    is_whole_word: bool,
    is_an_expression: bool,
    is_narrowed: bool,
    model: Model,
    is_old: bool,
    is_running: bool,
    trouble: Option<AskError>,
    search: Option<Search>,
    stop: Stop,
    focus: FocusHandle,
    scroll: UniformListScrollHandle,
    seeking: Option<Task<()>>,
    _hears: [Subscription; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Switch {
    Case,
    Whole,
    Expression,
    Where,
    Replace,
}

fn globs(field: &Entity<InputState>, cx: &App) -> Vec<String> {
    let told = field.read(cx).value();
    let globs = told.split(',').map(str::trim);
    let globs = globs.filter(|glob| !glob.is_empty());
    globs.map(str::to_owned).collect()
}

impl Hunt {
    pub fn model(&self) -> &Model {
        &self.model
    }

    pub(super) fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.words.focus_handle(cx)
    }

    pub fn is_running(&self) -> bool {
        self.is_running
    }

    fn is_on(&self, switch: Switch) -> bool {
        match switch {
            Switch::Case => self.is_case_kept,
            Switch::Whole => self.is_whole_word,
            Switch::Expression => self.is_an_expression,
            Switch::Where => self.is_narrowed,
            Switch::Replace => self.model.is_replacing(),
        }
    }

    fn ask(&self, cx: &App) -> Ask {
        let of = |field: &Entity<InputState>| match self.is_narrowed {
            true => globs(field, cx),
            false => Vec::new(),
        };
        Ask {
            words: self.words.read(cx).value().to_string(),
            is_case_kept: self.is_case_kept,
            is_whole_word: self.is_whole_word,
            is_an_expression: self.is_an_expression,
            only_in: of(&self.only_in),
            except: of(&self.except),
            with_ignored: false,
        }
    }
}

impl CodePage {
    pub fn hunt(&self) -> Option<&Hunt> {
        self.hunt.as_ref()
    }

    pub fn is_hunting(&self) -> bool {
        self.is_hunting && self.hunt.is_some()
    }

    pub fn hunts(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = self
            .front()
            .and_then(|front| super::find::chosen_words(front, cx));
        let chosen = chosen.map(|(words, _)| words).unwrap_or_default();
        let Some(root) = self.cockpit.read(cx).root_at_hand() else {
            return;
        };
        if self.hunt.as_ref().is_none_or(|hunt| hunt.root != root) {
            self.hunt = Some(Self::begins_to_hunt(root, window, cx));
        }
        self.is_hunting = true;
        if self.cockpit.read(cx).view() != CenterView::Code {
            self.cockpit.update(cx, |cockpit, cx| cockpit.show_code(cx));
        }
        if let Some(hunt) = &self.hunt {
            hunt.words.clone().update(cx, |words, cx| {
                if !chosen.is_empty() {
                    words.set_value(chosen, window, cx);
                }
                words.focus(window, cx);
                let all = 0..words.value().len();
                words.set_selected_range(all, cx);
            });
        }
        self.hunts_again(cx);
        cx.notify();
    }

    fn begins_to_hunt(root: PathBuf, window: &mut Window, cx: &mut Context<Self>) -> Hunt {
        let mut field = || cx.new(|cx| InputState::new(window, cx));
        let (words, instead, only_in, except) = (field(), field(), field(), field());
        let seeks = |page: &mut Self,
                     _: &Entity<InputState>,
                     event: &InputEvent,
                     window: &mut Window,
                     cx: &mut Context<Self>| match event {
            InputEvent::Change => page.hunts_again(cx),
            InputEvent::PressEnter {
                secondary: true, ..
            } => page.goes_on_to_swap(window, cx),
            InputEvent::PressEnter { .. } => page.goes_into_the_list(window, cx),
            InputEvent::Focus | InputEvent::Blur => {}
        };
        let hears = [
            cx.subscribe_in(&words, window, seeks),
            cx.subscribe_in(&only_in, window, seeks),
            cx.subscribe_in(&except, window, seeks),
            cx.subscribe_in(
                &instead,
                window,
                |page, _, event: &InputEvent, window, cx| match event {
                    InputEvent::PressEnter { .. } => page.goes_on_to_swap(window, cx),
                    InputEvent::Change => cx.notify(),
                    InputEvent::Focus | InputEvent::Blur => {}
                },
            ),
        ];
        Hunt {
            root,
            words,
            instead,
            only_in,
            except,
            is_case_kept: false,
            is_whole_word: false,
            is_an_expression: false,
            is_narrowed: false,
            model: Model::default(),
            is_old: false,
            is_running: false,
            trouble: None,
            search: None,
            stop: Stop::default(),
            focus: cx.focus_handle(),
            scroll: UniformListScrollHandle::new(),
            seeking: None,
            _hears: hears,
        }
    }

    pub(super) fn hunts_again(&mut self, cx: &mut Context<Self>) {
        let unsaved = known::unsaved_texts_of(self, cx);
        let Some(hunt) = &mut self.hunt else {
            return;
        };
        let ask = hunt.ask(cx);
        cx.notify();
        hunt.stop = Stop::default();
        hunt.seeking = None;
        hunt.is_running = false;
        (hunt.search, hunt.trouble) = match Search::new(&hunt.root, &ask) {
            Ok(search) => (Some(search), None),
            Err(trouble) => (None, Some(trouble)),
        };
        if hunt.trouble.is_some() {
            return hunt.model.clears();
        }
        (hunt.is_running, hunt.is_old) = (true, true);
        let quest = Quest {
            root: hunt.root.clone(),
            ask,
            unsaved,
        };
        hunt.seeking = Some(stream(quest, &hunt.stop, cx, Self::has_met));
    }

    fn has_met(&mut self, met: Vec<InFile>, is_over: bool, cx: &mut Context<Self>) {
        let Some(hunt) = &mut self.hunt else {
            return;
        };
        hunt.is_running = !is_over;
        if (is_over || !met.is_empty()) && std::mem::take(&mut hunt.is_old) {
            hunt.model.clears();
        }
        if !met.is_empty() {
            hunt.model.takes(met);
        }
        cx.notify();
    }

    pub fn switches_the_hunt(&mut self, switch: Switch, cx: &mut Context<Self>) {
        let Some(hunt) = &mut self.hunt else {
            return;
        };
        let state = match switch {
            Switch::Case => &mut hunt.is_case_kept,
            Switch::Whole => &mut hunt.is_whole_word,
            Switch::Expression => &mut hunt.is_an_expression,
            Switch::Where => &mut hunt.is_narrowed,
            Switch::Replace => {
                let is_replacing = !hunt.model.is_replacing();
                hunt.model.replaces(is_replacing);
                return cx.notify();
            }
        };
        *state = !*state;
        self.hunts_again(cx);
    }

    fn goes_into_the_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(hunt) = &mut self.hunt else {
            return;
        };
        if hunt.model.at().is_none() {
            hunt.model.walks(1);
            hunt.model.walks(1);
        }
        hunt.focus.focus(window, cx);
        cx.notify();
    }

    fn on_a_key_of_the_hunt(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(hunt) = &mut self.hunt else {
            return;
        };
        let is_in_the_list = hunt.focus.is_focused(window);
        let (key, modifiers) = (event.keystroke.key.as_str(), event.keystroke.modifiers);
        let at = hunt.model.at();
        match key {
            "down" if !is_in_the_list => self.goes_into_the_list(window, cx),
            "z" if is_in_the_list && modifiers.platform && !modifiers.shift => {
                if self.reason_of_the_swap().is_some() {
                    self.sweeps_back(window, cx);
                }
            }
            "enter" if is_in_the_list && modifiers.platform => {
                self.goes_on_to_swap(window, cx);
            }
            _ if !is_in_the_list || modifiers.modified() => return,
            "up" | "down" => {
                let by = if key == "up" { -1 } else { 1 };
                match hunt.model.walks(by) {
                    Some(at) => hunt.scroll.scroll_to_item(at, ScrollStrategy::Nearest),
                    None if key == "up" => {
                        let words = hunt.words.clone();
                        words.update(cx, |words, cx| words.focus(window, cx));
                    }
                    None => {}
                }
            }
            "enter" => self.opens_the_row(at.unwrap_or(0), cx),
            "space" => {
                if let Some((row, _)) = at.and_then(|at| hunt.model.row(at)) {
                    hunt.model.ticks(row);
                }
            }
            "escape" => {
                let words = hunt.words.clone();
                words.update(cx, |words, cx| words.focus(window, cx));
            }
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }

    fn opens_the_row(&mut self, at: usize, cx: &mut Context<Self>) {
        let Some(hunt) = &mut self.hunt else {
            return;
        };
        hunt.model.stands_at(at);
        let Some((row, file)) = hunt.model.row(at) else {
            return;
        };
        let hit = match row {
            Row::More(file) => {
                hunt.model.shows_all_of(file);
                return cx.notify();
            }
            Row::File(_) => file.hits.first(),
            Row::Line(_, hit) | Row::New(_, hit) => file.hits.get(hit),
        };
        let spot = hit.map(|hit| Spot {
            line: usize::try_from(hit.line).unwrap_or(usize::MAX),
            at: hit.places.first().cloned().map_or(At::Start, At::Bytes),
        });
        let path = hunt.root.join(&file.path);
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.open_at(path, spot, cx));
    }

    pub fn hunts_no_more(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.hunt = None;
        self.is_hunting = false;
        self.swept = self.swept.take().filter(|swept| !swept.is_of_the_hunt());
        match self.path_in_front().is_some() {
            true => self.takes_the_keyboard(window, cx),
            false => self
                .cockpit
                .update(cx, |cockpit, cx| cockpit.leave_code(cx)),
        }
        cx.notify();
    }

    pub fn shows_the_hunt(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.is_hunting = self.hunt.is_some();
        self.takes_the_keyboard(window, cx);
        cx.notify();
    }

    pub fn path_in_front(&self) -> Option<&Path> {
        match self.is_hunting() {
            true => None,
            false => self.desk().front(),
        }
    }
}
