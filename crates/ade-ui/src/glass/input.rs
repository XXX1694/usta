use ade_devices::live::{Act, Button, Phase, Place, Roll, Side, Touch, Wheel};
use gpui_kit::{
    Context, DispatchPhase, Entity, Hitbox, ModifiersChangedEvent, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, ScrollDelta, ScrollEvent, TouchPhase, Window,
};

use super::screen::Screen;
use crate::tips::{self, Tip};
use crate::tokens::device;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Wheels {
    #[default]
    Free,
    Held,
    Coasting,
}

impl Wheels {
    fn next(&mut self, phase: TouchPhase, smooth: bool) -> Roll {
        match phase {
            TouchPhase::Started => {
                *self = Wheels::Held;
                Roll::Held
            }
            TouchPhase::Ended | TouchPhase::Cancelled => {
                *self = Wheels::Coasting;
                Roll::LetGo
            }
            TouchPhase::Moved => match self {
                Wheels::Held => Roll::Held,
                Wheels::Coasting if smooth => Roll::Coasting,
                Wheels::Coasting | Wheels::Free => {
                    *self = Wheels::Free;
                    Roll::Notch
                }
            },
        }
    }
}

impl Screen {
    pub(super) fn takes_a_hand(&self) -> bool {
        self.can_be_touched() && self.status().source.grip.fingers > 0
    }

    pub(super) fn send(&self, touch: Touch, cx: &mut Context<Self>) {
        self.live.hand().send(Act::Touch(touch));
        self.touches
            .update(cx, |touches, cx| touches.follow(touch, cx));
    }

    pub(super) fn pressed_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.focus.focus(window, cx);
        cx.stop_propagation();
        let place = self.place_at(event.position).filter(|at| at.is_inside());
        let Some(at) = place.filter(|_| self.takes_a_hand()) else {
            return;
        };
        self.pointer = Some(at);
        tips::followed(Tip::TouchTheScreen, cx);
        let touch = self.touch(Phase::Down, at, event.modifiers.alt);
        self.pressed = Some(touch);
        self.send(touch, cx);
    }

    pub(super) fn follow_the_pointer(this: &Entity<Self>, area: Hitbox, window: &mut Window) {
        let moving = this.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase == DispatchPhase::Bubble {
                let over = area.is_hovered(window);
                moving.update(cx, |this, cx| this.pointer_moved(event, over, cx));
            }
        });
        let lifting = this.clone();
        window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
            if phase == DispatchPhase::Bubble {
                lifting.update(cx, |this, cx| this.lifted_at(event.position, cx));
            }
        });
    }

    fn pointer_moved(&mut self, event: &MouseMoveEvent, over: bool, cx: &mut Context<Self>) {
        let Some(at) = self.place_at(event.position) else {
            return;
        };
        let before = self.pointer.replace(at);
        let held = event.modifiers;
        if held.alt && held.shift {
            if let Some(before) = before {
                self.middle = self.middle.moved((at.x - before.x, at.y - before.y));
            }
        } else if !held.alt {
            self.middle = Place::MIDDLE;
        }
        if let Some(pressed) = self.pressed {
            if event.pressed_button.is_none() {
                return self.lift(at, cx);
            }
            if !at.is_inside() {
                return self.lift(at.inside(), cx);
            }
            let touch = self.touch(Phase::Move, at, pressed.second.is_some());
            self.pressed = Some(touch);
            self.send(touch, cx);
            return;
        }
        let over = over && at.is_inside();
        self.hint(over.then_some(at), held.alt, cx);
        if over && self.status().source.grip.hovers {
            self.live.hand().send(Act::Hover(at));
        }
    }

    fn hint(&self, over: Option<Place>, option: bool, cx: &mut Context<Self>) {
        let two = option && self.status().source.grip.fingers > 1 && self.can_be_touched();
        let hints = over
            .filter(|_| two)
            .map(|at| (at, at.mirrored_through(self.middle)));
        self.touches
            .update(cx, |touches, cx| touches.hint(hints, cx));
    }

    pub(super) fn modifiers_changed(
        &mut self,
        event: &ModifiersChangedEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !event.modifiers.alt {
            self.middle = Place::MIDDLE;
        }
        let over = self.pointer.filter(|at| at.is_inside());
        self.hint(over, event.modifiers.alt, cx);
    }

    fn lifted_at(&mut self, position: Point<Pixels>, cx: &mut Context<Self>) {
        if self.pressed.is_some()
            && let Some(at) = self.place_at(position)
        {
            self.lift(at.inside(), cx);
        }
    }

    fn lift(&mut self, at: Place, cx: &mut Context<Self>) {
        let Some(pressed) = self.pressed.take() else {
            return;
        };
        let touch = self.touch(Phase::Up, at.inside(), pressed.second.is_some());
        self.send(touch, cx);
    }

    pub(super) fn let_go(&mut self, cx: &mut Context<Self>) {
        if let Some(pressed) = self.pressed.take() {
            let touch = Touch {
                phase: Phase::Cancel,
                ..pressed
            };
            self.send(touch, cx);
        }
        self.live.hand().let_go();
        self.hint(None, false, cx);
    }

    fn touch(&self, phase: Phase, at: Place, two: bool) -> Touch {
        if two && self.status().source.grip.fingers > 1 {
            Touch::two(phase, at, at.mirrored_through(self.middle).inside())
        } else {
            Touch::one(phase, at)
        }
    }

    fn place_at(&self, position: Point<Pixels>) -> Option<Place> {
        self.laid.get()?.share_at(position)
    }

    pub(super) fn rolled(&mut self, event: &ScrollEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(laid) = self.laid.get().filter(|_| self.takes_a_hand()) else {
            return;
        };
        let Some(at) = laid.share_at(event.position).filter(|at| at.is_inside()) else {
            return;
        };
        cx.stop_propagation();
        let smooth = matches!(event.delta, ScrollDelta::Pixels(_));
        let roll = self.wheels.next(event.touch_phase, smooth);
        let moved = event.delta.pixel_delta(device::WHEEL_LINE);
        self.live.hand().send(Act::Wheel(Wheel {
            at,
            by: (
                moved.x / laid.picture.size.width,
                moved.y / laid.picture.size.height,
            ),
            roll,
        }));
    }

    pub(super) fn push(&self, button: Button) {
        self.live.hand().send(Act::Button(button));
    }

    pub(super) fn turn(&self) {
        self.live.hand().send(Act::Turn(Side::Right));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trackpad_lets_go_before_its_own_inertia_and_a_wheel_has_none() {
        let mut wheels = Wheels::default();
        assert_eq!(wheels.next(TouchPhase::Moved, false), Roll::Notch);
        assert_eq!(wheels.next(TouchPhase::Started, true), Roll::Held);
        assert_eq!(wheels.next(TouchPhase::Moved, true), Roll::Held);
        assert_eq!(wheels.next(TouchPhase::Ended, true), Roll::LetGo);
        assert_eq!(wheels.next(TouchPhase::Moved, true), Roll::Coasting);
        assert_eq!(wheels.next(TouchPhase::Moved, false), Roll::Notch);
        assert_eq!(wheels.next(TouchPhase::Moved, true), Roll::Notch);
    }
}
