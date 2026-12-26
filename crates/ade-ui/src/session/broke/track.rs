use ade_core::SessionId;
use ade_core::broke::Answer;
use ade_words as say;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::h_flex;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Context, Div, KeyDownEvent, Role, SharedString, TestSupportExt, Window, div,
    relative,
};

use super::told::{message_at, place};
use crate::cockpit::{Hunt, Hunted};
use crate::focus::Keyboard as _;
use crate::motion::progress;
use crate::session::SessionView;
use crate::tokens::{Type, broke as token, motion, radius};
use crate::{fill, ids};

fn share(at: f32, states: usize) -> f32 {
    at / (states.max(2) - 1) as f32
}

fn range(answers: &[Option<Answer>]) -> (usize, usize) {
    let last = answers.len().saturating_sub(1);
    let good = answers
        .iter()
        .rposition(|answer| *answer == Some(Answer::Passed));
    let after = good.map_or(0, |good| good + 1);
    let bad = answers
        .iter()
        .skip(after)
        .position(|answer| *answer == Some(Answer::Failed));
    let bad = bad.map_or(last, |bad| after + bad);
    (good.unwrap_or_default(), bad)
}

fn sign(answer: Option<Answer>, is_open: bool, cx: &App) -> Div {
    let theme = cx.theme();
    match answer {
        Some(Answer::Passed) => div().size(token::PASSED).rounded_full().bg(theme.success),
        Some(Answer::Failed) => div().w(token::CUT_WIDE).h(token::CUT_HIGH).bg(theme.danger),
        Some(Answer::Unknown) => div()
            .size(token::PASSED)
            .rounded_full()
            .border(token::EDGE)
            .border_color(fill::idle(cx))
            .bg(theme.background),
        None => {
            let ink = match is_open {
                true => theme.muted_foreground,
                false => fill::off(cx),
            };
            div().size(token::AHEAD).rounded_full().bg(ink)
        }
    }
}

fn line(from: f32, to: f32) -> Div {
    div()
        .absolute()
        .top(token::TRACK / 2. - token::LINE / 2.)
        .left(relative(from))
        .w(relative((to - from).max(0.)))
        .h(token::LINE)
}

fn stands_at(share: f32) -> Div {
    div()
        .absolute()
        .top_0()
        .left(relative(share))
        .ml(-token::HIT / 2.)
        .w(token::HIT)
        .h(token::TRACK)
        .flex()
        .items_center()
        .justify_center()
}

fn ring_at(hunt: &Hunt, window: &Window, cx: &App) -> Option<f32> {
    let Hunt::Runs {
        at, from, since, ..
    } = *hunt
    else {
        return None;
    };
    let gone = progress(true, Some(since), motion::OPENS, window, cx);
    Some(from as f32 + (at as f32 - from as f32) * gone)
}

pub(super) fn legend(hunted: &Hunted, cx: &App) -> impl IntoElement + use<> {
    let count = hunted.answers.len();
    let (good, bad) = range(&hunted.answers);
    let (good, bad) = (share(good as f32, count), share(bad as f32, count));
    let word = |text: &'static str| div().relative().flex_none().child(text);
    let passed = word(say::broke::passed_until()).left(token::PASSED / 2.);
    let broke = word(say::broke::broke_from()).left(-token::CUT_WIDE / 2.);
    h_flex()
        .id(ids::BROKE_LEGEND)
        .w_full()
        .whitespace_nowrap()
        .type_note()
        .text_color(cx.theme().muted_foreground)
        .child(
            h_flex()
                .flex_none()
                .min_w(relative(good))
                .justify_end()
                .child(passed),
        )
        .child(div().flex_none().w(relative((bad - good).max(0.))))
        .child(broke)
        .test_support()
}

fn walked(key: &str) -> &str {
    match key {
        "left" => "up",
        "right" => "down",
        key => key,
    }
}

fn begins_at(hunted: &Hunted) -> usize {
    range(&hunted.answers).1
}

impl SessionView {
    pub(super) fn lays_the_places(&mut self, hunted: &Hunted, window: &Window) {
        let order = (0..hunted.answers.len()).collect();
        let is_held = self.places.is_focused(window);
        self.places.lay(order, Some(begins_at(hunted)), is_held);
    }
}

pub(super) fn track(
    view: &SessionView,
    session: SessionId,
    hunted: &Hunted,
    under: Option<AnyElement>,
    window: &Window,
    cx: &Context<SessionView>,
) -> AnyElement {
    let theme = cx.theme();
    let states = &hunted.survey.states;
    let count = hunted.answers.len();
    let (good, bad) = range(&hunted.answers);
    let ground = line(0., 1.).bg(theme.border);
    let left = line(share(good as f32, count), share(bad as f32, count)).bg(theme.muted_foreground);
    let places = hunted.answers.iter().enumerate().map(|(at, answer)| {
        let told = SharedString::from(place(states, at, *answer));
        let named = told.clone();
        let is_open = (good..=bad).contains(&at);
        let message = message_at(states, at).cloned();
        stands_at(share(at as f32, count))
            .id(ids::broke_place(at))
            .keyboard_ring(cx)
            .kept_by_keyboard()
            .rounded(radius::MD)
            .role(Role::Button)
            .aria_label(named)
            .cursor_pointer()
            .on_click(cx.listener(move |view, _, _, cx| {
                if let Some(message) = &message {
                    view.goes_to_the_message(session, message, cx);
                }
            }))
            .tooltip(move |window, cx| Tooltip::new(told.clone()).build(window, cx))
            .child(sign(*answer, is_open, cx))
            .test_support()
            .map(|place| view.places.stop(at, place))
    });
    let ring = ring_at(&hunted.hunt, window, cx).map(|at| {
        let ring = div()
            .size(token::RING)
            .rounded_full()
            .border(token::EDGE)
            .border_color(theme.ring);
        stands_at(share(at, count)).child(ring)
    });
    let wide = token::APART * (count.max(2) - 1) as f32;
    div()
        .id(ids::BROKE_TRACK)
        .pl(token::PASSED / 2.)
        .pr(token::HIT / 2.)
        .flex_1()
        .min_w_0()
        .max_w(wide + token::HIT)
        .on_key_down(cx.listener(|view, event: &KeyDownEvent, window, cx| {
            let is_plain = !event.keystroke.modifiers.modified();
            if is_plain && view.places.step(walked(&event.keystroke.key)) {
                window.focus(&view.places.focus().clone(), cx);
                cx.stop_propagation();
                cx.notify();
            }
        }))
        .child(
            div()
                .relative()
                .w_full()
                .h(token::TRACK)
                .child(ground)
                .child(left)
                .children(places)
                .children(ring),
        )
        .children(under)
        .test_support()
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_left_to_look_at_lies_between_the_last_green_and_the_next_red() {
        let (passed, failed) = (Some(Answer::Passed), Some(Answer::Failed));
        assert_eq!(range(&[None; 5]), (0, 4));
        assert_eq!(range(&[None, passed, None, None, None]), (1, 4));
        assert_eq!(range(&[None, passed, None, failed, None]), (1, 3));
        assert_eq!(range(&[None, None, failed, None, None]), (0, 2));
        let unknown = Some(Answer::Unknown);
        assert_eq!(range(&[passed, unknown, failed]), (0, 2));
    }

    #[test]
    fn the_first_and_the_last_place_stand_at_the_ends() {
        assert_eq!((share(0., 17), share(16., 17)), (0., 1.));
        assert_eq!(share(1., 1), 1.);
    }
}
