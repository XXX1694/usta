use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::Instant;

use ade_core::{AgentStatus, EventId, TimelineItem, enclosed, time};
use chrono::{DateTime, Utc};
use gpui_kit::base::MotionReveal;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, Pixels, ScrollHandle, Window, canvas, div};

use super::SessionView;
use super::items::{Place, Shape, body_of};
use super::leaving::{answer_shown, told_aloud};
use super::sheet::Sheet;
use crate::flight;
use crate::ids;
use crate::motion::{self, Edge};
use crate::surface::Card as _;
use crate::tokens::motion as timing;
use crate::tokens::{sheet as paper, space};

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
    closed: HashMap<EventId, Closed>,
    silent: HashSet<EventId>,
    told: HashSet<EventId>,
    at_work: bool,
    stood: Option<(EventId, Instant)>,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Closed {
    pub(super) since: Instant,
    pub(super) tall: Pixels,
    pub(super) foot: Pixels,
}

impl Arrivals {
    pub(super) fn closed(&self, card: EventId) -> Option<Closed> {
        self.closed.get(&card).copied()
    }

    fn has_room_for(&mut self, row: EventId, now: Instant) -> bool {
        let is_recent = |since: Instant| now.saturating_duration_since(since) < timing::OPENS;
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

fn is_in_the_air(item: &TimelineItem, cx: &App) -> bool {
    let TimelineItem::Prompt(event) = item else {
        return false;
    };
    flight::of(enclosed::opened(body_of(event)).words, cx).is_some()
}

fn is_brief(begun: DateTime<Utc>, status: AgentStatus) -> bool {
    let runs = (time::now() - begun).to_std().unwrap_or_default();
    match status {
        AgentStatus::NeedsYou => false,
        AgentStatus::Working => runs < timing::LONG_STEP,
        _ => true,
    }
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
        if self.stood_since(item.key()).is_some() || is_in_the_air(&item, cx) {
            return;
        }
        self.forget_heights();
        if item.awaits_user() {
            self.makes_room_for_a_card(item.key(), cx);
        }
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

    pub(super) fn takes_its_place(&mut self, prompt: EventId, came: Instant) {
        self.arrivals.stood = Some((prompt, came));
    }

    pub(super) fn stood_since(&self, prompt: EventId) -> Option<Instant> {
        let stood = self.arrivals.stood.filter(|(stood, _)| *stood == prompt);
        stood.map(|(_, came)| came)
    }

    pub(super) fn fresh_since(&self, key: EventId, cx: &App) -> Option<Instant> {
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

    pub(super) fn note_the_turn(&mut self, status: AgentStatus) {
        let working = in_its_turn(status);
        if self.arrivals.at_work && !working {
            self.hold_the_text();
        }
        self.arrivals.at_work = working;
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

    pub(super) fn close_slip(&mut self, card: EventId, cx: &mut Context<Self>) {
        let tall = self.arrivals.tall.borrow_mut().remove(&card);
        if let Some(tall) = tall {
            let closed = Closed {
                since: motion::now(cx),
                tall,
                foot: self.foot_height(),
            };
            self.arrivals.closed.insert(card, closed);
            self.hold_where_it_stands();
            self.settles(cx);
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
        if let Some(closed) = self.arrivals.closed(key) {
            let edge = Edge::shown(false, Some(closed.since), window, cx);
            if edge != Edge::NOTHING {
                let passed = motion::now(cx).saturating_duration_since(closed.since);
                let tall = closed.tall - self.covered_since(closed.foot, cx);
                let words = answer_shown(passed);
                let edge = Edge { words, ..edge };
                let word = self.decision_on(key, cx).map(|(_, word)| word.to_string());
                let body = told_aloud(key, word.unwrap_or_default(), body);
                let look = self.fading_look(key, closed.since, cx);
                return closing(edge, tall, place, self.sheet(), body, look, cx);
            }
        }
        let Some(since) = self.fresh_since(key, cx) else {
            return body;
        };
        let edge = Edge::shown(true, Some(since), window, cx);
        if edge == Edge::WHOLE {
            return body;
        }
        let passed = motion::now(cx).saturating_duration_since(since);
        let ink = match item {
            TimelineItem::Text(_) => 1.0,
            TimelineItem::Prompt(event) => {
                let has_files = !enclosed::opened(body_of(event)).files.is_empty();
                let wait = if has_files {
                    timing::WORDS_GO
                } else {
                    timing::SAID_WAIT
                };
                let since = passed.saturating_sub(wait);
                (since.as_secs_f32() / timing::FAST.as_secs_f32()).min(1.0)
            }
            _ => edge.words,
        };
        let body = self.whole(key, body).opacity(ink).into_any_element();
        MotionReveal::new(ids::entered(key), edge.opened, body).into_any_element()
    }

    fn whole(&self, key: EventId, body: AnyElement) -> Div {
        let tall = self.arrivals.tall.clone();
        div().relative().w_full().child(body).child(
            canvas(
                move |bounds, _, _| {
                    tall.borrow_mut().insert(key, bounds.size.height);
                },
                |_, (), _, _| {},
            )
            .absolute()
            .inset_0(),
        )
    }

    pub(super) fn seen_tall(
        &self,
        key: EventId,
        within: &ScrollHandle,
    ) -> impl IntoElement + use<> {
        let tall = self.arrivals.tall.clone();
        let within = within.clone();
        canvas(
            move |_, _, _| {
                if let Some(tall) = tall.borrow_mut().get_mut(&key) {
                    *tall = (*tall).min(within.bounds().size.height);
                }
            },
            |_, (), _, _| {},
        )
        .absolute()
        .size_0()
    }

    fn forget_heights(&self) {
        let fresh = &self.arrivals.fresh;
        let mut tall = self.arrivals.tall.borrow_mut();
        tall.retain(|key, _| fresh.contains_key(key) || self.cards.holds(*key));
    }

    pub(super) fn pushes_by(&self, last: EventId, room: Pixels, cx: &App) -> Pixels {
        let tall = self.arrivals.tall.borrow().get(&last).copied();
        let Some((tall, since)) = tall.zip(self.fresh_since(last, cx)) else {
            return Pixels::ZERO;
        };
        let passed = motion::now(cx).saturating_duration_since(since);
        let opened = match cx.reduce_motion() {
            true => 1.0,
            false => motion::opened(passed),
        };
        (tall + space::S6 - room).max(Pixels::ZERO) * opened
    }

    pub(super) fn opened(
        &self,
        key: EventId,
        body: AnyElement,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        let body = self.whole(key, body);
        let edge = Edge::shown(true, self.fresh_since(key, cx), window, cx);
        if edge == Edge::WHOLE {
            return body.into_any_element();
        }
        let body = body.opacity(edge.words).into_any_element();
        MotionReveal::new(ids::entered(key), edge.opened, body).into_any_element()
    }
}

fn ghost(height: Pixels, share: f32, cx: &App) -> Div {
    div()
        .relative()
        .overflow_hidden()
        .ml(-paper::SLIP)
        .mr(-paper::SLIP_END)
        .h(height.max(Pixels::ZERO))
        .slip(cx)
        .opacity(1.0 - share)
}

pub(super) fn closing(
    edge: Edge,
    tall: Pixels,
    place: Place,
    sheet: Sheet,
    body: AnyElement,
    look: Option<AnyElement>,
    cx: &App,
) -> AnyElement {
    let gap = Shape::Row.gap_after(place.before);
    let settled = gap + paper::ENTRY;
    let height = settled + (tall - settled).max(Pixels::ZERO) * edge.opened;
    let ghost = ghost(height - space::S6, 1.0 - edge.opened, cx).children(look);
    div()
        .relative()
        .w_full()
        .h(height)
        .overflow_hidden()
        .child(
            div()
                .absolute()
                .top(space::S6)
                .left_0()
                .right_0()
                .child(sheet.row(None, ghost)),
        )
        .child(div().w_full().opacity(edge.words).child(body))
        .into_any_element()
}
