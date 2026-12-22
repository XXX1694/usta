use crate::widgets::Idle as _;
use ade_core::{Effort, ModelChoice, SessionId};
use gpui_kit::base::{Transition, transition};
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::popover::Popover;
use gpui_kit::component::slider::{Slider, SliderEvent, SliderState};
use gpui_kit::prelude::*;
use gpui_kit::{
    Anchor, AnyElement, App, Context, Entity, KeyDownEvent, SharedString, TestSupportExt, Window,
    transparent_black,
};

use super::SessionView;
use super::controls::{Controls, Room};
use super::effort_face::{LABEL, face, notches};
use super::slash::Scale;
use crate::fill;
use crate::ids;
use crate::tokens::{motion, space};

const HINT: &str = "Change how hard Claude thinks: /effort";

fn level(view: &SessionView, session: SessionId, scale: Scale, cx: &App) -> Option<f32> {
    view.effort
        .preview
        .or_else(|| view.effort_of(session, cx))
        .map(|effort| scale.position(effort))
}

fn model_of(view: &SessionView, session: SessionId, cx: &App) -> Option<String> {
    view.cockpit
        .read(cx)
        .state()
        .session(session)
        .and_then(|session| session.model.clone())
}

fn animated(session: SessionId, target: f32, window: &mut Window, cx: &mut App) -> f32 {
    transition(
        ids::effort_level(session),
        target,
        Transition::new(motion::BASE),
        window,
        cx,
    )
}

pub(super) fn chip(
    state: &SessionView,
    controls: &Controls,
    window: &mut Window,
    cx: &mut Context<SessionView>,
) -> AnyElement {
    let session = controls.session.id;
    let view = controls.view.clone();
    let open = state.effort.open;
    let scale = Scale::of(model_of(state, session, cx).as_deref());
    let target = level(state, session, scale, cx);
    let position = target.map(|target| animated(session, target, window, cx));
    let label = target.map_or(LABEL, |at| scale.at(at).label());
    let lit = if controls.enabled {
        cx.theme().foreground
    } else {
        fill::idle(cx)
    };
    let trigger = Button::new(ids::COMPOSER_EFFORT)
        .ghost()
        .idle(cx, !controls.enabled)
        .tooltip(controls.hint(HINT))
        .child(notches(position, scale, lit, cx))
        .when(controls.room > Room::Tight, |button| {
            button.child(SharedString::from(label))
        });
    let opened = view.clone();
    let content_view = view.clone();
    Popover::new(ids::EFFORT_POPOVER)
        .anchor(Anchor::BottomLeft)
        .offset(space::S2)
        .open(open && controls.enabled)
        .track_focus(&state.effort.focus)
        .on_open_change(move |open, window, cx| {
            opened.update(cx, |view, cx| view.effort_opened(*open, window, cx));
        })
        .trigger(trigger)
        .content(move |_, window, cx| panel(&content_view, session, window, cx))
        .into_any_element()
}

fn panel(
    view: &Entity<SessionView>,
    session: SessionId,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let state = view.read(cx);
    let slider = state.effort.slider.clone();
    let focus = state.effort.focus.clone();
    let unsent =
        state.effort.preview.is_some() && state.effort.preview != state.effort_of(session, cx);
    let reported = model_of(state, session, cx);
    let scale = Scale::of(reported.as_deref());
    let model = reported
        .as_deref()
        .and_then(ModelChoice::named)
        .map(ModelChoice::label);
    let at = level(state, session, scale, cx).map(|target| animated(session, target, window, cx));
    let keys = view.clone();
    let pressed = view.clone();
    let overlay = Slider::new(&slider)
        .accessibility_label(LABEL)
        .w_full()
        .bg(transparent_black())
        .text_color(transparent_black())
        .into_any_element();
    face(at, unsent, model, Some(overlay), scale, cx)
        .id(ids::EFFORT_PANEL)
        .track_focus(&focus)
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            keys.update(cx, |view, cx| view.effort_key(event, session, window, cx));
        })
        .capture_any_mouse_down(move |_, _, cx| {
            pressed.update(cx, |view, _| view.effort.pointer = true);
        })
        .test_support()
        .into_any_element()
}

pub fn slider_state() -> SliderState {
    SliderState::new()
        .min(0.0)
        .max(Scale::FULL.last())
        .step(1.0)
        .default_value(Scale::FULL.position(Effort::Medium))
}

impl SessionView {
    pub(super) fn effort_opened(
        &mut self,
        open: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.effort.open = open;
        self.effort.pointer = false;
        if open {
            let start = self.shown.and_then(|session| self.effort_of(session, cx));
            let scale = self.effort_scale(cx);
            self.effort.preview = start;
            self.effort.slider.update(cx, |slider, cx| {
                slider.set_max(scale.last(), window, cx);
                if let Some(start) = start {
                    slider.set_value(scale.position(start), window, cx);
                }
            });
        } else {
            self.effort.preview = None;
        }
        cx.notify();
    }

    pub(super) fn effort_slid(&mut self, event: &SliderEvent, cx: &mut Context<Self>) {
        let (value, released) = match event {
            SliderEvent::Change(value) => (value.end(), false),
            SliderEvent::Release(value) => (value.end(), true),
        };
        self.effort.preview = Some(self.effort_scale(cx).at(value));
        if released && std::mem::take(&mut self.effort.pointer) {
            self.apply_effort(cx);
        }
        cx.notify();
    }

    fn effort_key(
        &mut self,
        event: &KeyDownEvent,
        session: SessionId,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let scale = self.effort_scale(cx);
        let current = self
            .effort
            .preview
            .or_else(|| self.effort_of(session, cx))
            .map(|effort| scale.position(effort));
        let step = |by: f32| current.unwrap_or(scale.position(Effort::Medium)) + by;
        let next = match event.keystroke.key.as_str() {
            "left" | "down" => step(-1.0),
            "right" | "up" => step(1.0),
            "home" => 0.0,
            "end" => scale.last(),
            "enter" => {
                self.apply_effort(cx);
                self.effort.close();
                cx.stop_propagation();
                cx.notify();
                return;
            }
            _ => return,
        };
        let effort = scale.at(next);
        self.effort.preview = Some(effort);
        self.effort.slider.update(cx, |slider, cx| {
            slider.set_value(scale.position(effort), window, cx);
        });
        cx.stop_propagation();
        cx.notify();
    }

    fn effort_scale(&self, cx: &App) -> Scale {
        let reported = self.shown.and_then(|session| model_of(self, session, cx));
        Scale::of(reported.as_deref())
    }

    fn apply_effort(&mut self, cx: &mut Context<Self>) {
        let (Some(session), Some(effort)) = (self.shown, self.effort.preview) else {
            return;
        };
        if self.effort_of(session, cx) != Some(effort) {
            self.pick_effort(session, effort, cx);
        }
    }
}
