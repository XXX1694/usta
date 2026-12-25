use std::time::Instant;

use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Context, KeyUpEvent, Subscription, Window};

use super::Triage;
use crate::motion::now;
use crate::tokens::motion;

#[derive(Debug, Default)]
pub(super) struct Hands {
    held_since: Option<Instant>,
    arrived: Option<Instant>,
}

impl Hands {
    pub(super) fn arrive(&mut self, at: Instant) {
        self.arrived = Some(at);
    }

    fn lets_go(&mut self) {
        self.held_since = None;
    }

    fn is_meant(&mut self, at: Instant) -> bool {
        let within = |since: Option<Instant>, span| {
            since.is_some_and(|since| at.saturating_duration_since(since) < span)
        };
        let is_held = within(self.held_since, motion::REPEAT);
        let has_just_come = within(self.arrived, motion::REST);
        self.held_since = Some(at);
        !is_held && !has_just_come
    }
}

impl Triage {
    pub(crate) fn enter_is_let_go(&mut self, event: &KeyUpEvent) {
        if event.keystroke.key == "enter" {
            self.hands.lets_go();
        }
    }

    pub(super) fn hears_an_escape_nobody_took(
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Subscription {
        let (this, own) = (cx.weak_entity(), window.window_handle());
        cx.observe_keystrokes(move |event, window, cx| {
            let key = &event.keystroke;
            let is_escape = key.key == "escape" && !key.modifiers.modified();
            let is_free = event.action.is_none() && !window.has_active_dialog(cx);
            if window.window_handle() == own && is_escape && is_free {
                this.update(cx, |this, cx| {
                    if this.is_on() {
                        this.leaves(cx);
                    }
                })
                .ok();
            }
        })
    }

    pub(super) fn watches_the_keys(window: &Window, cx: &mut Context<Self>) -> Subscription {
        let (this, own) = (cx.weak_entity(), window.window_handle());
        cx.intercept_keystrokes(move |event, window, cx| {
            let key = &event.keystroke;
            let is_plain = !key.modifiers.modified();
            if window.window_handle() != own || !is_plain || window.has_active_dialog(cx) {
                return;
            }
            let takes =
                |cx: &mut App, takes: &dyn Fn(&mut Triage, &mut Context<Triage>) -> bool| {
                    this.update(cx, |this, cx| this.is_on() && takes(this, cx))
                        .unwrap_or(false)
                };
            let focused = window.focused(cx);
            let is_taken = match key.key.as_str() {
                "enter" => takes(cx, &|this, cx| !this.hands.is_meant(now(cx))),
                "escape" => takes(cx, &|this, cx| {
                    let is_where_it_landed = focused.is_some() && this.lands_on == focused;
                    if is_where_it_landed {
                        this.leaves(cx);
                    }
                    is_where_it_landed
                }),
                _ => false,
            };
            if is_taken {
                cx.stop_propagation();
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn a_held_key_is_one_press_and_a_quick_second_one_is_none() {
        let start = Instant::now();
        let after = |ms| start + Duration::from_millis(ms);
        let mut hands = Hands::default();
        assert!(hands.is_meant(start));
        for ms in [500, 600, 700, 2_500] {
            assert!(!hands.is_meant(after(ms)), "a repeat at {ms}");
        }
        hands.lets_go();
        assert!(hands.is_meant(after(2_600)));
        hands.lets_go();
        hands.arrive(after(2_700));
        assert!(!hands.is_meant(after(2_900)), "the next card has just come");
        hands.lets_go();
        assert!(hands.is_meant(after(3_100)));
        assert!(
            hands.is_meant(after(5_200)),
            "a key-up nobody heard is over"
        );
    }
}
