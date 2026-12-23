use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use ade_core::{EventId, TimelineItem};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, Pixels, canvas, div, px};

use super::SessionView;
use crate::tokens::{size, space};

const MOST_BETWEEN: usize = 200;

#[derive(Clone, Copy)]
struct Stand {
    key: EventId,
    top: Pixels,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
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
    feet: HashMap<Foot, Pixels>,
    foot: Option<Pixels>,
}

#[derive(Clone, Copy, Default)]
struct Frame {
    entries: usize,
    at_the_end: bool,
    bottom: Pixels,
}

#[derive(Default)]
pub(super) struct Hold {
    stands: Foot,
    frame: Frame,
    anchor: Option<Stand>,
    measured: Rc<RefCell<Measured>>,
    last: Cell<Option<(EventId, Pixels)>>,
}

impl Hold {
    fn foot_grows_by(&self) -> Pixels {
        let measured = self.measured.borrow();
        let known = measured.feet.get(&self.stands).copied();
        let next = match self.stands {
            Foot::Folded => known.or(Some(size::HEAD + space::S4)),
            Foot::Open | Foot::Noticed => known,
        };
        next.zip(measured.foot)
            .map_or(px(0.), |(next, was)| next - was)
    }
}

impl SessionView {
    pub fn foot_height(&self) -> Pixels {
        self.hold.measured.borrow().foot.unwrap_or_default()
    }

    pub(super) fn hold_the_text(&mut self) {
        if self.list.is_following_tail() {
            self.hold.anchor = self.hold.measured.borrow().seen;
        }
    }

    pub(super) fn stand_on(&mut self, foot: Foot) {
        if self.hold.stands != foot {
            self.hold_the_text();
            self.hold.stands = foot;
        }
    }

    pub(super) fn begin_frame(&mut self) {
        self.hold.frame = Frame {
            entries: self.list.item_count(),
            at_the_end: self.list.is_following_tail(),
            bottom: self.list.viewport_bounds().bottom(),
        };
    }

    fn least_height(&self, ix: usize, key: EventId, cx: &App) -> Option<Pixels> {
        if !self.hold.frame.at_the_end {
            let last = self.hold.last.get().filter(|(last, _)| *last == key);
            return last.map(|(_, height)| height);
        }
        let anchor = self.hold.anchor?;
        let bottom = self.hold.frame.bottom - self.hold.foot_grows_by();
        let free = bottom - anchor.top;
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
        let height = (free - above).max(px(0.));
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

    pub(super) fn measured_foot(&self) -> impl IntoElement + use<> {
        let (measured, foot) = (self.hold.measured.clone(), self.hold.stands);
        canvas(
            move |bounds, _, _| {
                let height = bounds.size.height;
                let mut measured = measured.borrow_mut();
                measured.foot = Some(height);
                measured.feet.insert(foot, height);
            },
            |_, (), _, _| {},
        )
        .absolute()
        .inset_0()
    }
}
