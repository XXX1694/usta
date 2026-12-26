use std::time::Instant;

use ade_core::{EventId, Timeline, TimelineItem};
use chrono::{DateTime, Utc};
use gpui_kit::component::ActiveTheme;
use gpui_kit::{App, Context, Hsla, Window};

use super::SessionView;
use super::pages::Place;
use crate::fill;
use crate::motion::now;
use crate::tokens::{mix, motion};

#[derive(Default)]
pub(super) struct Found {
    lit: Option<(EventId, Instant)>,
}

fn row_with(timeline: &Timeline, event: EventId) -> Option<EventId> {
    let row = timeline.row_of(event)?;
    timeline.items().get(row).map(TimelineItem::key)
}

fn last_before(timeline: &Timeline, at: DateTime<Utc>) -> Option<EventId> {
    let mut rows = timeline.items().iter().rev().map(TimelineItem::key);
    rows.find(|key| {
        let event = timeline.event(*key);
        event.is_some_and(|event| event.started_at <= at)
    })
}

impl SessionView {
    pub(super) fn go_where_it_was_found(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let cockpit = self.cockpit.read(cx);
        let Some(place) = self.shown.and_then(|shown| cockpit.bound_for(shown)) else {
            return;
        };
        let timeline = cockpit.state().timeline(place.session);
        if timeline.is_none_or(Timeline::is_empty) {
            return;
        }
        self.cockpit.update(cx, |cockpit, _| cockpit.arrives());
        window.focus(self.walk.focus(), cx);
        self.arrive_at(place.event, place.at, cx);
    }

    pub(super) fn arrive_at(&mut self, event: EventId, at: DateTime<Utc>, cx: &mut Context<Self>) {
        let state = self.cockpit.read(cx).state();
        let Some(timeline) = self.shown.and_then(|shown| state.timeline(shown)) else {
            return;
        };
        let row = row_with(timeline, event);
        let first = timeline.begins_with();
        let is_before = first.is_some_and(|first| at < first.started_at);
        let near = last_before(timeline, at);
        if row.is_none() && is_before && self.seek(Place::Found(event, at), cx) {
            return;
        }
        if let Some(key) = row.or(near)
            && self.go_to(key, cx)
        {
            self.light(key, cx);
        }
    }

    pub(super) fn light(&mut self, key: EventId, cx: &mut Context<Self>) {
        self.found.lit = Some((key, now(cx)));
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(motion::FOUND).await;
            this.update(cx, |_, cx| cx.notify()).ok();
        })
        .detach();
        cx.notify();
    }

    pub(super) fn lit(&self, key: EventId, window: &Window, cx: &App) -> Option<Hsla> {
        let (_, since) = self.found.lit.filter(|(lit, _)| *lit == key)?;
        let stood = now(cx).saturating_duration_since(since);
        let Some(goes) = stood.checked_sub(motion::FOUND) else {
            return Some(fill::hover(cx));
        };
        if goes >= motion::FAST || cx.reduce_motion() {
            return None;
        }
        window.request_animation_frame();
        let left = 1. - goes.as_secs_f32() / motion::FAST.as_secs_f32();
        Some(mix(cx.theme().background, fill::hover(cx), left))
    }
}
