use ade_core::{ProjectId, QueueTaskId, RoutineId, SessionId};
use gpui_kit::component::button::Button;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Div, Entity, KeyDownEvent, MouseButton, Role, ScrollHandle, SharedString, Stateful, Window,
};

use super::sections::Fold;
use crate::cockpit::Both;
use crate::focus::{Keyboard as _, Walk};
use crate::ids;
use crate::motion::{Press, WeakPress};
use crate::theme::layout;
use crate::tokens::radius;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Spot {
    Session(SessionId),
    Collision(Both),
    Unsaved,
    Nowhere(ProjectId),
    Task(QueueTaskId),
    Routine(RoutineId),
    AddTask,
    Over(QueueTaskId),
    More(Fold),
    Projects,
    Project(ProjectId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Acts {
    Unasked,
    Pointed,
    Shown,
}

struct State {
    walk: Walk<Spot>,
    scroll: ScrollHandle,
    pointed: Option<Spot>,
    presses: Vec<(Spot, WeakPress)>,
}

#[derive(Clone)]
pub(super) struct Keys(Entity<State>);

impl Keys {
    pub(super) fn of(order: Vec<Spot>, window: &mut Window, cx: &mut App) -> Self {
        let state = window.use_keyed_state(ids::HOME_KEYS, cx, |_, cx| State {
            walk: Walk::new(cx),
            scroll: ScrollHandle::new(),
            pointed: None,
            presses: Vec::new(),
        });
        let held = state.read(cx).walk.holds(window, cx);
        state.update(cx, |state, _| state.walk.lay(order, None, held));
        Self(state)
    }

    pub(super) fn scroll(&self, cx: &App) -> ScrollHandle {
        self.0.read(cx).scroll.clone()
    }

    pub(super) fn take(&self, spot: Spot, window: &mut Window, cx: &mut App) {
        let focus = self.0.update(cx, |state, cx| {
            state.walk.go(spot);
            cx.notify();
            state.walk.focus().clone()
        });
        window.focus(&focus, cx);
    }

    pub(super) fn go_on(&self, from: Spot, to: Spot, cx: &mut App) {
        if self.is_here(from, cx) {
            self.0.update(cx, |state, _| state.walk.go(to));
        }
    }

    pub(super) fn is_here(&self, spot: Spot, cx: &App) -> bool {
        self.0.read(cx).walk.is_here(spot)
    }

    pub(super) fn is_near(&self, spot: Spot, window: &Window, cx: &App) -> bool {
        self.is_here(spot, cx) && self.0.read(cx).walk.holds(window, cx)
    }

    pub(super) fn acts(&self, spot: Spot, window: &Window, cx: &mut App) -> Acts {
        if self.is_near(spot, window, cx) {
            self.0.update(cx, |state, _| state.pointed = Some(spot));
            Acts::Shown
        } else if self.0.read(cx).pointed == Some(spot) {
            Acts::Pointed
        } else {
            Acts::Unasked
        }
    }

    pub(super) fn point_at(&self, spot: Spot, cx: &mut App) {
        self.0.update(cx, |state, cx| {
            if state.pointed != Some(spot) {
                state.pointed = Some(spot);
                cx.notify();
            }
        });
    }

    pub(super) fn shows_the_press(&self, spot: Spot, press: &Press, cx: &mut App) {
        let press = press.weak();
        self.0.update(cx, |state, _| {
            let presses = &mut state.presses;
            presses.retain(|(known, shown)| *known != spot && shown.is_shown());
            presses.push((spot, press));
        });
    }

    fn is_pressed(&self, spot: Spot, cx: &mut App) {
        let presses = &self.0.read(cx).presses;
        let shown = presses.iter().find(|(known, _)| *known == spot);
        if let Some(press) = shown.map(|(_, press)| press.clone()) {
            press.goes_down(cx);
        }
    }

    pub(super) fn stop<E: InteractiveElement>(&self, spot: Spot, row: E, cx: &App) -> E {
        self.0.read(cx).walk.stop(spot, row)
    }

    pub(super) fn button(&self, spot: Spot, button: Button, cx: &App) -> Button {
        let walk = &self.0.read(cx).walk;
        if walk.is_here(spot) {
            button.track_focus(walk.focus())
        } else {
            button.tab_stop(false)
        }
    }

    pub(super) fn sighted(&self, row: Stateful<Div>, spot: Spot, cx: &App) -> Stateful<Div> {
        let state = self.0.read(cx);
        row.relative().when(state.walk.is_here(spot), |row| {
            row.child(state.walk.sight_in(&state.scroll))
        })
    }

    pub(super) fn walkable(
        &self,
        row: Stateful<Div>,
        spot: Spot,
        name: SharedString,
        press: impl Fn(&mut Window, &mut App) + 'static,
        cx: &App,
    ) -> Stateful<Div> {
        let keys = self.clone();
        self.sighted(row, spot, cx)
            .rounded(radius::LG - layout::HAIRLINE)
            .role(Role::Button)
            .aria_label(name)
            .keyboard_ring(cx)
            .kept_by_keyboard()
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                if !window.default_prevented() {
                    keys.is_pressed(spot, cx);
                }
            })
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                press(window, cx);
            })
    }

    pub(super) fn walked(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
        let state = self.0.read(cx);
        if !state.walk.is_focused(window) || event.keystroke.modifiers.modified() {
            return;
        }
        let moved = self.0.update(cx, |state, cx| {
            let moved = state.walk.step(&event.keystroke.key);
            if moved {
                cx.notify();
            }
            moved
        });
        if moved {
            cx.stop_propagation();
        }
    }
}
