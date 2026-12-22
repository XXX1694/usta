use std::sync::Arc;

use ade_core::{EventId, TimelineItem, TraceEvent};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, Context, KeyDownEvent, Pixels, Role, TestSupportExt, Window, div,
};

use super::SessionView;
use super::items::body_of;
use super::prompt;
use crate::detail::has_detail;
use crate::focus::overshoot;
use crate::ids;
use crate::tokens::{size, space};

const FEED: &str = "Conversation";
const PAGE: f32 = 0.85;

pub(super) fn opens(events: &[Arc<TraceEvent>]) -> bool {
    events.len() > 1 || events.iter().any(|event| has_detail(event))
}

fn is_stop(item: &TimelineItem) -> bool {
    match item {
        TimelineItem::Row(row) => opens(row.events()),
        TimelineItem::Gate(event) | TimelineItem::Error(event) => {
            opens(std::slice::from_ref(event))
        }
        TimelineItem::Prompt(event) => prompt::folds(body_of(event)),
        TimelineItem::Subagent(_) => true,
        TimelineItem::Text(_) | TimelineItem::Permission(_) | TimelineItem::Question(_) => false,
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Stop {
    ix: usize,
    key: EventId,
}

impl SessionView {
    pub fn feed_stop(&self) -> Option<EventId> {
        self.walk.here()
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
            if !is_stop(item) {
                continue;
            }
            let key = item.key();
            stops.push(Stop { ix, key });
            if let TimelineItem::Subagent(subagent) = item
                && self.is_expanded(key)
            {
                let steps = subagent.items().iter().filter(|step| is_stop(step));
                stops.extend(steps.map(|step| Stop {
                    ix,
                    key: step.key(),
                }));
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

    pub(super) fn rings(&self, key: EventId, window: &Window) -> bool {
        self.walk.is_here(key) && self.walk.is_focused(window) && window.last_input_was_keyboard()
    }

    pub(super) fn sighted(&self, key: EventId) -> Option<impl IntoElement + use<>> {
        let list = self.list.clone();
        self.walk.is_here(key).then(|| {
            self.walk.sight(move |row, window, cx| {
                let list = list.clone();
                window.defer(cx, move |window, _| {
                    let mut view = list.viewport_bounds();
                    view.origin.y += space::S4;
                    view.size.height -= space::S4 * 2.;
                    let by = overshoot(row, view);
                    if by != Pixels::ZERO {
                        list.scroll_by(by);
                        window.refresh();
                    }
                });
            })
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
            .aria_label(FEED)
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
            "escape" => self.focus_composer(window, cx),
            "pageup" => self.list.scroll_by(-page),
            "pagedown" => self.list.scroll_by(page),
            "enter" | "space" if !event.is_held => self.press_here(here, cx),
            "right" => self.press_here(here.filter(|stop| !self.is_expanded(stop.key)), cx),
            "left" => match here {
                Some(stop) if self.is_expanded(stop.key) => self.press_here(here, cx),
                Some(stop) => self.go_to_block(stop, &stops),
                None => {}
            },
            key @ ("up" | "down" | "home" | "end") => self.step_to(key, here, &stops),
            _ => return false,
        }
        true
    }

    fn press_here(&mut self, here: Option<Stop>, cx: &mut Context<Self>) {
        if let Some(Stop { ix, key }) = here {
            self.toggle(key, ix, cx);
            self.walk.go(key);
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
                self.list.pause_following_tail();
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
                self.list.pause_following_tail();
                self.list.scroll_to_reveal_item(0);
            }
            "end" => self.list.scroll_to_end(),
            "up" => self.list.scroll_by(-size::ROW_TWO),
            _ => self.list.scroll_by(size::ROW_TWO),
        }
    }
}
