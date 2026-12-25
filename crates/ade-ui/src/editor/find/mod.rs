mod bar;
mod seek;

use std::ops::Range;
use std::path::{Path, PathBuf};
use std::time::Duration;

use ade_files::search::Ask;
use gpui_kit::component::input::{InputEvent, InputState, RangeDecorationCollection, Rope};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Entity, Subscription, Task, Window};

pub(super) use self::bar::bar;
use super::document::Document;
use super::page::CodePage;

const AFTER_AN_EDIT: Duration = Duration::from_millis(150);

struct Lights {
    others: RangeDecorationCollection,
    here: RangeDecorationCollection,
}

pub struct Finding {
    words: Entity<InputState>,
    instead: Entity<InputState>,
    is_replacing: bool,
    is_case_kept: bool,
    is_whole_word: bool,
    is_an_expression: bool,
    is_broken: bool,
    from: usize,
    of: PathBuf,
    text: Rope,
    places: Vec<Range<usize>>,
    at: Option<usize>,
    lights: Option<Lights>,
    seeking: Option<Task<()>>,
    _hears: [Subscription; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Switch {
    Case,
    Whole,
    Expression,
    Replace,
}

impl Finding {
    pub fn count(&self) -> (usize, usize) {
        let at = self.at.map_or(0, |at| at + 1);
        (at, self.places.len())
    }

    pub fn is_broken(&self) -> bool {
        self.is_broken
    }

    pub fn is_replacing(&self) -> bool {
        self.is_replacing
    }

    pub fn is_on(&self, switch: Switch) -> bool {
        match switch {
            Switch::Case => self.is_case_kept,
            Switch::Whole => self.is_whole_word,
            Switch::Expression => self.is_an_expression,
            Switch::Replace => self.is_replacing,
        }
    }

    fn ask(&self, cx: &App) -> Ask {
        Ask {
            words: self.words.read(cx).value().to_string(),
            is_case_kept: self.is_case_kept,
            is_whole_word: self.is_whole_word,
            is_an_expression: self.is_an_expression,
            ..Ask::default()
        }
    }

    fn place(&self) -> Option<&Range<usize>> {
        self.places.get(self.at?)
    }

    fn forgets_the_lights(&mut self, cx: &mut App) {
        if let Some(Lights { others, here }) = self.lights.take() {
            others.dispose(cx);
            here.dispose(cx);
        }
    }
}

pub(super) fn chosen_words(document: &Entity<Document>, cx: &App) -> Option<(String, usize)> {
    let field = document.read(cx).field()?.read(cx);
    let chosen = field.selected_range();
    let words = field.text().slice(chosen.clone()).to_string();
    let is_one_line = !words.contains('\n');
    Some((
        if is_one_line { words } else { String::new() },
        chosen.start,
    ))
}

impl CodePage {
    pub fn finding(&self) -> Option<&Finding> {
        self.finding.as_ref()
    }

    pub fn finds(&mut self, is_replacing: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(front) = self.front().cloned() else {
            return;
        };
        let Some((chosen, from)) = chosen_words(&front, cx) else {
            return;
        };
        let path = front.read(cx).path().to_owned();
        if self.finding.is_none() {
            self.finding = Some(Self::begins_to_find(&path, window, cx));
        }
        if let Some(finding) = &mut self.finding {
            finding.is_replacing |= is_replacing;
            finding.from = from;
            let words = finding.words.clone();
            words.update(cx, |words, cx| {
                if !chosen.is_empty() {
                    words.set_value(chosen, window, cx);
                }
                words.focus(window, cx);
                let all = 0..words.value().len();
                words.set_selected_range(all, cx);
            });
        }
        self.seeks(Duration::ZERO, true, cx);
        cx.notify();
    }

    fn begins_to_find(path: &Path, window: &mut Window, cx: &mut Context<Self>) -> Finding {
        let words = cx.new(|cx| InputState::new(window, cx));
        let instead = cx.new(|cx| InputState::new(window, cx));
        let hears = [
            cx.subscribe_in(
                &words,
                window,
                |page, _, event: &InputEvent, _, cx| match event {
                    InputEvent::Change => page.seeks(Duration::ZERO, true, cx),
                    InputEvent::PressEnter { shift, .. } => {
                        page.goes_to_a_found_place(if *shift { -1 } else { 1 }, cx);
                    }
                    InputEvent::Focus | InputEvent::Blur => {}
                },
            ),
            cx.subscribe_in(
                &instead,
                window,
                |page, _, event: &InputEvent, window, cx| {
                    if let InputEvent::PressEnter { .. } = event {
                        page.puts_instead(window, cx);
                    }
                },
            ),
        ];
        Finding {
            words,
            instead,
            is_replacing: false,
            is_case_kept: false,
            is_whole_word: false,
            is_an_expression: false,
            is_broken: false,
            from: 0,
            of: path.to_owned(),
            text: Rope::default(),
            places: Vec::new(),
            at: None,
            lights: None,
            seeking: None,
            _hears: hears,
        }
    }

    pub fn switches(&mut self, switch: Switch, cx: &mut Context<Self>) {
        let Some(finding) = &mut self.finding else {
            return;
        };
        let state = match switch {
            Switch::Case => &mut finding.is_case_kept,
            Switch::Whole => &mut finding.is_whole_word,
            Switch::Expression => &mut finding.is_an_expression,
            Switch::Replace => &mut finding.is_replacing,
        };
        *state = !*state;
        if switch != Switch::Replace {
            self.seeks(Duration::ZERO, true, cx);
        }
        cx.notify();
    }

    pub fn finds_no_more(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(mut finding) = self.finding.take() else {
            return;
        };
        finding.forgets_the_lights(cx);
        let here = finding.place().cloned();
        let field = self
            .front()
            .filter(|front| front.read(cx).path() == finding.of)
            .and_then(|front| front.read(cx).field().cloned());
        if let (Some(place), Some(field)) = (here, field) {
            field.update(cx, |field, cx| field.set_selected_range(place, cx));
        }
        self.takes_the_keyboard(window, cx);
        cx.notify();
    }

    pub(super) fn finds_in_what_is_shown(&mut self, cx: &mut Context<Self>) {
        let front = self.front().cloned();
        let (Some(finding), Some(front)) = (&mut self.finding, front) else {
            return;
        };
        let read = front.read(cx);
        let Some(text) = read.field().map(|field| field.read(cx).text().clone()) else {
            return;
        };
        if finding.of != read.path() {
            finding.of = read.path().to_owned();
            finding.from = 0;
            finding.at = None;
            finding.places.clear();
            finding.forgets_the_lights(cx);
            self.seeks(Duration::ZERO, false, cx);
        } else if finding.seeking.is_none() && finding.text != text {
            self.seeks(AFTER_AN_EDIT, false, cx);
        }
    }
}
