mod anew;
mod edge;
mod path;

pub use anew::{Words, said_anew};
pub use edge::{Edge, closing_since, left, opened, turned_at, words_shown};
pub use path::down_and_across;

use std::collections::HashMap;
use std::hash::Hash;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui_kit::base::{MotionReveal, Transition};
use gpui_kit::prelude::*;
use gpui_kit::{
    Animation, AnimationExt, AnyElement, App, Div, ElementId, Hsla, Pixels, Window, div,
};

use crate::tokens::motion::{self, OPENS};
use crate::tokens::{ease_out, space};

pub(crate) fn child(id: &ElementId, name: &'static str) -> ElementId {
    ElementId::NamedChild(Arc::new(id.clone()), name.into())
}

pub fn now(cx: &App) -> Instant {
    cx.background_executor().now()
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

pub fn glides() -> Transition {
    Transition::new(OPENS).ease(|share| opened(OPENS.mul_f32(share)))
}

pub fn come(passed: Duration) -> f32 {
    ease_out(passed.as_secs_f32() / motion::WORDS_COME.as_secs_f32())
}

pub fn risen<E: Styled>(element: E, shown: f32) -> E {
    element
        .relative()
        .opacity(shown)
        .top(space::S1 * (1.0 - shown))
}

pub fn entering(element: impl IntoElement, id: ElementId, cx: &App) -> AnyElement {
    let body = div().w_full().child(element);
    entering_in(motion::WORDS_COME, body, id, cx)
}

pub fn eased(length: Duration) -> Animation {
    Animation::new(length).with_easing(ease_out)
}

pub fn entering_in(length: Duration, body: Div, id: ElementId, cx: &App) -> AnyElement {
    if cx.reduce_motion() {
        return body.relative().into_any_element();
    }
    body.with_animation(id, eased(length), risen)
        .into_any_element()
}

#[derive(Clone)]
pub struct Reveal {
    id: ElementId,
    edge: Edge,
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
            edge: Edge::shown(open, since, window, cx),
            open,
        }
    }

    pub fn shown(&self) -> bool {
        self.open || self.edge.opened > 0.0
    }

    fn inked(&self, body: impl IntoElement) -> AnyElement {
        if self.edge.words >= 1.0 {
            return body.into_any_element();
        }
        let body = div().w_full().opacity(self.edge.words).child(body);
        body.into_any_element()
    }

    pub fn clip(self, body: impl IntoElement, natural: Pixels) -> AnyElement {
        if self.edge == Edge::WHOLE {
            return body.into_any_element();
        }
        div()
            .w_full()
            .overflow_hidden()
            .h(natural * self.edge.opened)
            .child(self.inked(body))
            .into_any_element()
    }

    pub fn wrap(self, body: impl IntoElement) -> AnyElement {
        let body = self.inked(body);
        MotionReveal::new(self.id, self.edge.opened, body).into_any_element()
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
    pub fn turn(&mut self, key: K, open: bool, cx: &App) {
        let at = now(cx);
        let since = turned_at(open, self.since(key), at);
        self.at
            .retain(|_, since| at.saturating_duration_since(*since) < OPENS);
        self.at.insert(key, since);
    }

    pub fn moving(&self, cx: &App) -> bool {
        let now = now(cx);
        !cx.reduce_motion()
            && self
                .at
                .values()
                .any(|since| now.saturating_duration_since(*since) < OPENS)
    }

    pub fn moves(&self, key: K, cx: &App) -> bool {
        let passed = |since| now(cx).saturating_duration_since(since);
        self.since(key).is_some_and(|since| passed(since) < OPENS)
    }

    pub fn since(&self, key: K) -> Option<Instant> {
        self.at.get(&key).copied()
    }
}
