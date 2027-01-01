use std::sync::Arc;

use ade_core::week::{Asked, WeekAsk};
use ade_core::{Store, time};
use ade_words as say;
use chrono::{DateTime, Local, Utc};
use gpui_kit::component::button::Button;
use gpui_kit::component::input::TextareaState;
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Entity, Focusable as _, Global, Task, TestSupportExt, Window, div,
};

use super::kept;
use crate::cockpit::{Cockpit, HomeKey};
use crate::folio::lines;
use crate::look::Material;
use crate::tokens::{Type, island, space};
use crate::words::Words as _;
use crate::{ids, prefs, surface};

const FEWEST_LINES: usize = 2;
const MOST_LINES: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Known {
    Not,
    Asking,
    NotKept,
    Kept(Asked),
}

struct Question {
    of: Option<Arc<Store>>,
    known: Known,
    words: Entity<TextareaState>,
    has_words: bool,
    _asking: Task<()>,
    _keeping: Task<()>,
}

struct Shared(Entity<Question>);

impl Global for Shared {}

fn shared(window: &mut Window, cx: &mut App) -> Entity<Question> {
    if let Some(shared) = cx.try_global::<Shared>() {
        return shared.0.clone();
    }
    let question = cx.new(|cx| Question::new(window, cx));
    cx.set_global(Shared(question.clone()));
    question
}

pub(crate) fn takes_the_keys(window: &Window, cx: &App) -> bool {
    let shared = cx.try_global::<Shared>();
    let written = shared.map(|shared| shared.0.read(cx).words.focus_handle(cx));
    written.is_some_and(|written| written.is_focused(window))
}

fn somebody_works_or_waits(cockpit: &Cockpit) -> bool {
    let state = cockpit.state();
    let mut sessions = state.sessions().iter();
    sessions.any(|session| {
        let section = state.section_of(session);
        matches!(section, HomeKey::Working | HomeKey::NeedsYou)
    })
}

impl Question {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let words = cx.new(|cx| TextareaState::new(window, cx).auto_grow(FEWEST_LINES, MOST_LINES));
        cx.observe(&words, Self::sees_the_words).detach();
        Self {
            of: None,
            known: Known::Not,
            words,
            has_words: false,
            _asking: Task::ready(()),
            _keeping: Task::ready(()),
        }
    }

    fn sees_the_words(&mut self, words: Entity<TextareaState>, cx: &mut Context<Self>) {
        let has_words = !words.read(cx).value().trim().is_empty();
        if std::mem::replace(&mut self.has_words, has_words) != has_words {
            cx.refresh_windows();
        }
    }

    fn learns(&mut self, cockpit: &Entity<Cockpit>, cx: &mut Context<Self>) {
        let (store, pen) = {
            let cockpit = cockpit.read(cx);
            (cockpit.store(), cockpit.pen())
        };
        let is_the_same = match (&self.of, &store) {
            (Some(known), Some(store)) => Arc::ptr_eq(known, store),
            (None, None) => true,
            _ => false,
        };
        if !is_the_same {
            self.known = Known::Not;
            self.of.clone_from(&store);
        }
        let Some(store) = store.filter(|_| self.known == Known::Not) else {
            return;
        };
        self.known = Known::Asking;
        let began = kept(WeekAsk::Began { at: time::now() }, pen, cx);
        let read = cx.background_spawn(async move {
            if !began.await {
                return None;
            }
            let asked = store.asked_what_was_in_the_way();
            if let Err(error) = &asked {
                tracing::warn!(%error, "when the week was asked about is not known");
            }
            asked.ok()
        });
        self._asking = cx.spawn(async move |this, cx| {
            let asked = read.await;
            this.update(cx, |this, cx| {
                this.known = asked.map_or(Known::NotKept, Known::Kept);
                cx.refresh_windows();
            })
            .ok();
        });
    }

    fn is_written_in(&self, window: &Window, cx: &App) -> bool {
        self.words.focus_handle(cx).is_focused(window)
    }

    fn is_due(&self, cockpit: &Cockpit, window: &Window, cx: &App) -> bool {
        let Known::Kept(asked) = self.known else {
            return false;
        };
        let asks = prefs::read(cx).asks_what_was_in_the_way && prefs::fault(cx).is_none();
        let is_held = self.has_words || self.is_written_in(window, cx);
        let is_the_hour =
            || asked.is_due(time::now(), &Local, false) && !somebody_works_or_waits(cockpit);
        asks && (is_held || is_the_hour())
    }

    fn was_asked_at(
        &mut self,
        at: DateTime<Utc>,
        cockpit: &Entity<Cockpit>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Known::Kept(asked) = &mut self.known {
            asked.last = Some(at);
        }
        self.has_no_words(cockpit, window, cx);
    }

    fn has_no_words(
        &mut self,
        cockpit: &Entity<Cockpit>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_written_in(window, cx) {
            let page = cockpit.read(cx).page_focus().clone();
            window.focus(&page, cx);
        }
        self.words
            .update(cx, |words, cx| words.set_value("", window, cx));
        self.has_words = false;
        window.refresh();
    }

    fn not_now(&mut self, cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut Context<Self>) {
        let now = time::now();
        kept(WeekAsk::PutOff { at: now }, cockpit.read(cx).pen(), cx).detach();
        self.was_asked_at(now, cockpit, window, cx);
    }

    fn never_again(
        &mut self,
        cockpit: &Entity<Cockpit>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        prefs::change(cx, |prefs| prefs.asks_what_was_in_the_way = false);
        self.has_no_words(cockpit, window, cx);
    }

    fn keeps(&mut self, cockpit: &Entity<Cockpit>, window: &mut Window, cx: &mut Context<Self>) {
        let words = self.words.read(cx).value().trim().to_owned();
        if words.is_empty() {
            return;
        }
        let at = time::now();
        let words = words.into();
        let written = kept(WeekAsk::Answered { at, words }, cockpit.read(cx).pen(), cx);
        let cockpit = cockpit.clone();
        self._keeping = cx.spawn_in(window, async move |this, cx| {
            if written.await {
                let asked = this.update_in(cx, |this, window, cx| {
                    this.was_asked_at(at, &cockpit, window, cx);
                });
                asked.ok();
            }
        });
    }
}

