use std::rc::Rc;
use std::time::Instant;

use ade_core::{EventId, SessionId};
use gpui_kit::{App, FocusHandle, Pixels};

use super::Entry;
use super::wants::{Choice, Wants};
use crate::motion::opened;
use crate::session::cards::Rest;
use crate::tokens::motion::{OPENS, REST, TURN};

#[derive(Clone, Copy)]
pub(super) struct Sent {
    pub(super) card: EventId,
    pub(super) index: usize,
    pub(super) at: Instant,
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
    shown: Option<SessionId>,
    height: Option<Pixels>,
    from: Pixels,
    guard: Guard,
    follows: Option<SessionId>,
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

    pub(super) fn show(&mut self, asked: Option<(Entry, Wants)>, grows: Pixels, at: Instant) {
        let shown = asked.as_ref().map(|(entry, _)| entry.session.id);
        self.last = asked;
        if self.shown == shown {
            return;
        }
        let drawn = self.room(at).or(self.height);
        let stood = drawn.filter(|_| self.shown.is_some());
        self.since = Some(at);
        self.from = match (stood, shown) {
            (Some(height), Some(_)) => height,
            (Some(height), None) => height - grows,
            (None, _) => self.room(at).unwrap_or_default() + grows,
        };
        self.shown = shown;
        if shown.is_none() {
            self.height = Some(Pixels::ZERO);
        }
    }

    pub(super) fn begins_with(&mut self, asked: Option<(Entry, Wants)>) {
        self.shown = asked.as_ref().map(|(entry, _)| entry.session.id);
        self.last = asked;
    }

    pub(super) fn is_spent(&self, at: Instant) -> bool {
        let passed = self.sent.map(|sent| at.saturating_duration_since(sent.at));
        passed.is_some_and(|passed| passed < REST)
    }

    pub(super) fn just_answered(&self, at: Instant) -> Option<(Entry, Wants)> {
        let sent = self.sent?;
        let is_fresh = at.saturating_duration_since(sent.at) < TURN;
        let last = self.last.as_ref().filter(|_| is_fresh);
        let answered = |(_, wants): &&(Entry, Wants)| wants.card() == Some(sent.card);
        last.filter(answered).cloned()
    }

    pub(super) fn asks(&self) -> Option<(SessionId, Choice)> {
        let (entry, wants) = self.last.as_ref()?;
        Some((entry.session.id, wants.choice.clone()?))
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
