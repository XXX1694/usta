use crate::widgets::{Idle as _, dot};
use ade_core::SessionId;
use gpui_kit::base::{Transition, transition};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::popover::Popover;
use gpui_kit::component::slider::{Slider, SliderEvent, SliderState};
use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    Anchor, AnyElement, App, Context, Div, Entity, FontWeight, KeyDownEvent, Pixels, SharedString,
    TestSupportExt, Window, div, relative, transparent_black,
};

use super::SessionView;
use super::controls::{Controls, Room};
use super::slash::{self, Effort};
use crate::ids;
use crate::tokens::{DIM_ALPHA, Type, mix, motion, size, space, width};

const LABEL: &str = "Effort";
const HINT: &str = "Change how hard Claude thinks: /effort";
const KEYS: &str = "← → to choose · Enter to apply";
const UNSENT: &str = "Not applied yet";
const TRACK_MIX: f32 = 0.3;

fn last() -> f32 {
    (Effort::ALL.len() - 1) as f32
}

fn level(view: &SessionView, session: SessionId) -> Option<f32> {
    view.effort_preview
        .or_else(|| view.effort_of(session))
        .map(|effort| effort.index() as f32)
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

pub fn notches(position: Option<f32>, cx: &App) -> Div {
    let theme = cx.theme();
    let empty = theme.muted_foreground.opacity(DIM_ALPHA);
    h_flex()
        .items_end()
        .gap(space::S0_5)
        .children(Effort::ALL.iter().enumerate().map(|(index, _)| {
            let share = position.map_or(0.0, |at| (at + 1.0 - index as f32).clamp(0.0, 1.0));
            div()
                .w(size::NOTCH)
                .h(size::NOTCH_LOW + size::NOTCH_RISE * index as f32)
                .rounded(size::NOTCH)
                .bg(mix(empty, theme.primary, share))
        }))
}

pub(super) fn chip(
    state: &SessionView,
    controls: &Controls,
    window: &mut Window,
    cx: &mut Context<SessionView>,
) -> AnyElement {
    let session = controls.session.id;
    let view = controls.view.clone();
    let open = state.effort_open;
    let target = level(state, session);
    let position = target.map(|target| animated(session, target, window, cx));
    let label = target.map_or(LABEL, |at| Effort::at(at).label());
    let trigger = Button::new(ids::COMPOSER_EFFORT)
        .ghost()
        .idle(cx, !controls.enabled)
        .tooltip(controls.hint(HINT))
        .child(notches(position, cx))
        .when(controls.room > Room::Tight, |button| {
            button.child(SharedString::from(label))
        });
    let opened = view.clone();
    let content_view = view.clone();
    Popover::new(ids::EFFORT_POPOVER)
        .anchor(Anchor::BottomLeft)
        .offset(space::S2)
        .open(open && controls.enabled)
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
    let slider = state.effort_slider.clone();
    let focus = state.effort_focus.clone();
    let unsent = state.effort_preview.is_some() && state.effort_preview != state.effort_of(session);
    let model = state
        .cockpit
        .read(cx)
        .state()
        .session(session)
        .and_then(|session| slash::current_model(session.model.as_deref()))
        .map(|model| model.label);
    let target = level(state, session).unwrap_or(Effort::Medium.index() as f32);
    let at = animated(session, target, window, cx);
    let keys = view.clone();
    let pressed = view.clone();
    let overlay = Slider::new(&slider)
        .accessibility_label(LABEL)
        .w_full()
        .bg(transparent_black())
        .text_color(transparent_black())
        .into_any_element();
    face(at, unsent, model, Some(overlay), cx)
        .id(ids::EFFORT_PANEL)
        .track_focus(&focus)
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            keys.update(cx, |view, cx| view.effort_key(event, session, window, cx));
        })
        .capture_any_mouse_down(move |_, _, cx| {
            pressed.update(cx, |view, _| view.effort_pointer = true);
        })
        .test_support()
        .into_any_element()
}

pub fn face(
    at: f32,
    unsent: bool,
    model: Option<&'static str>,
    overlay: Option<AnyElement>,
    cx: &App,
) -> Div {
    let theme = cx.theme();
    let shown = Effort::at(at);
    let fade = 1.0 - ((at - at.round()).abs() * 2.0).min(1.0);
    v_flex()
        .w(width::POPOVER)
        .gap(space::S3)
        .child(
            h_flex()
                .justify_between()
                .type_meta()
                .text_color(theme.muted_foreground)
                .child(LABEL)
                .children(model),
        )
        .child(
            v_flex()
                .gap(space::S0_5)
                .child(
                    div()
                        .type_title()
                        .font_weight(FontWeight::SEMIBOLD)
                        .opacity(fade)
                        .child(shown.label()),
                )
                .child(
                    h_flex()
                        .gap(space::S1)
                        .type_meta()
                        .opacity(fade)
                        .text_color(theme.muted_foreground)
                        .when(unsent, |line| line.child(dot(theme.warning)))
                        .child(if unsent { UNSENT } else { shown.hint() }),
                ),
        )
        .child(track(at, overlay, cx))
        .child(
            h_flex()
                .justify_between()
                .type_caption()
                .text_color(theme.muted_foreground)
                .child(Effort::Low.label())
                .child(Effort::Max.label()),
        )
        .child(
            div()
                .type_caption()
                .text_color(theme.muted_foreground)
                .child(KEYS),
        )
}

