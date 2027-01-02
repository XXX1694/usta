use ade_core::{EventId, UserReply};
use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::Button;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, EventEmitter, FontWeight, ListOffset, Pixels, Window, div, px,
};

use super::SessionView;
use super::pages::Place;
use crate::cockpit::PanelTab;
use crate::fill;
use crate::ids;
use crate::team::measure::width_of;
use crate::tokens::{face, press, space};
use crate::widgets::ROW_GROUP;
use crate::words::Words as _;

const MOST_OF_A_CARD: f32 = 0.6;

pub struct CardsMoved;

impl EventEmitter<CardsMoved> for SessionView {}

impl SessionView {
    pub(super) fn way_to_the_team(&self, open: bool, cx: &Context<Self>) -> Option<AnyElement> {
        let cockpit = self.cockpit.read(cx);
        let is_in_sight = cockpit.panel_shown() && cockpit.panel_tab() == PanelTab::Team;
        cockpit.team().filter(|_| !is_in_sight)?;
        let button = Button::new(ids::SESSION_TEAM)
            .label(say::crew::show_the_team())
            .word(cx.theme().muted_foreground, cx)
            .on_click(cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.cockpit
                    .update(cx, |cockpit, cx| cockpit.show_the_team_it_called(cx));
            }));
        let ground = fill::hover(cx);
        let way = div().flex_none().child(button).when(!open, |way| {
            way.absolute()
                .right(space::S2)
                .pl(space::S2)
                .bg(ground)
                .invisible()
                .group_hover(ROW_GROUP, |way| way.visible())
        });
        Some(way.into_any_element())
    }

    pub(super) fn width_of_the_way(&self, window: &Window, cx: &App) -> Pixels {
        let words = say::crew::show_the_team();
        let words = width_of(words, face::BODY.px(), FontWeight::MEDIUM, window, cx);
        px(words) + press::PAD * 2.
    }

    pub fn go_to(&mut self, key: EventId, cx: &mut Context<Self>) -> bool {
        let state = self.cockpit.read(cx).state();
        let timeline = self.shown.and_then(|shown| state.timeline(shown));
        let place = timeline.and_then(|told| {
            let mut items = told.items().iter();
            items.position(|item| item.key() == key)
        });
        let Some(ix) = place else {
            return self.seek(Place::Block(key), cx);
        };
        if self.expanded.insert(key) {
            self.folds.turn(key, true, cx);
        }
        let ix = self.unfold_to(ix, cx);
        self.goes_elsewhere();
        self.list.remeasure_items(ix..ix + 1);
        self.list.scroll_to(ListOffset {
            item_ix: ix,
            offset_in_item: Pixels::ZERO,
        });
        self.walk.go(key.into());
        cx.notify();
        true
    }

    pub(crate) fn reach_card(
        &mut self,
        card: EventId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let asked = self.asked(cx).into_iter().find(|(_, key)| *key == card);
        let item = asked.and_then(|(row, _)| Some((row, self.item_at(row, cx)?.0)));
        if let Some((row, item)) = item {
            self.reach(row, &item, window, cx);
        }
    }

    pub fn shows_card(&self, card: EventId) -> bool {
        let seen = self.cards.is_seen(card);
        seen.unwrap_or_else(|| self.follows_the_end())
    }

    fn asked(&self, cx: &App) -> Vec<(usize, EventId)> {
        let state = self.cockpit.read(cx).state();
        let timeline = self.shown.and_then(|shown| state.timeline(shown));
        let items = timeline.into_iter().flat_map(|told| told.items());
        items
            .enumerate()
            .filter(|(_, item)| item.awaits_user())
            .map(|(row, item)| (row, item.key()))
            .collect()
    }

    fn sights(&self, cx: &App) -> Vec<(EventId, bool)> {
        if self.cards.is_empty() {
            return Vec::new();
        }
        let view = self.list.viewport_bounds();
        let is_seen = |(row, key): (usize, EventId)| {
            if self.stands_below(key) {
                return (key, true);
            }
            let foot = self.foot_of(row, key);
            let is_seen = foot.is_some_and(|(foot, height)| {
                let above = height.min(view.size.height) * MOST_OF_A_CARD;
                foot <= view.bottom() + self.may_lie_under_the_foot(key)
                    && foot - above >= view.top()
            });
            (key, is_seen)
        };
        let asked = self.asked(cx).into_iter();
        let held = asked.filter(|(_, card)| self.cards.holds(*card));
        held.map(is_seen).collect()
    }

    pub(super) fn cards_moved(&self, cx: &App) -> bool {
        let mut sights = self.sights(cx).into_iter();
        sights.any(|(card, seen)| self.cards.is_seen(card) != Some(seen))
    }

    pub(super) fn tell_of_the_cards(&self, cx: &mut Context<Self>) {
        for (card, seen) in self.sights(cx) {
            self.cards.saw(card, seen);
        }
        cx.emit(CardsMoved);
    }

    pub(crate) fn answer_from_beside(
        &mut self,
        card: EventId,
        reply: UserReply,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.reply(card, reply, window, cx);
    }
}