pub(crate) fn card(
    cockpit: &Entity<Cockpit>,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let question = shared(window, cx);
    question.update(cx, |question, cx| question.learns(cockpit, cx));
    let (words, has_words) = {
        let question = question.read(cx);
        if !question.is_due(cockpit.read(cx), window, cx) {
            return None;
        }
        (question.words.clone(), question.has_words)
    };
    let (quiet, ink) = (cx.theme().muted_foreground, cx.theme().foreground);
    let (forgets, waits, keeps) = (question.clone(), question.clone(), question);
    let [stops, later, answered] = [(); 3].map(|()| cockpit.clone());
    let never = Button::new(ids::HOME_IN_THE_WAY_NEVER)
        .label(say::week::never_ask())
        .word(quiet, cx)
        .on_click(move |_, window, cx| {
            forgets.update(cx, |question, cx| question.never_again(&stops, window, cx));
        });
    let not_now = Button::new(ids::HOME_IN_THE_WAY_LATER)
        .label(say::week::not_now())
        .word(ink, cx)
        .on_click(move |_, window, cx| {
            waits.update(cx, |question, cx| question.not_now(&later, window, cx));
        });
    let save = Button::new(ids::HOME_IN_THE_WAY_SAVE)
        .label(say::common::save())
        .first(true, !has_words, cx)
        .on_click(move |_, window, cx| {
            keeps.update(cx, |question, cx| question.keeps(&answered, window, cx));
        });
    let asked = say::week::what_was_in_the_way();
    let note = div()
        .flex_1()
        .min_w_0()
        .type_meta()
        .text_color(quiet)
        .child(say::week::stays_here());
    let acts = h_flex()
        .flex_none()
        .gap(space::S1)
        .child(never)
        .child(not_now)
        .child(save);
    let foot = h_flex()
        .w_full()
        .flex_wrap()
        .justify_end()
        .gap_x(space::S3)
        .gap_y(space::S2)
        .child(note)
        .child(acts);
    let within = v_flex()
        .w_full()
        .gap(space::S3)
        .child(div().type_body().child(asked))
        .child(lines(ids::HOME_IN_THE_WAY_WORDS, &words, asked))
        .child(foot);
    let card = surface::island(Material::Card, cx)
        .id(ids::HOME_IN_THE_WAY)
        .w_full()
        .max_w(island::COMMAND)
        .p(island::PAD)
        .child(within)
        .test_support();
    let centred = h_flex().w_full().justify_center().pt(island::GAP);
    Some(centred.child(card).into_any_element())
}
