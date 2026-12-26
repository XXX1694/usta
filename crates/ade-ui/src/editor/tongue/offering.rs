use std::path::{Path, PathBuf};
use std::time::Duration;

use ade_files::Spans;
use ade_lsp::{LspError, Offers};
use gpui_kit::component::input::{EditorState, Rope, RopeExt as _};
use gpui_kit::{Context, Entity, Focusable as _, Window};

use super::choice::{Chosen, choose};
use super::mending::Mending;
use super::put::{Placed, placed, word_start};
use super::snippet::Snippet;
use crate::editor::document::Document;
use crate::editor::page::CodePage;
use crate::syntax::{Lang, Open, Stands, stands};

const AFTER_A_LETTER: Duration = Duration::from_millis(100);

pub struct Offering {
    of: PathBuf,
    pub(super) start: usize,
    typed: String,
    asked_at: usize,
    pub(super) offers: Offers,
    pub(super) chosen: Vec<Chosen>,
    pub(super) at: usize,
}

struct Word {
    start: usize,
    cursor: usize,
    typed: String,
}

impl Offering {
    pub fn labels(&self) -> Vec<&str> {
        let chosen = self.chosen.iter();
        chosen
            .map(|chosen| self.offers.all[chosen.at].label.as_str())
            .collect()
    }

    pub fn at(&self) -> usize {
        self.at
    }
}

fn word_of(field: &EditorState) -> Word {
    let (text, cursor) = (field.text(), field.cursor());
    let start = word_start(text, cursor);
    Word {
        start,
        cursor,
        typed: text.slice(start..cursor).to_string(),
    }
}

fn is_a_question(text: &Rope, word: &Word) -> bool {
    if let Some(first) = word.typed.chars().next() {
        return !first.is_ascii_digit();
    }
    let row = text.offset_to_point(word.cursor).row;
    let before = text.slice(text.line_start_offset(row)..word.cursor);
    let before = before.to_string();
    (before.ends_with('.') && !before.ends_with("..")) || before.ends_with("::")
}

fn is_in_code(path: &Path, text: &Rope, cursor: usize) -> bool {
    let Some(lang) = Lang::of_path(&path.to_string_lossy()) else {
        return false;
    };
    let row = text.offset_to_point(cursor).row;
    let (line, start) = (
        text.slice_line(row).to_string(),
        text.line_start_offset(row),
    );
    stands(lang, Open::Nothing, &line, cursor - start) == Stands::InCode
}

impl CodePage {
    pub fn offering(&self) -> Option<&Offering> {
        self.offering.as_ref()
    }

    pub(in crate::editor) fn offers_no_more(&mut self, cx: &mut Context<Self>) {
        self.asking_for_offers = None;
        let was_mending = self.mending.take().is_some();
        if self.offering.take().is_some() || was_mending {
            cx.notify();
        }
    }

    pub(in crate::editor) fn offers_after_typing(
        &mut self,
        document: &Entity<Document>,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let read = document.read(cx);
        let is_in_front = self.front() == Some(document);
        let Some(field) = read.field().filter(|_| is_in_front).cloned() else {
            return;
        };
        let state = field.read(cx);
        let has_the_keyboard = field.focus_handle(cx).is_focused(window);
        let (word, is_typed) = (word_of(state), read.has_typed_a_letter());
        let is_open = self
            .offering
            .as_ref()
            .is_some_and(|it| it.start == word.start && it.of == *read.path());
        let goes_on = has_the_keyboard
            && !state.is_composing()
            && (is_typed || is_open)
            && is_a_question(state.text(), &word)
            && is_in_code(read.path(), state.text(), word.cursor);
        if !goes_on {
            return self.offers_no_more(cx);
        }
        if is_open
            && !self
                .offering
                .as_ref()
                .is_some_and(|it| it.offers.is_incomplete)
        {
            self.chooses_again(word, cx);
            if self.offering.is_some() {
                return;
            }
        }
        self.asks_for_offers(document, AFTER_A_LETTER, cx);
    }

    pub fn asks_for_offers_here(&mut self, cx: &mut Context<Self>) {
        if let Some(front) = self.front().cloned() {
            self.asks_for_offers(&front, Duration::ZERO, cx);
        }
    }

    fn asks_for_offers(
        &mut self,
        document: &Entity<Document>,
        pause: Duration,
        cx: &mut Context<Self>,
    ) {
        let path = document.read(cx).path().to_owned();
        let Some(servers) = self.tongues.servers().cloned() else {
            return;
        };
        let Some(field) = document.read(cx).field().cloned() else {
            return;
        };
        self.asking_for_offers = Some(cx.spawn(async move |page, cx| {
            if !pause.is_zero() {
                cx.background_executor().timer(pause).await;
            }
            let cursor = page.read_with(cx, |_, cx| field.read(cx).cursor());
            let Ok(cursor) = cursor else {
                return;
            };
            let told = servers.offers(&path, cursor).await;
            page.update(cx, |page, cx| {
                page.has_offers(path, &field, cursor, told, cx)
            })
            .ok();
        }));
    }

