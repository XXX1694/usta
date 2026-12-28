use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use ade_core::{EventId, TaskSession, TimelineItem};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Pixels, canvas, div, px};

use super::SessionView;
use super::items::Shape;
use crate::tokens::{answer, sheet, space};

const MOST_BETWEEN: usize = 200;
const SHOWN_AGAIN_AMONG: usize = 4;

#[derive(Clone, Copy)]
struct Stand {
    key: EventId,
    top: Pixels,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Foot {
    #[default]
    Open,
    Noticed,
    Folded,
}

#[derive(Default)]
struct Measured {
    heights: HashMap<EventId, Pixels>,
    seen: Option<Stand>,
    bottom: Pixels,
    foot: Option<Pixels>,
    island: Pixels,
}

#[derive(Clone, Copy, Default)]
struct Frame {
    entries: usize,
    at_the_end: bool,
}

#[derive(Default)]
pub(super) struct Hold {
    stands: Foot,
    frame: Frame,
    anchor: Option<Stand>,
    measured: Rc<RefCell<Measured>>,
    last: Cell<Option<(EventId, Pixels)>>,
    is_under: Cell<bool>,
    measures_once: bool,
}

impl SessionView {
    pub fn foot_height(&self) -> Pixels {
        let measured = self.hold.measured.borrow();
        measured.foot.unwrap_or_default() + measured.island
    }

    pub(super) fn foot_of_the_chat(&self) -> Pixels {
        self.hold.measured.borrow().foot.unwrap_or_default()
    }

    pub(super) fn scrolled_under(&self, session: &TaskSession) -> bool {
        let top = self.list.logical_scroll_top();
        if top.item_ix < self.list.item_count() {
            let is_under = top.item_ix > 0 || top.offset_in_item > space::S1;
            self.hold.is_under.set(is_under);
        }
        session.tasks.is_empty() && self.hold.is_under.get()
    }

    pub(super) fn hold_the_text(&mut self) {
        if self.follows_the_end() {
            self.hold_where_it_stands();
        }
    }

    pub(super) fn hold_where_it_stands(&mut self) {
        self.hold.anchor = self.hold.measured.borrow().seen;
    }

    pub(super) fn measure_the_end_once(&mut self) {
        self.hold.measures_once = true;
    }

    pub(super) fn was_scrolled(&self, cx: &App) -> bool {
        let seen = self.hold.measured.borrow().seen;
        let Some((seen, anchor)) = seen.zip(self.hold.anchor) else {
            return false;
        };
        match seen.key == anchor.key {
            true => (seen.top - anchor.top).abs() > answer::A_BREATH,
            false => {
                let mut told = self.told_items(cx).iter();
                told.any(|item| item.key() == anchor.key)
            }
        }
    }

    pub(super) fn stand_on(&mut self, foot: Foot) {
        if self.hold.stands != foot {
            self.hold_the_text();
            self.hold.stands = foot;
        }
    }

    pub(super) fn begin_frame(&mut self) {
        let measures = std::mem::take(&mut self.hold.measures_once);
        self.hold.frame = Frame {
            entries: self.list.item_count(),
            at_the_end: self.follows_the_end() || self.settling.is_some() || measures,
        };
    }

    pub(super) fn expect_a_line(&mut self, key: EventId, cx: &App) {
        let last = self.list.item_count().saturating_sub(SHOWN_AGAIN_AMONG);
        let mut rows = (last..self.list.item_count()).filter_map(|ix| self.item_at(ix, cx));
        let Some((item, place)) = rows.find(|(item, _)| item.key() == key) else {
            return;
        };
        let height = Shape::of(&item).gap_after(place.before) + sheet::ENTRY;
        self.hold.measured.borrow_mut().heights.insert(key, height);
    }

    fn least_height(&self, ix: usize, key: EventId, cx: &App) -> Option<Pixels> {
        if !self.hold.frame.at_the_end {
            let last = self.hold.last.get().filter(|(last, _)| *last == key);
            return last.map(|(_, height)| height);
        }
        let anchor = self.hold.anchor?;
        let free = self.hold.measured.borrow().bottom - anchor.top;
        let mut above = px(0.);
        let mut at = (ix, key);
        while at.1 != anchor.key {
            if above >= free || ix - at.0 >= MOST_BETWEEN {
                return None;
            }
            let before = at.0.checked_sub(1)?;
            let (item, _) = self.item_at(before, cx)?;
            at = (before, item.key());
            let measured = self.hold.measured.borrow();
            above += measured.heights.get(&at.1).copied().unwrap_or_default();
        }
        let room = (free - above).max(px(0.));
        let height = room + self.pushes_by(key, room, cx) + self.room_to_settle();
        self.hold.last.set(Some((key, height)));
        Some(height)
    }

    pub(super) fn held(&self, ix: usize, item: &TimelineItem, body: AnyElement, cx: &App) -> Div {
        let key = item.key();
        let measured = self.hold.measured.clone();
        let own = div().relative().w_full().child(body).child(
            canvas(
                move |bounds, _, _| {
                    let mut measured = measured.borrow_mut();
                    measured.heights.insert(key, bounds.size.height);
                },
                |_, (), _, _| {},
            )
            .absolute()
            .inset_0(),
        );
        if ix + 1 < self.hold.frame.entries {
            return own;
        }
        div()
            .w_full()
            .pb(space::S6)
            .when_some(self.least_height(ix, key, cx), Div::min_h)
            .child(own)
    }

    pub(super) fn foot_of(&self, ix: usize, key: EventId) -> Option<(Pixels, Pixels)> {
        let row = self.list.bounds_for_item(ix)?;
        let height = self.hold.measured.borrow().heights.get(&key).copied()?;
        Some((row.top() + height, height))
    }

    pub(super) fn remember_the_top(&self, cx: &App) {
        let ix = self.list.logical_scroll_top().item_ix;
        let seen =
            self.list
                .bounds_for_item(ix)
                .zip(self.item_at(ix, cx))
                .map(|(row, (item, _))| Stand {
                    key: item.key(),
                    top: row.top(),
                });
        self.hold.measured.borrow_mut().seen = seen;
    }

    pub(super) fn measured_feed(&self) -> impl IntoElement + use<> {
        let measured = self.hold.measured.clone();
        canvas(
            move |bounds, _, _| measured.borrow_mut().bottom = bounds.bottom(),
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0()
    }

    pub(super) fn measured_island(&self) -> impl IntoElement + use<> {
        let measured = self.hold.measured.clone();
        canvas(
            move |bounds, _, _| measured.borrow_mut().island = bounds.size.height,
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0()
    }

    pub(super) fn measured_foot(&self) -> impl IntoElement + use<> {
        let measured = self.hold.measured.clone();
        canvas(
            move |bounds, _, _| measured.borrow_mut().foot = Some(bounds.size.height),
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0()
    }
}
