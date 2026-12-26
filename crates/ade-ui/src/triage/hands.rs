use std::time::Instant;

use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Context, KeyUpEvent, Subscription, Window};

use super::Triage;
use crate::motion::now;
use crate::tokens::{motion, waits};

#[derive(Debug, Default)]
pub(super) struct Hands {
    held: Option<(String, Instant)>,
    arrived: Option<Instant>,
    wrote: Option<Instant>,
}

impl Hands {
    pub(super) fn arrive(&mut self, at: Instant) {
        self.arrived = Some(at);
        self.wrote = None;
    }

    pub(super) fn answer(&mut self) {
        self.wrote = None;
    }

    fn write(&mut self, key: &str, at: Instant) {
        if key != "enter" || self.wrote.is_some() {
            self.wrote = Some(at);
        }
    }

    fn are_writing(&self, has_words: bool, at: Instant) -> bool {
        self.wrote.is_some_and(|wrote| {
            has_words || at.saturating_duration_since(wrote) < waits::HANDS_ARE_STILL
        })
    }

    fn lets_go(&mut self, key: &str) {
        self.held.take_if(|(held, _)| held == key);
    }

    fn still_hold(&mut self, key: &str, at: Instant) -> bool {
        let held = self.held.as_mut().filter(|(held, _)| held == key);
        held.is_some_and(|(_, since)| {
            let is_held = at.saturating_duration_since(*since) < motion::REPEAT;
            *since = at;
            is_held
        })
    }

    fn is_meant(&mut self, key: &str, at: Instant) -> bool {
        let is_held = self.still_hold(key, at);
        let has_just_come = self
            .arrived
            .is_some_and(|since| at.saturating_duration_since(since) < motion::REST);
        self.held = Some((key.to_owned(), at));
        !is_held && !has_just_come
    }
}

fn answers_a_card(key: &str) -> bool {
    key == "space" || key.len() == 1 && key.starts_with(|sign: char| sign.is_ascii_digit())
}

impl Triage {
    pub(crate) fn a_key_is_let_go(&mut self, event: &KeyUpEvent) {
        self.hands.lets_go(&event.keystroke.key);
    }

    pub(super) fn somebody_writes(&self, window: &mut Window, cx: &mut App) -> bool {
        let has_words = window
            .focused_input(cx)
            .map(|field| !field.value(cx).trim().is_empty());
        let has_words = match has_words {
            Some(has_words) => has_words,
            None if self.cockpit.read(cx).types_in_a_terminal(window, cx) => false,
            None => return false,
        };
        self.hands.are_writing(has_words, now(cx))
    }

    pub(super) fn hears_an_escape_nobody_took(
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Subscription {
        let own = window.window_handle();
        cx.observe_keystrokes(move |this, event, window, cx| {
            let key = &event.keystroke;
            let is_escape = key.key == "escape" && !key.modifiers.modified();
            let is_free = event.action.is_none() && !window.has_active_dialog(cx);
            if window.window_handle() == own && is_escape && is_free && this.is_on() {
                this.leaves(cx);
            }
        })
    }

    pub(super) fn watches_the_keys(window: &Window, cx: &mut Context<Self>) -> Subscription {
        let (this, own) = (cx.weak_entity(), window.window_handle());
        cx.intercept_keystrokes(move |event, window, cx| {
            let key = &event.keystroke;
            if window.window_handle() != own || window.has_active_dialog(cx) {
                return;
            }
            let is_in_a_field = window.has_focused_input(cx);
            let takes =
                |cx: &mut App, takes: &dyn Fn(&mut Triage, &mut Context<Triage>) -> bool| {
                    this.update(cx, |this, cx| this.is_on() && takes(this, cx))
                        .unwrap_or(false)
                };
            let focused = window.focused(cx);
            let is_taken = match key.key.as_str() {
                _ if key.modifiers.modified() => false,
                "enter" => takes(cx, &|this, cx| !this.hands.is_meant("enter", now(cx))),
                other if answers_a_card(other) && is_in_a_field => {
                    takes(cx, &|this, cx| this.hands.still_hold(other, now(cx)))
                }
                other if answers_a_card(other) => {
                    takes(cx, &|this, cx| !this.hands.is_meant(other, now(cx)))
                }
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
                return cx.stop_propagation();
            }
            this.update(cx, |this, cx| {
                let types = is_in_a_field || this.cockpit.read(cx).types_in_a_terminal(window, cx);
                if types && this.is_on() {
                    this.hands.write(&key.key, now(cx));
                }
            })
            .ok();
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
        for key in ["enter", "space", "1"] {
            let mut hands = Hands::default();
            assert!(hands.is_meant(key, start));
            for ms in [500, 600, 700, 2_500] {
                assert!(!hands.is_meant(key, after(ms)), "{key}: a repeat at {ms}");
            }
            hands.lets_go(key);
            assert!(hands.is_meant(key, after(2_600)));
            hands.lets_go(key);
            hands.arrive(after(2_700));
            assert!(!hands.is_meant(key, after(2_900)), "the next one just came");
            hands.lets_go(key);
            assert!(hands.is_meant(key, after(3_100)));
            assert!(hands.is_meant(key, after(5_200)), "a key-up nobody heard");
        }
    }

    #[test]
    fn who_writes_is_known_by_the_words_and_by_the_last_key() {
        let start = Instant::now();
        let after = |ms| start + Duration::from_millis(ms);
        let mut hands = Hands::default();
        assert!(
            !hands.are_writing(true, start),
            "an old draft is no writing"
        );
        hands.write("enter", start);
        assert!(!hands.are_writing(false, start), "Enter alone is no word");
        hands.write("a", start);
        hands.write("enter", after(500));
        assert!(hands.are_writing(false, after(2_400)), "it was just sent");
        assert!(!hands.are_writing(false, after(2_600)));
        assert!(hands.are_writing(true, after(60_000)), "words still stand");
        hands.arrive(after(60_100));
        assert!(!hands.are_writing(true, after(60_200)));
    }
}
