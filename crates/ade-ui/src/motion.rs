use std::sync::Arc;

use gpui_kit::base::{MotionReveal, Transition, transition};
use gpui_kit::prelude::*;
use gpui_kit::{
    Animation, AnimationExt, AnyElement, App, ElementId, Hsla, Pixels, Window, div, px,
};

use crate::tokens::{ease_out, motion};

fn child(id: &ElementId, name: &'static str) -> ElementId {
    ElementId::NamedChild(Arc::new(id.clone()), name.into())
}

pub fn hover_fill(
    id: &ElementId,
    fill: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> (Hsla, impl Fn(&bool, &mut Window, &mut App) + 'static) {
    let hovered = window.use_keyed_state(child(id, "hovered"), cx, |_, _| false);
    let target = if *hovered.read(cx) {
        fill
    } else {
        fill.opacity(0.0)
    };
    let shown = transition(
        (id.clone(), "hover"),
        target,
        Transition::new(motion::FAST),
        window,
        cx,
    );
    let track = move |now: &bool, _: &mut Window, cx: &mut App| {
        hovered.update(cx, |hovered, cx| {
            if *hovered != *now {
                *hovered = *now;
                cx.notify();
            }
        });
    };
    (shown, track)
}

pub fn entering(element: impl IntoElement, id: ElementId, cx: &App) -> AnyElement {
    let body = div().w_full().relative().child(element);
    if cx.reduce_motion() {
        return body.into_any_element();
    }
    body.with_animation(
        id,
        Animation::new(motion::BASE).with_easing(ease_out),
        |body, shown| body.opacity(shown).top(px(motion::SLIDE * (1.0 - shown))),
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

pub fn reveal(id: &ElementId, open: bool, window: &mut Window, cx: &mut App) -> Reveal {
    let progress = transition(
        (id.clone(), "open"),
        if open { 1.0_f32 } else { 0.0 },
        Transition::new(motion::BASE),
        window,
        cx,
    );
    Reveal {
        id: child(id, "reveal"),
        progress,
        open,
    }
}
