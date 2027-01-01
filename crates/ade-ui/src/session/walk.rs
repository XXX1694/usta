use std::sync::Arc;

use ade_core::{EventId, RowKind, TimelineItem, TraceEvent};
use ade_words as say;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, Context, KeyDownEvent, Pixels, Role, TestSupportExt, Window, div,
};

use super::SessionView;
use super::crew::Part;
use super::items::body_of;
use super::pages::Place;
use super::prompt;
use crate::cockpit::is_said_by_usta;
use crate::detail::has_detail;
use crate::ids;
use crate::tokens::{size, space};

const PAGE: f32 = 0.85;

pub(super) fn opens(events: &[Arc<TraceEvent>]) -> bool {
    events.len() > 1 || events.iter().any(|event| has_detail(event))
}

fn is_stop(item: &TimelineItem) -> bool {
    match item {
        TimelineItem::Row(row) => {
            let leads = [RowKind::Board, RowKind::Redrawn, RowKind::Return];
            leads.contains(&row.kind()) || opens(row.events())
        }
        TimelineItem::Gate(event) | TimelineItem::Error(event) => {
            opens(std::slice::from_ref(event))
        }
        TimelineItem::Prompt(event) => prompt::folds(body_of(event)),
        TimelineItem::Subagent(_) | TimelineItem::Drawing(_) => true,
        TimelineItem::Text(_) | TimelineItem::Permission(_) | TimelineItem::Question(_) => false,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Spot {
    One(EventId),
    Crew(EventId),
}

impl From<EventId> for Spot {
    fn from(key: EventId) -> Self {
        Spot::One(key)
    }
}

impl Spot {
    fn key(self) -> EventId {
        match self {
            Spot::One(key) | Spot::Crew(key) => key,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Stop {
    ix: usize,
    key: Spot,
}

impl SessionView {
    pub fn feed_stop(&self) -> Option<EventId> {
        self.walk.here().map(Spot::key)
    }

    fn feed_stops(&self, cx: &App) -> Vec<Stop> {
        let Some(timeline) = self
            .shown
            .and_then(|session| self.cockpit.read(cx).state().timeline(session))
        else {
            return Vec::new();
        };
        let mut stops = Vec::new();
        for (ix, item) in timeline.items().iter().enumerate() {
            let is_said = matches!(item, TimelineItem::Prompt(it) if !is_said_by_usta(it));
            if !is_stop(item) && !is_said {
                continue;
            }
            let TimelineItem::Subagent(_) = item else {
                let key = item.key().into();
                stops.push(Stop { ix, key });
                continue;
            };
            let Some(Part::Leads(crew)) = self.crew_at(ix, cx) else {
                continue;
            };
            let lead = crew.first().map_or(item.key(), |member| member.key());
            if crew.len() > 1 {
                let key = Spot::Crew(lead);
                stops.push(Stop { ix, key });
                if !self.is_crew_open(lead) {
                    continue;
                }
            }
            for member in crew {
                let key = member.key();
                stops.push(Stop {
                    ix,
                    key: key.into(),
                });
                if self.is_expanded(key) {
                    let steps = self.heard_of(&member, cx);
                    let steps = steps.iter().filter(|step| is_stop(step));
                    stops.extend(steps.map(|step| Stop {
                        ix,
                        key: step.key().into(),
                    }));
                }
            }
        }
        stops
    }

    fn feed_view(&self) -> Bounds<Pixels> {
        let mut view = self.list.viewport_bounds();
        view.origin.y += space::S4;
        view.size.height -= space::S4 * 2.;
        view
    }

    fn is_in_sight(&self, ix: usize) -> bool {
        let view = self.feed_view();
        self.list
            .bounds_for_item(ix)
            .is_some_and(|item| item.top() < view.bottom() && item.bottom() > view.top())
    }

    pub(super) fn step_into_feed(&mut self, window: &Window, cx: &App) {
        if self.step_into_calls(window) {
            return;
        }
        let on = self.walk.is_focused(window);
        let entered = on && !std::mem::replace(&mut self.walking, on);
        if !on {
            return;
        }
        let stops = self.feed_stops(cx);
        let left_at = stops
            .iter()
            .find(|stop| self.walk.is_here(stop.key))
            .is_some_and(|stop| self.is_in_sight(stop.ix));
        let nearest = stops
            .iter()
            .rev()
            .find(|stop| self.is_in_sight(stop.ix))
            .or(stops.last())
            .map(|stop| stop.key);
        self.walk
            .lay(stops.iter().map(|stop| stop.key).collect(), None, true);
        if let Some(nearest) = nearest.filter(|_| entered && !left_at) {
            self.walk.go(nearest);
        }
    }

    pub(super) fn rings(&self, key: impl Into<Spot>, window: &Window) -> bool {
        self.walk.is_here(key.into()) && self.walk.is_focused(window)
    }

    pub(super) fn sighted(&self, key: impl Into<Spot>) -> Option<AnyElement> {
        if !self.walk.is_here(key.into()) {
            return None;
        }
        Some(match self.calls_scroll() {
            Some(scroll) => self.walk.sight_in(scroll).into_any_element(),
            None => {
                let sight = self.walk.sight_in_list(&self.list, space::S4, space::S4);
                sight.into_any_element()
            }
        })
    }

    pub(super) fn feed_keys(&self, cx: &Context<Self>) -> AnyElement {
        div()
            .id(ids::FEED_KEYS)
            .absolute()
            .top_0()
            .left_0()
            .size_0()
            .role(Role::List)
            .aria_label(say::session::conversation())
            .on_key_down(cx.listener(|view, event, window, cx| {
                if view.feed_key(event, window, cx) {
                    cx.stop_propagation();
                    cx.notify();
                }
            }))
            .test_support()
            .track_focus(self.walk.focus())
            .into_any_element()
    }

    fn feed_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if event.keystroke.modifiers.modified() {
            return false;
        }
        let stops = self.feed_stops(cx);
        self.walk
            .lay(stops.iter().map(|stop| stop.key).collect(), None, true);
        let here = stops
            .iter()
            .copied()
            .find(|stop| self.walk.is_here(stop.key));
        let page = self.list.viewport_bounds().size.height * PAGE;
        match event.keystroke.key.as_str() {
            "escape" if self.finds_no_more(window, cx) => {}
            "escape" => self.focus_composer(window, cx),
            "pageup" => {
                self.goes_elsewhere();
                self.steady.rolls(&self.list, page);
            }
            "pagedown" => self.steady.rolls(&self.list, -page),
            "enter" | "space" if !event.is_held => self.press_here(here, window, cx),
            "right" => {
                let folded = here.filter(|stop| !self.is_unfolded(stop.key));
                self.press_here(folded, window, cx);
            }
            "left" => match here {
                Some(stop) if self.is_unfolded(stop.key) => self.press_here(here, window, cx),
                Some(stop) => self.go_to_block(stop, &stops),
                None => {}
            },
            key @ ("up" | "down" | "home" | "end") => {
                self.step_to(key, here, &stops);
                if key == "home" {
                    self.seek(Place::Beginning, cx);
                }
            }
            _ => return false,
        }
        true
    }

    fn press_here(&mut self, here: Option<Stop>, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(Stop { ix, key: spot }) = here {
            let Spot::One(key) = spot else {
                self.toggle_crew(spot.key(), ix, cx);
                self.walk.go(spot);
                return;
            };
            if self.open_the_board(key, cx) || self.open_the_drawing(key, window, cx) {
                return;
            }
            if self.is_a_short_message(key, cx) {
                return self.changes_a_message(key, window, cx);
            }
            if !self.is_a_message(key, cx) && self.opens_the_return(key, window, cx) {
                return;
            }
            self.toggle(key, ix, cx);
            self.walk.go(spot);
        }
    }

    pub(super) fn stand_on_the_first_stop(&mut self, cx: &App) {
        let stops = self.feed_stops(cx);
        let order: Vec<Spot> = stops.iter().map(|stop| stop.key).collect();
        let first = order.first().copied();
        self.walk.lay(order, None, true);
        if let Some(first) = first {
            self.walk.go(first);
        }
    }

    fn item_of<'a>(&self, key: EventId, cx: &'a App) -> Option<&'a TimelineItem> {
        let timeline = self.cockpit.read(cx).state().timeline(self.shown?)?;
        timeline.items().get(timeline.row_of(key)?)
    }

    fn is_a_message(&self, key: EventId, cx: &App) -> bool {
        matches!(self.item_of(key, cx), Some(TimelineItem::Prompt(_)))
    }

    fn is_a_short_message(&self, key: EventId, cx: &App) -> bool {
        self.is_a_message(key, cx) && !self.item_of(key, cx).is_some_and(is_stop)
    }

    fn is_unfolded(&self, spot: Spot) -> bool {
        match spot {
            Spot::One(key) => self.is_expanded(key),
            Spot::Crew(lead) => self.is_crew_open(lead),
        }
    }

    fn go_to_block(&mut self, step: Stop, stops: &[Stop]) {
        if let Some(block) = stops.iter().find(|stop| stop.ix == step.ix) {
            self.walk.go(block.key);
        }
    }

    fn step_to(&mut self, key: &str, from: Option<Stop>, stops: &[Stop]) {
        self.walk.step(key);
        let to = stops.iter().find(|stop| self.walk.is_here(stop.key));
        match to {
            Some(to) if Some(*to) != from => {
                self.goes_elsewhere();
                if !self.is_in_sight(to.ix) {
                    self.list.scroll_to_reveal_item(to.ix);
                }
            }
            _ => self.scroll_with(key),
        }
    }

    fn scroll_with(&mut self, key: &str) {
        match key {
            "home" => {
                self.goes_elsewhere();
                self.list.scroll_to_reveal_item(0);
            }
            "end" => self.goes_to_the_end(),
            "up" => {
                self.goes_elsewhere();
                self.steady.rolls(&self.list, size::ROW_TWO.px());
            }
            _ => self.steady.rolls(&self.list, (-size::ROW_TWO).px()),
        }
    }
}
