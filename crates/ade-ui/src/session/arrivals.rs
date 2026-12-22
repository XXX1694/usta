use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Instant;

use ade_core::{EventId, SubagentState, TimelineItem};
use gpui_kit::base::MotionReveal;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Pixels, Window, canvas, div};

use super::SessionView;
use super::items::{Place, Shape};
use super::sheet::Sheet;
use super::subagent::state_of;
use crate::ids;
use crate::motion::{self, progress};
use crate::surface::Card as _;
use crate::tokens::motion as timing;
use crate::tokens::{sheet as paper, space};

const INK_AFTER: f32 = 0.35;

#[derive(Default)]
pub(super) struct Arrivals {
    fresh: HashMap<EventId, Instant>,
    last: Option<Instant>,
    crew: Option<Instant>,
    poured: HashSet<EventId>,
    pouring: Option<EventId>,
    tall: Rc<RefCell<HashMap<EventId, Pixels>>>,
    closed: HashMap<EventId, (Instant, Pixels)>,
    turned: HashMap<EventId, (SubagentState, Option<Instant>)>,
}

fn late(share: f32) -> f32 {
    ((share - INK_AFTER) / (1.0 - INK_AFTER)).clamp(0.0, 1.0)
}

impl SessionView {
    pub(super) fn arrived(&mut self, at: usize, trimmed_before: u64, cx: &App) {
        let now = motion::now(cx);
        let calm = self
            .arrivals
            .last
            .is_none_or(|last| now.saturating_duration_since(last) >= timing::CALM);
        self.arrivals.last = Some(now);
        let Some((item, _)) = self
            .row_now(at, trimmed_before)
            .and_then(|row| self.item_at(row, cx))
        else {
            return;
        };
        self.arrivals
            .fresh
            .retain(|_, since| now.saturating_duration_since(*since) < timing::FRESH);
        let begins = if item.is_subagent() {
            let after = self.arrivals.crew.map(|last| last + timing::STAGGER);
            let begins = after.map_or(now, |after| after.max(now));
            self.arrivals.crew = Some(begins);
            begins
        } else if calm || item.awaits_user() {
            now
        } else {
            return;
        };
        self.arrivals.fresh.insert(item.key(), begins);
    }

    fn fresh_since(&self, key: EventId, cx: &App) -> Option<Instant> {
        let now = motion::now(cx);
        let since = self.arrivals.fresh.get(&key).copied()?;
        (now.saturating_duration_since(since) < timing::FRESH).then_some(since)
    }

    pub(super) fn pours(&self, key: EventId) -> bool {
        self.arrivals.pouring == Some(key)
    }

    pub(super) fn pour(&mut self, item: &TimelineItem, window: &Window, cx: &App) {
        let key = item.key();
        let begins = matches!(item, TimelineItem::Text(_))
            && !cx.reduce_motion()
            && self.fresh_since(key, cx).is_some()
            && self.arrivals.poured.insert(key);
        self.arrivals.pouring = begins.then_some(key);
        if begins {
            window.request_animation_frame();
        }
    }

    pub(super) fn note_turn(&mut self, item: &TimelineItem, cx: &App) {
        let TimelineItem::Subagent(subagent) = item else {
            return;
        };
        let state = state_of(subagent, self.shown_status(cx));
        let known = self.arrivals.turned.get(&subagent.key()).copied();
        if known.is_none_or(|(was, _)| was != state) {
            let since = known.map(|_| motion::now(cx));
            self.arrivals.turned.insert(subagent.key(), (state, since));
        }
    }

    pub(super) fn turned(&self, key: EventId, window: &Window, cx: &App) -> f32 {
        let since = self.arrivals.turned.get(&key).and_then(|(_, since)| *since);
        progress(true, since, timing::TURN, window, cx)
    }

    pub(super) fn close_slip(&mut self, card: EventId, cx: &App) {
        let tall = self.arrivals.tall.borrow_mut().remove(&card);
        if let Some(tall) = tall {
            self.arrivals.closed.insert(card, (motion::now(cx), tall));
        }
    }

    pub(super) fn placed(
        &self,
        item: &TimelineItem,
        place: Place,
        body: AnyElement,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        let key = item.key();
        if item.awaits_user() {
            return self.opened(key, body, window, cx);
        }
        if let Some((since, tall)) = self.arrivals.closed.get(&key).copied() {
            let share = progress(true, Some(since), timing::ROOM, window, cx);
            if share < 1.0 {
                return closing(share, tall, place, self.sheet(), body, cx);
            }
        }
        match self.fresh_since(key, cx) {
            Some(since) if !matches!(item, TimelineItem::Text(_)) => {
                let shown = progress(true, Some(since), timing::BASE, window, cx);
                div().w_full().opacity(shown).child(body).into_any_element()
            }
            _ => body,
        }
    }

    fn opened(&self, key: EventId, body: AnyElement, window: &Window, cx: &App) -> AnyElement {
        let tall = self.arrivals.tall.clone();
        let body = div().relative().w_full().child(body).child(
            canvas(
                move |bounds, _, _| {
                    tall.borrow_mut().insert(key, bounds.size.height);
                },
                |_, (), _, _| {},
            )
            .absolute()
            .inset_0(),
        );
        let share = progress(true, self.fresh_since(key, cx), timing::ROOM, window, cx);
        if share >= 1.0 {
            return body.into_any_element();
        }
        let body = body.opacity(late(share)).into_any_element();
        MotionReveal::new(ids::entered(key), share, body).into_any_element()
    }
}

fn closing(
    share: f32,
    tall: Pixels,
    place: Place,
    sheet: Sheet,
    body: AnyElement,
    cx: &App,
) -> AnyElement {
    let gap = Shape::Row.gap_after(place.before);
    let foot = if place.after.is_none() {
        space::S6
    } else {
        Pixels::ZERO
    };
    let settled = gap + paper::ENTRY + foot;
    let height = tall + (settled - tall) * share;
    let ghost = div()
        .ml(-paper::SLIP)
        .mr(-paper::SLIP_END)
        .h((height - gap - foot).max(Pixels::ZERO))
        .slip(cx)
        .opacity(1.0 - share);
    div()
        .relative()
        .w_full()
        .h(height)
        .overflow_hidden()
        .child(
            div()
                .absolute()
                .top(gap)
                .left_0()
                .right_0()
                .child(sheet.row(None, ghost)),
        )
        .child(div().w_full().opacity(late(share)).child(body))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::late;

    #[test]
    fn the_space_opens_before_the_ink_shows() {
        assert_eq!(late(0.2), 0.0);
        assert!(late(0.6) > 0.0);
        assert_eq!(late(1.0), 1.0);
    }
}