    fn has_offers(
        &mut self,
        of: PathBuf,
        field: &Entity<EditorState>,
        asked_at: usize,
        told: Result<Offers, LspError>,
        cx: &mut Context<Self>,
    ) {
        self.asking_for_offers = None;
        let state = field.read(cx);
        let word = word_of(state);
        let is_the_same = word.start <= asked_at && asked_at <= word.cursor;
        let Some(offers) = told.ok().filter(|_| is_the_same) else {
            return self.offers_no_more(cx);
        };
        let before = self.offering.take().filter(|it| it.start == word.start);
        let before = before.and_then(|it| {
            let chosen = it.chosen.get(it.at)?;
            (it.at > 0).then(|| it.offers.all[chosen.at].label.clone())
        });
        self.offering = Some(Offering {
            of,
            start: word.start,
            typed: String::new(),
            asked_at,
            offers,
            chosen: Vec::new(),
            at: 0,
        });
        self.chooses_again(word, cx);
        if let (Some(before), Some(offering)) = (before, &mut self.offering) {
            let at = offering.labels().iter().position(|label| *label == before);
            offering.at = at.unwrap_or(0);
        }
    }

    fn chooses_again(&mut self, word: Word, cx: &mut Context<Self>) {
        let Some(offering) = &mut self.offering else {
            return;
        };
        offering.chosen = choose(&offering.offers.all, &word.typed);
        offering.at = 0;
        offering.typed = word.typed;
        if offering.chosen.is_empty() {
            self.offering = None;
        }
        cx.notify();
    }

    pub(in crate::editor) fn offering_still_stands(&mut self, cx: &mut Context<Self>) {
        let front = self.front().map(|front| front.read(cx));
        let stands = |mending: &mut Mending| {
            let cursor = front.and_then(|front| Some(front.field()?.read(cx).cursor()));
            let path = front.map(Document::path);
            path.zip(cursor)
                .is_none_or(|(path, cursor)| !mending.stands(path, cursor))
        };
        self.mending.take_if(stands);
        let Some(offering) = &self.offering else {
            return;
        };
        let front = front.filter(|front| front.path() == offering.of);
        let cursor = front.and_then(|front| Some(front.field()?.read(cx).cursor()));
        if cursor != Some(offering.start + offering.typed.len()) {
            self.offering = None;
        }
    }

    pub fn walks_the_offers(&mut self, by: isize, cx: &mut Context<Self>) -> bool {
        if self.walks_the_remedies(by, cx) {
            return true;
        }
        let Some(offering) = &mut self.offering else {
            return false;
        };
        let count = offering.chosen.len().cast_signed();
        let at = (offering.at.cast_signed() + by).rem_euclid(count.max(1));
        offering.at = at.cast_unsigned();
        cx.notify();
        true
    }

    pub fn takes_the_offer(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.asking_for_offers = None;
        if self.takes_the_remedy(window, cx) {
            return true;
        }
        let (Some(offering), Some(front)) = (self.offering.take(), self.front().cloned()) else {
            return false;
        };
        cx.notify();
        let Some(field) = front.read(cx).field().cloned() else {
            return false;
        };
        let Some(chosen) = offering.chosen.get(offering.at) else {
            return false;
        };
        let offer = &offering.offers.all[chosen.at];
        let state = field.read(cx);
        let (text, cursor) = (state.text().clone(), state.cursor());
        let since = cursor.saturating_sub(offering.asked_at);
        let main = match &offer.put.old {
            Some(old) if old.start <= offering.start => {
                old.start..(old.end + since).clamp(cursor, text.len())
            }
            _ => offering.start..cursor,
        };
        let behind = main.end - cursor;
        let others = state.selections().into_iter().map(|(chosen, _)| chosen.end);
        let others = others.filter(|other| *other != cursor).map(|other| {
            let start = other.saturating_sub(cursor - main.start);
            let is_alike = text.slice(start..other) == text.slice(main.start..cursor);
            match is_alike {
                true => start..(other + behind).min(text.len()),
                false => other..other,
            }
        });
        let places: Vec<_> = others.chain([main.clone()]).collect();
        let snippet = match offer.put.is_a_snippet {
            true => Snippet::read(&offer.put.new),
            false => Snippet::plain(&offer.put.new),
        };
        let Some(Placed {
            edits,
            stops,
            cursors,
        }) = placed(&text, &places, &snippet)
        else {
            return false;
        };
        self.brings_along(&front, offer, &text, main.start, cx);
        front.update(cx, |document, cx| {
            document.replaces(&edits, window, cx);
            document.fills_in(stops, cursors, cx);
        });
        true
    }

    fn brings_along(
        &self,
        document: &Entity<Document>,
        offer: &ade_lsp::Offer,
        text: &Rope,
        before: usize,
        cx: &mut Context<Self>,
    ) {
        let path = document.read(cx).path().to_owned();
        let known = offer.put.also.clone();
        let asked = match known.is_empty() {
            true => self
                .tongues
                .servers()
                .map(|servers| servers.brings_along(&path, offer)),
            false => None,
        };
        let (document, above) = (document.downgrade(), text.slice(0..before).to_string());
        cx.spawn(async move |_, cx| {
            let also = match asked {
                Some(asked) => asked.await.unwrap_or_default(),
                None => known,
            };
            let also = also.into_iter().filter(|span| span.old.end <= above.len());
            let Ok(also) = Spans::new(also.collect(), &above) else {
                return;
            };
            document
                .update(cx, |document, cx| document.takes_above(&above, &also, cx))
                .ok();
        })
        .detach();
    }

    pub fn goes_to_the_next_stop(&mut self, by: isize, cx: &mut Context<Self>) -> bool {
        let front = self.front().cloned();
        front.is_some_and(|front| front.update(cx, |document, cx| document.next_stop(by, cx)))
    }

    pub fn leaves_the_stops(&mut self, cx: &mut Context<Self>) -> bool {
        let front = self.front().cloned();
        front.is_some_and(|front| front.update(cx, |document, _| document.forgets_the_stops()))
    }
}
