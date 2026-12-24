use std::rc::Rc;
use std::time::Instant;

use ade_core::{EventId, SessionId};
use gpui_kit::Pixels;

use super::Entry;
use super::wants::Wants;
use crate::motion::opened;
use crate::session::cards::Rest;
use crate::tokens::motion::{OPENS, TURN};

#[derive(Clone, Copy)]
pub(super) struct Sent {
    pub(super) card: EventId,
    pub(super) index: usize,
    pub(super) at: Instant,
}

#[derive(Default)]
pub(super) struct Held {
    pub(super) chosen: Option<SessionId>,
    pub(super) sent: Option<Sent>,
    pub(super) since: Option<Instant>,
    last: Option<(Entry, Wants)>,
    shown: Option<SessionId>,
    height: Option<Pixels>,
    from: Pixels,
    guard: Option<(EventId, Rc<Rest>)>,
}

impl Held {
    pub(super) fn show(&mut self, asked: Option<(Entry, Wants)>, at: Instant) {
        let shown = asked.as_ref().map(|(entry, _)| entry.session.id);
        self.last = asked;
        if self.shown == shown {
            return;
        }
        if self.shown.is_some() || self.since.is_some() {
            self.since = Some(at);
            self.from = self.height.unwrap_or_default();
        }
        self.shown = shown;
        if shown.is_none() {
            self.height = Some(Pixels::ZERO);
        }
    }

    pub(super) fn just_answered(&self, at: Instant) -> Option<(Entry, Wants)> {
        let sent = self.sent?;
        let is_fresh = at.saturating_duration_since(sent.at) < TURN;
        let last = self.last.as_ref().filter(|_| is_fresh);
        let answered = |(_, wants): &&(Entry, Wants)| {
            let choice = wants.choice.as_ref();
            choice.is_some_and(|choice| choice.card == sent.card)
        };
        last.filter(answered).cloned()
    }

    pub(super) fn measured(&mut self, height: Pixels) -> bool {
        let is_new = self.shown.is_some() && self.height != Some(height);
        if is_new {
            self.height = Some(height);
        }
        is_new && self.since.is_some()
    }

    pub(super) fn rest(&mut self, card: EventId) -> Rc<Rest> {
        if let Some((known, rest)) = &self.guard
            && *known == card
        {
            return Rc::clone(rest);
        }
        let rest = Rc::default();
        self.guard = Some((card, Rc::clone(&rest)));
        rest
    }

    pub(super) fn room(&self, at: Instant) -> Option<Pixels> {
        let passed = at.saturating_duration_since(self.since?);
        let to = self.height?;
        (passed < OPENS).then(|| self.from + (to - self.from) * opened(passed))
    }
}
