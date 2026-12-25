use ade_core::EventId;
use chrono::{DateTime, Utc};
use gpui_kit::{App, Context, ListOffset, Pixels};

use super::SessionView;
use crate::cockpit::Back;

const NEAR_THE_TOP: usize = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place {
    Block(EventId),
    Drawing(EventId),
    Found(EventId, DateTime<Utc>),
    Beginning,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Sought {
    place: Place,
    is_asked: bool,
}

impl SessionView {
    pub(super) fn wants_earlier(&self, cx: &App) -> bool {
        let Some(session) = self.shown else {
            return false;
        };
        let top = self.list.logical_scroll_top().item_ix;
        let cockpit = self.cockpit.read(cx);
        top < NEAR_THE_TOP
            && !self.list.is_scrollbar_dragging()
            && self.list.bounds_for_item(top).is_some()
            && cockpit.has_earlier(session)
            && !cockpit.is_reading_earlier(session)
    }

    pub(super) fn read_earlier(&mut self, cx: &mut Context<Self>) {
        self.ask_for(Back::OnePage, cx);
    }

    fn ask_for(&mut self, back: Back, cx: &mut Context<Self>) -> bool {
        let Some(session) = self.shown else {
            return false;
        };
        self.cockpit
            .update(cx, |cockpit, cx| cockpit.read_earlier(session, back, cx))
    }

    pub(super) fn seek(&mut self, place: Place, cx: &mut Context<Self>) -> bool {
        let cockpit = self.cockpit.read(cx);
        if !self.shown.is_some_and(|shown| cockpit.has_earlier(shown)) {
            return false;
        }
        let back = match place {
            Place::Block(key) | Place::Drawing(key) | Place::Found(key, _) => Back::To(key),
            Place::Beginning => Back::ToTheBeginning,
        };
        let is_asked = self.ask_for(back, cx);
        self.sought = Some(Sought { place, is_asked });
        true
    }

    pub(super) fn show_what_was_before(&mut self, cx: &mut Context<Self>) {
        let (rows, trimmed) = self.timeline_extent(cx);
        let known = self.list.item_count();
        self.trimmed = trimmed;
        self.steady.shifts(&self.list, |list| {
            match rows.checked_sub(known) {
                Some(added) => list.splice(0..0, added),
                None => list.splice(0..known - rows, 0),
            }
            list.remeasure_items(0..rows);
        });
        let Some(sought) = self.sought.take() else {
            return;
        };
        match (sought.place, sought.is_asked) {
            (place, false) => {
                self.seek(place, cx);
            }
            (Place::Block(key), true) => {
                self.go_to(key, cx);
            }
            (Place::Drawing(key), true) => self.lead_to(key, cx),
            (Place::Found(event, at), true) => self.arrive_at(event, at, cx),
            (Place::Beginning, true) => self.go_to_the_beginning(cx),
        }
    }

    fn go_to_the_beginning(&mut self, cx: &mut Context<Self>) {
        self.goes_elsewhere();
        self.list.scroll_to(ListOffset {
            item_ix: 0,
            offset_in_item: Pixels::ZERO,
        });
        self.stand_on_the_first_stop(cx);
        cx.notify();
    }
}
