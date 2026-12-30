use std::rc::Rc;
use std::time::{Duration, Instant};

use ade_core::{EventId, SessionId};
use gpui_kit::{App, Context, FocusHandle, Pixels, Task};

use super::Entry;
use super::wants::{Choice, Wants};
use crate::motion::opened;
use crate::session::cards::Rest;
use crate::tokens::motion::{OPENS, REPEAT, REST};
use crate::tokens::waits::ANSWER_ON_HOME_STANDS;

#[derive(Clone, Copy)]
pub(super) struct Sent {
    pub(super) card: EventId,
    pub(super) index: usize,
    pub(super) at: Instant,
}

#[derive(Clone)]
pub(super) struct Folding {
    pub(super) entry: Entry,
    pub(super) wants: Wants,
    pub(super) answer: Option<usize>,
    pub(super) since: Instant,
    pub(super) height: Pixels,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Turn {
    Opens,
    Swaps,
    TakesOver(Pixels),
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Arrival {
    pub(super) head_stands: bool,
    pub(super) words_wait: bool,
}

#[derive(Default)]
struct Guard {
    card: Option<EventId>,
    rest: Rc<Rest>,
    options: Vec<FocusHandle>,
}

#[derive(Default)]
pub(super) struct Held {
    pub(super) chosen: Option<SessionId>,
    pub(super) sent: Option<Sent>,
    pub(super) since: Option<Instant>,
    pub(super) is_in_sight: bool,
    last: Option<(Entry, Wants)>,
    shown: Option<(SessionId, Option<EventId>)>,
    height: Option<Pixels>,
    from: Pixels,
    arrival: Arrival,
    folding: Option<Folding>,
    guard: Guard,
    follows: Option<SessionId>,
    wakes: Option<Task<()>>,
}

fn place_of(asked: Option<&(Entry, Wants)>) -> Option<(SessionId, Option<EventId>)> {
    asked.map(|(entry, wants)| (entry.session.id, wants.card()))
}

impl Held {
    pub(super) fn asks_again(&mut self, card: EventId) {
        self.sent.take_if(|sent| sent.card == card);
    }

    pub(super) fn goes_on_from(&mut self, answered: SessionId) {
        self.follows = Some(answered);
    }

    pub(super) fn goes_on_to(
        &mut self,
        asked: Option<SessionId>,
    ) -> Option<(SessionId, SessionId)> {
        let from = self.follows?;
        if asked == Some(from) {
            return None;
        }
        self.follows = None;
        asked.map(|to| (from, to))
    }

    pub(super) fn answers(&mut self, sent: Sent, cx: &mut Context<Self>) {
        self.sent = Some(sent);
        let over = cx.background_executor().timer(ANSWER_ON_HOME_STANDS);
        self.wakes = Some(cx.spawn(async move |held, cx| {
            over.await;
            let _ = held.update(cx, |_, cx| cx.notify());
        }));
    }

    pub(super) fn is_over(
        &self,
        next: Option<SessionId>,
        waits: impl Fn(SessionId) -> bool,
    ) -> bool {
        let shown = self.shown.map(|(session, _)| session);
        shown.is_some_and(|shown| Some(shown) != next && !waits(shown))
    }

    fn folds(&self, last: Option<(Entry, Wants)>, from: Pixels, at: Instant) -> Option<Folding> {
        let (entry, wants) = last?;
        let sent = self.sent.filter(|sent| wants.card() == Some(sent.card));
        Some(Folding {
            answer: sent.map(|sent| sent.index),
            entry,
            wants,
            since: at,
            height: from,
        })
    }

    pub(super) fn show(
        &mut self,
        asked: Option<(Entry, Wants)>,
        turn: Turn,
        grows: Pixels,
        at: Instant,
    ) {
        let shown = place_of(asked.as_ref());
        let last = std::mem::replace(&mut self.last, asked);
        if self.shown == shown {
            return;
        }
        let drawn = self.room(at).or(self.height);
        let stood = drawn.filter(|_| self.shown.is_some());
        let goes_on = self.shown.zip(shown);
        let goes_on = goes_on.is_some_and(|(was, is)| was.0 == is.0);
        let turn = match goes_on {
            true => Turn::Swaps,
            false => turn,
        };
        self.from = match (turn, stood) {
            (_, None) => grows,
            (Turn::Swaps, Some(height)) => height,
            (Turn::TakesOver(room), _) => room,
            (Turn::Opens, _) => Pixels::ZERO,
        };
        if let Some(height) = stood.filter(|_| turn != Turn::Swaps || shown.is_none()) {
            let from = match shown {
                Some(_) => height,
                None => height - grows,
            };
            self.folding = self.folds(last, from, at);
        }
        self.arrival = Arrival {
            head_stands: goes_on || matches!(turn, Turn::TakesOver(_)),
            words_wait: stood.is_none() || turn != Turn::Swaps,
        };
        self.since = shown.map(|_| at);
        self.shown = shown;
        self.height = self.height.filter(|_| shown.is_some());
    }

    pub(super) fn arrival(&self) -> Arrival {
        self.arrival
    }

    pub(super) fn folding(&mut self, at: Instant) -> Option<Folding> {
        let is_over = |it: &mut Folding| at.saturating_duration_since(it.since) >= OPENS;
        self.folding.take_if(is_over);
        self.folding.clone()
    }

    pub(super) fn begins_with(&mut self, asked: Option<(Entry, Wants)>) {
        self.shown = place_of(asked.as_ref());
        self.last = asked;
    }

    pub(super) fn is_spent(&self, at: Instant) -> bool {
        let passed = self.sent.map(|sent| at.saturating_duration_since(sent.at));
        passed.is_some_and(|passed| passed < REST)
    }

    pub(super) fn just_answered(&self, at: Instant) -> Option<(Entry, Wants)> {
        self.answered_within(ANSWER_ON_HOME_STANDS, at)
    }

    pub(super) fn answered_already(
        &self,
        (asked, wants): &(Entry, Wants),
        at: Instant,
    ) -> Option<(Entry, Wants)> {
        let answered = self.answered_within(REPEAT, at)?;
        let is_the_same = answered.0.session.id == asked.session.id;
        (is_the_same && wants.card().is_none()).then_some(answered)
    }

    fn answered_within(&self, length: Duration, at: Instant) -> Option<(Entry, Wants)> {
        let sent = self.sent?;
        let is_fresh = at.saturating_duration_since(sent.at) < length;
        let last = self.last.as_ref().filter(|_| is_fresh);
        let answered = |(_, wants): &&(Entry, Wants)| wants.card() == Some(sent.card);
        last.filter(answered).cloned()
    }

    pub(super) fn asks(&self) -> Option<(SessionId, Choice)> {
        let (entry, wants) = self.last.as_ref()?;
        Some((entry.session.id, wants.choice.clone()?))
    }

    pub(super) fn stood(&self) -> Pixels {
        self.height.unwrap_or(Pixels::ZERO)
    }

    pub(super) fn measured(&mut self, height: Pixels) -> bool {
        let is_new = self.shown.is_some() && self.height != Some(height);
        if is_new {
            self.height = Some(height);
        }
        is_new && self.since.is_some()
    }

    fn guard(&mut self, card: EventId) -> &mut Guard {
        if self.guard.card != Some(card) {
            self.guard = Guard {
                card: Some(card),
                ..Guard::default()
            };
        }
        &mut self.guard
    }

    pub(super) fn rest(&mut self, card: EventId) -> Rc<Rest> {
        Rc::clone(&self.guard(card).rest)
    }

    pub(super) fn options(&mut self, card: EventId, count: usize, cx: &App) -> Vec<FocusHandle> {
        let options = &mut self.guard(card).options;
        options.resize_with(count, || cx.focus_handle().tab_stop(true));
        options.clone()
    }

    pub(super) fn focuses(&self) -> &[FocusHandle] {
        let choice = self
            .last
            .as_ref()
            .and_then(|(_, wants)| wants.choice.as_ref());
        let asked = choice.map(|choice| choice.card);
        let is_answered = asked.is_some() && self.sent.map(|sent| sent.card) == asked;
        match asked == self.guard.card && !is_answered {
            true => &self.guard.options,
            false => &[],
        }
    }

    pub(super) fn room(&self, at: Instant) -> Option<Pixels> {
        let passed = at.saturating_duration_since(self.since?);
        let to = self.height?;
        (passed < OPENS).then(|| self.from + (to - self.from) * opened(passed))
    }
}
