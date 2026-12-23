use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Instant;

use ade_core::{AgentStatus, EventId, TimelineItem, time};
use chrono::{DateTime, Utc};
use gpui_kit::base::MotionReveal;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, Pixels, Window, canvas, div};

use super::SessionView;
use super::items::{Place, Shape};
use super::sheet::Sheet;
use crate::ids;
use crate::motion::{self, progress};
use crate::surface::Card as _;
use crate::tokens::motion as timing;
use crate::tokens::sheet as paper;

const INK_AFTER: f32 = 0.35;
const MOST_OPENING: usize = 3;

#[derive(Default)]
pub(super) struct Arrivals {
    fresh: HashMap<EventId, Instant>,
    opening: Vec<(EventId, Instant)>,
    crowded: Option<Instant>,
    speaks: Option<EventId>,
    crew: Option<Instant>,
    poured: HashSet<EventId>,
    tall: Rc<RefCell<HashMap<EventId, Pixels>>>,
    closed: HashMap<EventId, (Instant, Pixels)>,
    silent: HashSet<EventId>,
    told: HashSet<EventId>,
    at_work: bool,
    rested: Option<Instant>,
}

impl Arrivals {
    fn has_room_for(&mut self, row: EventId, now: Instant) -> bool {
        let is_recent = |since: Instant| now.saturating_duration_since(since) < timing::ROOM;
        self.opening.retain(|(_, since)| is_recent(*since));
        if self.crowded.is_some_and(is_recent) || self.opening.len() >= MOST_OPENING {
            for (row, _) in self.opening.drain(..) {
                self.fresh.remove(&row);
            }
            self.crowded = Some(now);
            return false;
        }
        self.opening.push((row, now));
        true
    }
}

pub(super) fn in_its_turn(status: AgentStatus) -> bool {
    matches!(status, AgentStatus::Working | AgentStatus::NeedsYou)
}

fn runs_alone(item: &TimelineItem) -> Option<DateTime<Utc>> {
    let TimelineItem::Row(row) = item else {
        return None;
    };
    let running = row.events().iter().find(|event| event.is_running());
    running
        .filter(|_| !row.is_merged())
        .map(|event| event.started_at)
}

fn is_brief(begun: DateTime<Utc>, status: AgentStatus) -> bool {
    let runs = (time::now() - begun).to_std().unwrap_or_default();
    match status {
        AgentStatus::NeedsYou => false,
        AgentStatus::Working => runs < timing::LONG_STEP,
        _ => true,
    }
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
        let is_plain = !item.awaits_user() && !item.is_subagent();
        if is_plain && !self.arrivals.has_room_for(item.key(), now) {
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

    pub(super) fn is_fresh(&self, key: EventId, cx: &App) -> bool {
        self.fresh_since(key, cx).is_some()
    }

    pub(super) fn pours(&mut self, text: EventId, cx: &App) -> bool {
        let pours =
            !cx.reduce_motion() && self.is_fresh(text, cx) && self.arrivals.poured.insert(text);
        if pours {
            self.arrivals.speaks = Some(text);
        }
        pours
    }

    pub(super) fn speaks(&self, text: EventId) -> bool {
        self.arrivals.speaks == Some(text)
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

    pub(super) fn is_silent(&mut self, item: &TimelineItem, cx: &Context<Self>) -> bool {
        let key = item.key();
        let status = self.shown_status(cx);
        let begun = runs_alone(item);
        let was_told = self.arrivals.told.contains(&key);
        if begun.is_some_and(|begun| !was_told && is_brief(begun, status)) {
            self.arrivals.silent.insert(key);
            if status == AgentStatus::Working {
                self.keep_the_clock(cx);
            }
            return true;
        }
        if begun.is_some() {
            self.arrivals.told.insert(key);
        } else {
            self.arrivals.told.remove(&key);
        }
        if self.arrivals.silent.remove(&key) {
            self.arrivals.fresh.insert(key, motion::now(cx));
        }
        false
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
        let part = |since, length| progress(true, Some(since), length, window, cx);
        let (share, ink) = match item {
            TimelineItem::Text(_) => (part(since, timing::ROOM), 1.0),
            TimelineItem::Prompt(_) => {
                let room = part(since, timing::BASE);
                (room, part(since + timing::BASE, timing::FAST))
            }
            _ => {
                let share = part(since, timing::BASE);
                (share, share)
            }
        };
        if share >= 1.0 && ink >= 1.0 {
            return body;
        }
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