fn track(at: f32, overlay: Option<AnyElement>, cx: &App) -> Div {
    let theme = cx.theme();
    let groove = mix(theme.popover, theme.muted_foreground, TRACK_MIX);
    let share = (at / last()).clamp(0.0, 1.0);
    let centred = |element: Div, extent: Pixels| element.top(relative(0.5)).mt(-(extent / 2.));
    let stops = Effort::ALL.iter().enumerate().map(|(index, _)| {
        let lit = index as f32 <= at + f32::EPSILON;
        centred(
            div()
                .absolute()
                .left(relative(index as f32 / last()))
                .ml(-(size::TRACK / 2.))
                .size(size::TRACK)
                .rounded(size::TRACK)
                .bg(if lit {
                    theme.primary_foreground
                } else {
                    theme.muted_foreground
                }),
            size::TRACK,
        )
    });
    div().w_full().px(size::THUMB / 2.).child(
        div()
            .relative()
            .w_full()
            .h(size::ROW_SM)
            .child(centred(
                div()
                    .absolute()
                    .left(-(size::TRACK / 2.))
                    .right(-(size::TRACK / 2.))
                    .h(size::TRACK)
                    .rounded(size::TRACK)
                    .bg(groove)
                    .child(
                        div()
                            .h_full()
                            .w(relative(share))
                            .rounded(size::TRACK)
                            .bg(theme.primary),
                    ),
                size::TRACK,
            ))
            .children(stops)
            .child(centred(
                div()
                    .absolute()
                    .left(relative(share))
                    .ml(-(size::THUMB / 2.))
                    .size(size::THUMB)
                    .rounded(size::THUMB)
                    .bg(theme.foreground)
                    .border(size::STRIPE)
                    .border_color(theme.popover),
                size::THUMB,
            ))
            .children(overlay.map(|overlay| {
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .child(overlay)
            })),
    )
}

pub fn slider_state() -> SliderState {
    SliderState::new()
        .min(0.0)
        .max(last())
        .step(1.0)
        .default_value(Effort::Medium.index() as f32)
}

impl SessionView {
    pub(super) fn effort_opened(
        &mut self,
        open: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.effort_open = open;
        self.effort_pointer = false;
        if open {
            let start = self
                .shown
                .and_then(|session| self.effort_of(session))
                .unwrap_or(Effort::Medium);
            self.effort_preview = Some(start);
            self.effort_slider.update(cx, |slider, cx| {
                slider.set_value(start.index() as f32, window, cx);
            });
            self.effort_focus.focus(window, cx);
        } else {
            self.effort_preview = None;
        }
        cx.notify();
    }

    pub(super) fn effort_slid(&mut self, event: &SliderEvent, cx: &mut Context<Self>) {
        let (value, released) = match event {
            SliderEvent::Change(value) => (value.end(), false),
            SliderEvent::Release(value) => (value.end(), true),
        };
        self.effort_preview = Some(Effort::at(value));
        if released && std::mem::take(&mut self.effort_pointer) {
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
        let current = self
            .effort_preview
            .or_else(|| self.effort_of(session))
            .unwrap_or(Effort::Medium)
            .index() as f32;
        let next = match event.keystroke.key.as_str() {
            "left" | "down" => current - 1.0,
            "right" | "up" => current + 1.0,
            "home" => 0.0,
            "end" => last(),
            "enter" => {
                self.apply_effort(cx);
                self.effort_open = false;
                self.effort_preview = None;
                cx.stop_propagation();
                cx.notify();
                return;
            }
            _ => return,
        };
        let effort = Effort::at(next);
        self.effort_preview = Some(effort);
        self.effort_slider.update(cx, |slider, cx| {
            slider.set_value(effort.index() as f32, window, cx);
        });
        cx.stop_propagation();
        cx.notify();
    }

    fn apply_effort(&mut self, cx: &mut Context<Self>) {
        let (Some(session), Some(effort)) = (self.shown, self.effort_preview) else {
            return;
        };
        if self.effort_of(session) != Some(effort) {
            self.pick_effort(session, effort, cx);
        }
    }
}
