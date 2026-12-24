use std::time::Instant;

use ade_core::{EventId, TracePayload};
use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Pixels, SharedString, Window, div};

use super::SessionView;
use super::cards::decided;
use crate::motion::{now, opened};
use crate::surface::Card as _;
use crate::tokens::{Type, motion, sheet, space};

#[derive(Clone, Copy, Debug)]
pub(super) struct Leaving {
    card: EventId,
    after: EventId,
    since: Instant,
    tall: Pixels,
}

impl SessionView {
    pub(super) fn leaves_after(&mut self, card: EventId, row: usize, cx: &App) {
        let Some((since, tall)) = self.arrivals.closed(card) else {
            return;
        };
        let is_fresh = now(cx).saturating_duration_since(since) < motion::OPENS;
        let before = row.checked_sub(1).and_then(|row| self.item_at(row, cx));
        let Some((before, _)) = before.filter(|_| is_fresh && !cx.reduce_motion()) else {
            return;
        };
        self.leaving = Some(Leaving {
            card,
            after: before.key(),
            since,
            tall,
        });
    }

    fn word_of(&self, card: EventId, cx: &App) -> Option<&'static str> {
        let state = self.cockpit.read(cx).state();
        let event = state.timeline(self.shown?)?.event(card)?;
        match &event.payload {
            TracePayload::Permission { tool, decision, .. } => {
                decision.map(|decision| decided(decision, tool))
            }
            _ => None,
        }
    }

    pub(super) fn left_after(
        &self,
        item: EventId,
        window: &Window,
        cx: &App,
    ) -> Option<AnyElement> {
        let leaving = self.leaving.filter(|leaving| leaving.after == item)?;
        let passed = now(cx).saturating_duration_since(leaving.since);
        let left = 1.0 - opened(passed.saturating_sub(motion::TOLD));
        if left <= 0.0 || cx.reduce_motion() {
            return None;
        }
        window.request_animation_frame();
        let height = (leaving.tall - space::S6).max(Pixels::ZERO) * left;
        let word = self.word_of(leaving.card, cx).unwrap_or_default();
        let card = div()
            .ml(-sheet::SLIP)
            .mr(-sheet::SLIP_END)
            .pl(sheet::SLIP)
            .pt(space::S4)
            .h(height)
            .overflow_hidden()
            .slip(cx)
            .opacity((left * 2.0).min(1.0))
            .type_title()
            .text_color(cx.theme().foreground)
            .child(SharedString::from(word));
        let room = div()
            .w_full()
            .pt(space::S6 * left)
            .child(self.sheet().row(None, card));
        Some(room.into_any_element())
    }
}
