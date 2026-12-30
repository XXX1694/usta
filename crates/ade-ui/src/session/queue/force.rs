use ade_core::SessionId;
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, SharedString};

use crate::cockpit::AtOnce;
use crate::fill;
use crate::ids;
use crate::session::SessionView;
use crate::widgets::inline_icon;

impl SessionView {
    pub(in crate::session) fn is_being_asked(
        &self,
        session: SessionId,
        cx: &mut Context<Self>,
    ) -> bool {
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.is_being_asked(session, cx))
    }

    pub(super) fn forces(
        &mut self,
        session: SessionId,
        text: &str,
        cx: &mut Context<Self>,
    ) -> bool {
        match self
            .cockpit
            .read(cx)
            .reads_at_once(session, text.trim(), cx)
        {
            AtOnce::AsUsual => false,
            AtOnce::InThisTurn => {
                let sent = self.cockpit.update(cx, |cockpit, cx| {
                    cockpit.send_into_the_turn(session, text, cx)
                });
                if sent {
                    self.note_sent(session, text.trim(), cx);
                    cx.notify();
                }
                sent
            }
            AtOnce::StopsFirst => {
                !self.is_being_asked(session, cx) && self.stops_and_sends(text, cx)
            }
        }
    }

    pub(super) fn first_goes_at_once(&mut self, session: SessionId, cx: &mut Context<Self>) {
        let first = self.queue.pending.get(&session).and_then(|all| all.front());
        let Some((id, text)) = first.map(|first| (first.id, first.text.clone())) else {
            return;
        };
        let stops_first =
            self.cockpit.read(cx).reads_at_once(session, &text, cx) == AtOnce::StopsFirst;
        let went = self.forces(session, &text, cx);
        if went && !stops_first {
            self.unqueue(session, id, cx);
        }
    }

    pub(in crate::session) fn what_force_does(
        &self,
        session: SessionId,
        text: &str,
        cx: &App,
    ) -> Option<&'static str> {
        let cockpit = self.cockpit.read(cx);
        if text.trim().is_empty() || cockpit.send_block_for(session, cx).is_some() {
            return None;
        }
        match cockpit.reads_at_once(session, text.trim(), cx) {
            AtOnce::AsUsual => None,
            AtOnce::InThisTurn => Some(say::editing::reads_it_now()),
            AtOnce::StopsFirst if cockpit.is_a_guest(session) => {
                Some(say::guests::it_stops_first())
            }
            AtOnce::StopsFirst => Some(say::editing::stops_first()),
        }
    }

    pub(super) fn queue_at_once(&self, session: SessionId, cx: &Context<Self>) -> Option<Button> {
        let first = self.queue.pending.get(&session)?.front()?;
        let does = self.what_force_does(session, &first.text, cx)?;
        let button = Button::new(ids::QUEUE_AT_ONCE)
            .tooltip(does)
            .on_click(cx.listener(move |view, _, _, cx| view.first_goes_at_once(session, cx)));
        Some(button)
    }

    pub(in crate::session) fn message_at_once(
        &self,
        session: SessionId,
        cx: &Context<Self>,
    ) -> Option<Button> {
        let words = self.composer.read(cx).value();
        let does = self.what_force_does(session, &words, cx)?;
        let button = Button::new(ids::COMPOSER_AT_ONCE)
            .ghost()
            .icon(inline_icon(IconName::Zap))
            .text_color(fill::idle(cx))
            .tooltip(SharedString::from(say::editing::with_its_key(does)))
            .accessibility_label(say::session::send_now())
            .on_click(cx.listener(|view, _, window, cx| view.send(true, window, cx)));
        Some(button)
    }
}
