use ade_core::{EventId, TimelineItem};
use gpui_kit::{App, ListOffset, Pixels, Window, px};

use super::super::SessionView;
use super::super::items::Shape;
use super::Held;
use crate::theme::layout;
use crate::tokens::{size, space};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Head {
    #[default]
    Unseen,
    Sought,
    Shown,
    Left,
}

impl Held {
    fn is_measured_in_its_room(&self) -> bool {
        let measured = self.measured.get();
        measured.card > px(0.) && measured.room == self.room
    }

    fn is_answered_out_of_sight(&self, is_seen: bool, window: &Window, cx: &App) -> bool {
        if is_seen {
            return self.wider.contains_focused(window, cx);
        }
        let is_read = self.reading.focus.is_focused(window) || self.card.is_focused(window);
        self.card.contains_focused(window, cx) && !is_read
    }

    fn outgrows(&self, feed: Pixels) -> bool {
        let is_least = self.room <= size::ASKED_LEAST.px();
        let without_its_air = self.measured.get().card - space::S4;
        !self.whole && !self.says && is_least && without_its_air > feed - space::S6
    }
}

impl SessionView {
    fn waiting_requests(&self, cx: &App) -> Vec<(usize, EventId)> {
        let state = self.cockpit.read(cx).state();
        let timeline = self.shown.and_then(|session| state.timeline(session));
        let items = timeline.map(|timeline| timeline.items().iter().enumerate());
        let items = items.into_iter().flatten();
        items
            .filter(|(_, item)| matches!(item, TimelineItem::Permission(_)) && item.awaits_user())
            .map(|(row, item)| (row, item.key()))
            .collect()
    }

    pub(in super::super) fn may_lie_under_the_foot(&self, card: EventId) -> Pixels {
        match self.cards.get(card).map(|held| held.head.get()) {
            Some(Head::Shown) => space::S5 + size::ROW_LG * 2.,
            _ => layout::HAIRLINE,
        }
    }

    pub(in super::super) fn stands_on_who_asks(&self, cx: &App) -> bool {
        let last = self.waiting_requests(cx).pop();
        last.is_some_and(|(row, card)| row + 1 == self.list.item_count() && self.stood_on(card))
    }

    pub(super) fn stood_on(&self, card: EventId) -> bool {
        let is_shown = self.cards.get(card).map(|held| held.head.get()) == Some(Head::Shown);
        is_shown && self.list.logical_scroll_top().item_ix + 1 == self.list.item_count()
    }

    fn follows_the_keyboard_to_the_answers(&mut self, window: &Window, cx: &App) {
        for (row, card) in self.waiting_requests(cx) {
            let Some(held) = self.cards.get(card) else {
                continue;
            };
            let is_seen = self.cards.is_seen(card) == Some(true);
            let is_answered = held.is_answered_out_of_sight(is_seen, window, cx);
            match held.head.get() {
                Head::Shown if is_answered && self.lies_under_the_foot(row, card) => {
                    held.head.set(Head::Left);
                    self.goes_to_the_end();
                }
                Head::Left if held.reading.focus.is_focused(window) => held.head.set(Head::Sought),
                _ => {}
            }
        }
    }

    fn lies_under_the_foot(&self, row: usize, card: EventId) -> bool {
        let view = self.list.viewport_bounds();
        let is_last = row + 1 == self.list.item_count();
        let foot = self.foot_of(row, card).map(|(foot, _)| foot - space::S5);
        is_last && foot.is_some_and(|foot| foot > view.bottom())
    }

    pub(in super::super) fn shows_who_asks(&mut self, window: &Window, cx: &App) {
        self.follows_the_keyboard_to_the_answers(window, cx);
        let feed = self.feed.get();
        let follows = self.follows_the_end();
        let last = self.list.item_count().checked_sub(1);
        for (row, card) in self.waiting_requests(cx) {
            let Some(held) = self.cards.get(card) else {
                continue;
            };
            if !held.is_measured_in_its_room() {
                continue;
            }
            let stands_at_the_end = follows && Some(row) == last;
            let is_looked_at = match held.head.get() {
                Head::Unseen => stands_at_the_end,
                Head::Sought => true,
                Head::Shown | Head::Left => false,
            };
            if !is_looked_at {
                continue;
            }
            if !held.outgrows(feed) {
                held.head.set(Head::Unseen);
                continue;
            }
            held.head.set(Head::Shown);
            let under = held.measured.get().card - space::S5 - feed;
            let gives_way = under.clamp(px(0.), space::S4 - space::S1);
            let before = self.item_at(row, cx).and_then(|(_, place)| place.before);
            self.goes_elsewhere();
            self.list.scroll_to(ListOffset {
                item_ix: row,
                offset_in_item: Shape::Card.gap_after(before) + gives_way,
            });
        }
    }
}
