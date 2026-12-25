use std::cell::Cell;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

use ade_core::{EventId, SessionId, Stage, TimelineItem, TraceEvent, TraceKind, TracePayload};
use ade_words as say;
use gpui_kit::assets::IconName;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::{ActiveTheme, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, SharedString, TestSupportExt, Window, div};

use super::send_now;
use super::when::goes_when;
use crate::cockpit::{Wait, is_announced};
use crate::fill;
use crate::flight::{self, Air};
use crate::ids;
use crate::motion::{Edge, come, now};
use crate::session::SessionView;
use crate::session::items::body_of;
use crate::session::prompt::prompt;
use crate::tokens::{Type, press, size, space};
use crate::widgets::inline_icon;
use crate::words::Words as _;

pub(in crate::session) struct Given {
    message: Option<u64>,
    event: TraceEvent,
    came: Instant,
    went: Option<Instant>,
    waits: Cell<Option<Wait>>,
}

impl Given {
    fn new(session: SessionId, text: &str, message: Option<u64>, came: Instant) -> Self {
        let text = text.trim();
        let title = text.lines().next().unwrap_or_default().to_owned();
        let event = TraceEvent::new(session, Stage::Direct, "", TraceKind::Prompt, title);
        Self {
            message,
            event: event.with_payload(TracePayload::Text {
                text: text.to_owned(),
            }),
            came,
            went: None,
            waits: Cell::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::session) struct Coming {
    pub air: Option<Air>,
    pub ink: f32,
}

impl Coming {
    const HERE: Self = Self {
        air: None,
        ink: 1.0,
    };

    fn after(passed: Duration) -> Self {
        Self {
            ink: come(passed),
            ..Self::HERE
        }
    }
}

impl SessionView {
    fn has_heard_nothing(&self, session: SessionId, cx: &App) -> bool {
        let timeline = self.cockpit.read(cx).state().timeline(session);
        timeline.is_none_or(|timeline| {
            let mut told = timeline.items().iter();
            told.all(|item| matches!(item, TimelineItem::Error(_)))
        })
    }

    pub(super) fn sets_the_first(&mut self, session: SessionId, cx: &App) {
        let known = self.queue.given.get(&session);
        if known.is_some_and(|given| given.went.is_some()) {
            return;
        }
        let first = self.queue.pending.get(&session).and_then(VecDeque::front);
        let first = first
            .filter(|first| is_announced(&first.text) && self.has_heard_nothing(session, cx))
            .map(|first| (Some(first.id), first.text.clone()));
        match first {
            Some((id, _)) if known.is_some_and(|given| given.message == id) => {}
            Some((id, text)) => {
                let given = Given::new(session, &text, id, now(cx));
                self.queue.given.insert(session, given);
            }
            None => {
                self.queue.given.remove(&session);
            }
        }
    }

    pub(in crate::session) fn first_went(&mut self, session: SessionId, text: &str, cx: &App) {
        if !is_announced(text) || !self.has_heard_nothing(session, cx) {
            return;
        }
        let at = now(cx);
        let given = self.queue.given.entry(session);
        let given = given.or_insert_with(|| Given::new(session, text, None, at));
        if body_of(&given.event) == text.trim() {
            given.went.get_or_insert(at);
        }
    }

    pub(in crate::session) fn first_is_told(&mut self, session: SessionId, cx: &App) {
        if self.queue.given.is_empty() || self.has_heard_nothing(session, cx) {
            return;
        }
        let Some(given) = self.queue.given.remove(&session) else {
            return;
        };
        let timeline = self.cockpit.read(cx).state().timeline(session);
        let mut told = timeline.into_iter().flat_map(|told| told.items());
        let prompt = told.find(|item| matches!(item, TimelineItem::Prompt(_)));
        if let Some(prompt) = prompt.filter(|_| self.shown == Some(session)) {
            self.takes_its_place(prompt.key(), given.came);
        }
    }

    fn first_of(&self, session: SessionId, cx: &App) -> Option<&Given> {
        let given = self.queue.given.get(&session)?;
        let known = self.cockpit.read(cx).state().session(session)?;
        let is_first = given.went.is_some() || !known.main_agent_works();
        let stands = is_first && self.shown == Some(session) && self.is_blank();
        stands.then_some(given)
    }

    pub(super) fn stands_first(&self, session: SessionId, cx: &App) -> Option<u64> {
        self.first_of(session, cx)?.message
    }

    pub fn given_first(&self, session: SessionId) -> Option<EventId> {
        let given = self.queue.given.get(&session)?;
        Some(given.event.id)
    }

    pub(in crate::session) fn is_given(&self, message: EventId) -> bool {
        let mut given = self.queue.given.values();
        given.any(|given| given.event.id == message)
    }

    pub(in crate::session) fn coming(
        &self,
        message: EventId,
        words: &str,
        window: &Window,
        cx: &App,
    ) -> Coming {
        if cx.reduce_motion() {
            return Coming::HERE;
        }
        if let Some(air) = flight::of(words, cx) {
            window.request_animation_frame();
            return Coming {
                ink: air.ink_of_the_rest(),
                air: Some(air),
            };
        }
        let mut given = self.queue.given.values();
        let given = given.find(|given| given.event.id == message);
        let came = given.map(|given| given.came);
        let Some(came) = came.or_else(|| self.stood_since(message)) else {
            return Coming::HERE;
        };
        let coming = Coming::after(now(cx).saturating_duration_since(came));
        if coming != Coming::HERE {
            window.request_animation_frame();
        }
        coming
    }

    pub(in crate::session) fn first_message(
        &self,
        session: SessionId,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let given = self.first_of(session, cx)?;
        let caption = self.caption(session, given, window, cx);
        let caption = caption.map(|caption| self.sheet().row(None, caption));
        let told = v_flex()
            .id(match given.message.filter(|_| given.went.is_none()) {
                Some(message) => ids::queued(session, message),
                None => ids::prompt(given.event.id),
            })
            .w_full()
            .pt(space::S6)
            .child(prompt(self, 0, &given.event, window, cx))
            .children(caption)
            .test_support();
        let first = div()
            .id(ids::SESSION_FIRST)
            .w_full()
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .child(told)
            .test_support();
        Some(first.into_any_element())
    }

    fn caption(
        &self,
        session: SessionId,
        given: &Given,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<Div> {
        let edge = match given.went {
            Some(went) => Edge::shown(false, Some(went), window, cx),
            None => Edge::shown(true, Some(given.came), window, cx),
        };
        if edge.words <= 0.0 && given.went.is_some() {
            return None;
        }
        if given.went.is_none() {
            given
                .waits
                .set(self.cockpit.read(cx).waits_for(session, cx));
        }
        let is_a_guest = self.cockpit.read(cx).is_a_guest(session);
        let when = given.waits.get();
        let when = when.map(|wait| say::capital(&goes_when(wait, is_a_guest)));
        let waits = given.message.filter(|_| given.went.is_none());
        let removes = waits.map(|id| {
            Button::new(ids::queued_remove(session, id))
                .ghost()
                .xsmall()
                .icon(inline_icon(IconName::X))
                .text_color(fill::at_rest(cx))
                .tooltip(say::session::remove())
                .accessibility_label(say::session::remove())
                .on_click(cx.listener(move |view, _, _, cx| view.unqueue(session, id, cx)))
        });
        let sends = waits.and_then(|_| send_now(self, session, cx));
        let sends = sends.map(|button| {
            button
                .label(say::session::send_now())
                .word(cx.theme().foreground, cx)
                .ml(-press::PAD)
        });
        let when = when.map(|when| {
            div()
                .id(ids::SESSION_FIRST_WAITS)
                .min_w_0()
                .truncate()
                .child(SharedString::from(when))
                .test_support()
        });
        Some(
            h_flex()
                .w_full()
                .h(size::ROW_SM)
                .gap(space::S1)
                .type_meta()
                .text_color(cx.theme().muted_foreground)
                .opacity(edge.words)
                .children(when)
                .children(removes)
                .children(sends),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokens::motion::WORDS_COME;

    #[test]
    fn a_first_message_comes_once_and_softly() {
        assert_eq!(Coming::after(Duration::ZERO).ink, 0.0);
        let half = Coming::after(WORDS_COME / 2).ink;
        assert!(half > 0.5 && half < 1.0);
        assert_eq!(Coming::after(WORDS_COME), Coming::HERE);
    }

    #[test]
    fn a_first_message_is_kept_as_it_was_written() {
        let given = Given::new(SessionId::new(), " one\ntwo \n", Some(3), Instant::now());
        assert_eq!(body_of(&given.event), "one\ntwo");
        assert_eq!(given.event.summary, "one");
        assert_eq!(given.event.kind, TraceKind::Prompt);
    }
}
