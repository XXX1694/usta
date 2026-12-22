use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Instant;

use ade_core::{AgentStatus, EventId, TimelineItem};
use gpui_kit::base::MotionReveal;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Pixels, Window, canvas, div};

use super::SessionView;
use super::items::{Place, Shape};
use super::sheet::Sheet;
use crate::ids;
use crate::motion::{self, progress};
use crate::surface::Card as _;
use crate::tokens::motion as timing;
use crate::tokens::sheet as paper;

const INK_AFTER: f32 = 0.35;
const AT_ONCE: usize = 8;

#[derive(Default)]
pub(super) struct Arrivals {
    fresh: HashMap<EventId, Instant>,
    crew: Option<Instant>,
    poured: HashSet<EventId>,
    pouring: Option<EventId>,
    tall: Rc<RefCell<HashMap<EventId, Pixels>>>,
    closed: HashMap<EventId, (Instant, Pixels)>,
    silent: HashSet<EventId>,
    at_work: bool,
    rested: Option<Instant>,
}

pub(super) fn in_its_turn(status: AgentStatus) -> bool {
    matches!(status, AgentStatus::Working | AgentStatus::NeedsYou)
}

fn late(share: f32) -> f32 {
    ((share - INK_AFTER) / (1.0 - INK_AFTER)).clamp(0.0, 1.0)
}

impl SessionView {
    pub(super) fn arrived(&mut self, at: usize, trimmed_before: u64, cx: &App) {
        let now = motion::now(cx);
        let Some((item, _)) = self
            .row_now(at, trimmed_before)
            .and_then(|row| self.item_at(row, cx))
        else {
            return;
        };
        self.arrivals
            .fresh
            .retain(|_, since| now.saturating_duration_since(*since) < timing::FRESH);
        if self.arrivals.fresh.len() >= AT_ONCE && !item.awaits_user() {
            self.arrivals.fresh.clear();
            return;
        }
        let begins = if item.is_subagent() {
            let after = self.arrivals.crew.map(|last| last + timing::STAGGER);
            let begins = after.map_or(now, |after| after.max(now));
            self.arrivals.crew = Some(begins);
            begins
        } else {
            now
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

    pub(super) fn note_the_turn(&mut self, status: AgentStatus, cx: &App) {
        let working = in_its_turn(status);
        if self.arrivals.at_work && !working {
            self.arrivals.rested = Some(motion::now(cx));
            self.hold_the_text();
        }
        if working {
            self.arrivals.rested = None;
        }
        self.arrivals.at_work = working;
    }

    pub(super) fn rested(&self, window: &Window, cx: &App) -> f32 {
        progress(true, self.arrivals.rested, timing::TURN, window, cx)
    }

    pub(super) fn is_silent(&mut self, item: &TimelineItem, cx: &App) -> bool {
        let key = item.key();
        let runs = matches!(item, TimelineItem::Row(row)
            if !row.is_merged() && row.events().iter().any(|event| event.is_running()));
        if runs {
            self.arrivals.silent.insert(key);
        } else if self.arrivals.silent.remove(&key) {
            self.arrivals.fresh.insert(key, motion::now(cx));
        }
        runs
    }

    pub(super) fn close_slip(&mut self, card: EventId, cx: &App) {
        let tall = self.arrivals.tall.borrow_mut().remove(&card);
        if let Some(tall) = tall {
            self.arrivals.closed.insert(card, (motion::now(cx), tall));
            self.hold_the_text();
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
        let Some(since) = self.fresh_since(key, cx) else {
            return body;
        };
        let words = matches!(item, TimelineItem::Text(_));
        let length = if words { timing::ROOM } else { timing::BASE };
        let share = progress(true, Some(since), length, window, cx);
        if share >= 1.0 {
            return body;
        }
        let ink = if words { 1.0 } else { share };
        let body = div().w_full().opacity(ink).child(body).into_any_element();
        MotionReveal::new(ids::entered(key), share, body).into_any_element()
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

fn ghost(height: Pixels, share: f32, cx: &App) -> Div {
    div()
        .ml(-paper::SLIP)
        .mr(-paper::SLIP_END)
        .h(height.max(Pixels::ZERO))
        .slip(cx)
        .opacity(1.0 - share)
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
    let settled = gap + paper::ENTRY;
    let height = tall + (settled - tall) * share;
    let ghost = ghost(height - gap, share, cx);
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
