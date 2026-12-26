use std::rc::Rc;

use ade_core::{EventId, QuestionAnswer, SessionId, UserReply};
use gpui_kit::prelude::*;
use gpui_kit::{App, Bounds, ClickEvent, Entity, FocusHandle, Pixels, Window, canvas, point, px};

use super::held::{Held, Sent};
use super::keys::{Keys, Spot};
use super::wants::Choice;
use crate::cockpit::Cockpit;
use crate::motion::now;
use crate::phone::told;
use crate::session::cards::Rest;
use crate::theme::layout;
use crate::toasts;

pub(super) struct Asker<'a> {
    pub(super) held: &'a Entity<Held>,
    pub(super) cockpit: &'a Entity<Cockpit>,
    pub(super) session: SessionId,
    pub(super) keys: &'a Keys,
}

pub(super) struct Answering {
    held: Entity<Held>,
    cockpit: Entity<Cockpit>,
    keys: Keys,
    session: SessionId,
    card: EventId,
    rest: Rc<Rest>,
    focuses: Vec<FocusHandle>,
}

impl Asker<'_> {
    pub(super) fn answering(&self, card: EventId, count: usize, cx: &mut App) -> Answering {
        let (rest, focuses) = self.held.update(cx, |held, cx| {
            (held.rest(card), held.options(card, count, cx))
        });
        Answering {
            held: self.held.clone(),
            cockpit: self.cockpit.clone(),
            keys: self.keys.clone(),
            session: self.session,
            card,
            rest,
            focuses,
        }
    }

    pub(super) fn sight(&self, cx: &App) -> impl IntoElement + use<> {
        let (held, page) = (self.held.clone(), self.keys.scroll(cx));
        canvas(
            move |bounds, _, cx| {
                let is_whole = stands_within(bounds, page.bounds());
                held.update(cx, |held, _| held.is_in_sight = is_whole);
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0()
    }
}

fn stands_within(card: Bounds<Pixels>, page: Bounds<Pixels>) -> bool {
    let near = layout::HAIRLINE;
    card.top() >= page.top() - near && card.bottom() <= page.bottom() + near
}

pub(super) fn chosen(session_id: SessionId, choice: &Choice, index: usize) -> UserReply {
    UserReply::Question {
        session_id,
        request_id: choice.request.clone(),
        answer: QuestionAnswer::Chosen { index },
    }
}

impl Answering {
    pub(super) fn focuses(&self) -> &[FocusHandle] {
        &self.focuses
    }

    pub(super) fn rest(&self) -> &Rc<Rest> {
        &self.rest
    }

    pub(super) fn is_whole_or_comes_whole(&self, cx: &mut App) -> bool {
        let is_whole = self.held.read(cx).is_in_sight;
        if !is_whole {
            let page = self.keys.scroll(cx);
            page.set_offset(point(px(0.), px(0.)));
            self.held.update(cx, |_, cx| cx.notify());
        }
        is_whole
    }

    pub(super) fn send(
        &self,
        reply: UserReply,
        index: usize,
        click: Option<&ClickEvent>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let (card, session, at) = (self.card, self.session, now(cx));
        let sent = self.held.read(cx).sent;
        let is_new = sent.is_none_or(|sent| sent.card != card);
        if !is_new || !self.rest.is_meant(click, at) {
            return;
        }
        if self.cockpit.read(cx).is_answered_already(&reply) {
            return toasts::push(told::already_answered(), window, cx);
        }
        if !self.cockpit.read(cx).reply(reply) {
            self.cockpit
                .update(cx, |cockpit, cx| cockpit.open_session(session, cx));
            return;
        }
        let mut focuses = self.focuses.iter();
        let has_the_keyboard = focuses.any(|focus| focus.is_focused(window));
        self.held.update(cx, |held, cx| {
            held.answers(Sent { card, index, at }, cx);
            if has_the_keyboard {
                held.goes_on_from(session);
            }
            cx.notify();
        });
        if has_the_keyboard {
            self.keys.take(Spot::Session(session), window, cx);
        }
    }
}
