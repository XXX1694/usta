use std::collections::HashMap;
use std::hash::Hash;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui_kit::base::MotionReveal;
use gpui_kit::prelude::*;
use gpui_kit::{Animation, AnimationExt, AnyElement, App, ElementId, Hsla, Pixels, Window, div};

use crate::tokens::{ease_out, motion};

fn child(id: &ElementId, name: &'static str) -> ElementId {
    ElementId::NamedChild(Arc::new(id.clone()), name.into())
}

pub fn now(cx: &App) -> Instant {
    cx.background_executor().now()
}

pub fn ticker(length: Duration) -> Animation {
    let steps = length.as_millis() / motion::STEP.as_millis().max(1);
    Animation::new(length)
        .repeat_synced()
        .with_steps(usize::try_from(steps).unwrap_or(1).max(1))
}

pub fn progress(
    on: bool,
    since: Option<Instant>,
    length: Duration,
    window: &Window,
    cx: &App,
) -> f32 {
    let settled = if on { 1.0 } else { 0.0 };
    let Some(since) = since else {
        return settled;
    };
    let elapsed = now(cx).saturating_duration_since(since);
    if cx.reduce_motion() || elapsed >= length {
        return settled;
    }
    window.request_animation_frame();
    let eased = ease_out(elapsed.as_secs_f32() / length.as_secs_f32());
    if on { eased } else { 1.0 - eased }
}

#[derive(Clone, Copy, Default)]
struct Hover {
    on: bool,
    since: Option<Instant>,
}

pub fn hovering(
    id: &ElementId,
    window: &mut Window,
    cx: &mut App,
) -> (f32, impl Fn(&bool, &mut Window, &mut App) + 'static) {
    let state = window.use_keyed_state(child(id, "hovered"), cx, |_, _| Hover::default());
    let Hover { on, since } = *state.read(cx);
    let share = progress(on, since, motion::FAST, window, cx);
    let track = move |now_on: &bool, _: &mut Window, cx: &mut App| {
        let at = now(cx);
        state.update(cx, |hover, cx| {
            if hover.on != *now_on {
                *hover = Hover {
                    on: *now_on,
                    since: Some(at),
                };
                cx.notify();
            }
        });
    };
    (share, track)
}

pub fn hover_fill(
    id: &ElementId,
    fill: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> (Hsla, impl Fn(&bool, &mut Window, &mut App) + 'static) {
    let (share, track) = hovering(id, window, cx);
    (fill.opacity(share), track)
}

pub fn entering(element: impl IntoElement, id: ElementId, cx: &App) -> AnyElement {
    let body = div().w_full().relative().child(element);
    if cx.reduce_motion() {
        return body.into_any_element();
    }
    body.with_animation(
        id,
        Animation::new(motion::BASE).with_easing(ease_out),
        |body, shown| body.opacity(shown),
    )
    .into_any_element()
}

#[derive(Clone)]
pub struct Reveal {
    id: ElementId,
    progress: f32,
    open: bool,
}

impl Reveal {
    pub fn new(
        id: &ElementId,
        open: bool,
        since: Option<Instant>,
        window: &Window,
        cx: &App,
    ) -> Self {
        Self {
            id: child(id, "reveal"),
            progress: progress(open, since, motion::BASE, window, cx),
            open,
        }
    }

    pub fn progress(&self) -> f32 {
        self.progress
    }

    pub fn shown(&self) -> bool {
        self.open || self.progress > 0.0
    }

    pub fn clip(self, body: impl IntoElement, natural: Pixels) -> AnyElement {
        if self.open && self.progress >= 1.0 {
            return body.into_any_element();
        }
        div()
            .w_full()
            .overflow_hidden()
            .h(natural * self.progress)
            .child(body)
            .into_any_element()
    }

    pub fn wrap(self, body: impl IntoElement) -> AnyElement {
        MotionReveal::new(self.id, self.progress, body.into_any_element()).into_any_element()
    }
}

pub struct Toggles<K> {
    at: HashMap<K, Instant>,
}

impl<K> Default for Toggles<K> {
    fn default() -> Self {
        Self { at: HashMap::new() }
    }
}

impl<K: Hash + Eq + Copy> Toggles<K> {
    pub fn mark(&mut self, key: K, cx: &App) {
        let at = now(cx);
        self.at
            .retain(|_, since| at.saturating_duration_since(*since) < motion::BASE);
        self.at.insert(key, at);
    }

    pub fn moving(&self, cx: &App) -> bool {
        let now = now(cx);
        !cx.reduce_motion()
            && self
                .at
                .values()
                .any(|since| now.saturating_duration_since(*since) < motion::BASE)
    }

    pub fn since(&self, key: K) -> Option<Instant> {
        self.at.get(&key).copied()
    }
}
