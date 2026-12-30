use ade_core::{Beside, SessionId};
use gpui_kit::{Context, Pixels};

use super::frame::Lead;
use super::{CenterView, Cockpit};
use crate::theme::layout;
use crate::tokens::beside::EVEN;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Half {
    #[default]
    Left,
    Right,
}

impl Half {
    pub fn other(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

#[derive(Debug)]
pub(super) struct Pair {
    beside: Option<SessionId>,
    front: Half,
    share: f32,
    before: Option<SessionId>,
    kept: Option<Beside>,
}

impl Default for Pair {
    fn default() -> Self {
        Self {
            beside: None,
            front: Half::Left,
            share: EVEN,
            before: None,
            kept: None,
        }
    }
}

impl Cockpit {
    pub fn front_half(&self) -> Half {
        self.pair.front
    }

    pub fn beside(&self) -> Option<SessionId> {
        let is_known = |id: &SessionId| self.state.session(*id).is_some();
        self.pair.beside.filter(is_known)
    }

    pub fn beside_shown(&self) -> Option<SessionId> {
        self.beside().filter(|_| self.fit().beside)
    }

    pub fn is_in_sight(&self, id: SessionId) -> bool {
        self.shown_session() == Some(id) || self.beside_shown() == Some(id)
    }

    pub(super) fn in_columns(&self) -> impl Iterator<Item = SessionId> + use<> {
        self.selected.into_iter().chain(self.pair.beside)
    }

    pub(crate) fn has_a_column(&self, id: SessionId) -> bool {
        self.in_columns().any(|known| known == id)
    }

    pub fn halves(&self, room: Pixels) -> (Pixels, Pixels) {
        let least = layout::CENTER_MIN.px().min(room / 2.);
        let left = (room * self.pair.share).round();
        let left = left.max(least).min(room - least);
        (left, room - left)
    }

    pub fn size_the_left(&mut self, left: Pixels, room: Pixels, cx: &mut Context<Self>) {
        let least = layout::CENTER_MIN.px().min(room / 2.);
        let share = left.max(least).min(room - least) / room;
        if self.pair.share != share {
            self.pair.share = share;
            cx.notify();
        }
    }

    pub fn share_evenly(&mut self, cx: &mut Context<Self>) {
        self.pair.share = EVEN;
        cx.notify();
    }

    pub fn open_beside(&mut self, id: SessionId, cx: &mut Context<Self>) {
        self.hold(id, cx);
        if self.state.session(id).is_none() || self.selected == Some(id) {
            return;
        }
        if self.selected_session().is_none() {
            return self.open_session(id, cx);
        }
        if self.pair.beside.is_none() {
            self.pair.front = Half::Left;
        }
        self.pair.kept = None;
        self.pair.beside = Some(id);
        self.shows_both(cx);
    }

    fn shows_both(&mut self, cx: &mut Context<Self>) {
        self.frame.lead = Lead::Beside;
        self.terminal_maximized = false;
        self.turn_from_commit();
        self.view = CenterView::Session;
        for id in self.in_columns() {
            self.load_history(id, cx);
            self.sees(&[id], cx);
        }
        self.follow_git(&[], cx);
        cx.notify();
    }

    pub fn open_the_last_beside(&mut self, cx: &mut Context<Self>) {
        if self.beside().is_some() {
            return self.shows_both(cx);
        }
        let selected = self.selected;
        let is_another = |id: &SessionId| Some(*id) != selected;
        let before = self.pair.before.filter(is_another);
        let before = before.filter(|id| self.state.session(*id).is_some());
        let last = before.or_else(|| self.listed_sessions().into_iter().find(is_another));
        if let Some(last) = last {
            self.open_beside(last, cx);
        }
    }

    pub fn turn_to(&mut self, half: Half, cx: &mut Context<Self>) {
        let beside = self.beside_shown().filter(|_| half != self.pair.front);
        if let Some(beside) = beside {
            self.open_session(beside, cx);
        }
    }

    pub(super) fn turns_to(&mut self, id: SessionId) -> bool {
        self.recalls_the_pair(id);
        let before = self.selected.replace(id);
        if before == Some(id) {
            return false;
        }
        if self.pair.beside == Some(id) {
            self.pair.beside = before;
            self.pair.front = self.pair.front.other();
        }
        self.pair.before = before;
        true
    }

    fn recalls_the_pair(&mut self, id: SessionId) {
        let Some(kept) = self.pair.kept.take() else {
            return;
        };
        let is_the_other = kept.other == id;
        let beside = match is_the_other {
            true => kept.session,
            false => kept.other,
        };
        let known = self.state.session(beside);
        if beside == id || known.is_none_or(|session| session.archived) {
            return;
        }
        self.pair.beside = Some(beside);
        self.pair.front = match kept.is_right != is_the_other {
            true => Half::Right,
            false => Half::Left,
        };
        self.frame.lead = Lead::Beside;
    }

    pub fn close_column(&mut self, half: Half, cx: &mut Context<Self>) {
        let closed = match half == self.pair.front {
            true => self.selected.filter(|_| self.beside().is_some()),
            false => self.pair.beside,
        };
        if closed.is_some_and(|id| self.leaves_its_column(id)) {
            self.pair.before = closed;
            if let Some(stays) = self.shown_session() {
                self.open_session(stays, cx);
            }
            cx.notify();
        }
    }

    pub fn close_this_column(&mut self, cx: &mut Context<Self>) {
        self.close_column(self.pair.front, cx);
    }

    pub(super) fn leaves_its_column(&mut self, id: SessionId) -> bool {
        if self.pair.beside == Some(id) {
            self.pair.beside = None;
            return true;
        }
        if self.selected != Some(id) || self.pair.beside.is_none() {
            return false;
        }
        self.selected = self.pair.beside.take();
        self.pair.front = self.pair.front.other();
        true
    }

    pub fn pair_to_keep(&self) -> Option<Beside> {
        let both = self.selected.zip(self.pair.beside);
        let now = both.map(|(session, other)| Beside {
            session,
            other,
            share: self.pair.share,
            is_right: self.pair.front == Half::Right,
        });
        now.or_else(|| self.pair.kept.clone())
    }

    pub fn restore_pair(&mut self, kept: Option<Beside>) {
        let kept = kept.filter(|kept| (0.0..=1.0).contains(&kept.share));
        if let Some(kept) = &kept {
            self.pair.share = kept.share;
        }
        self.pair.kept = kept;
    }
}
