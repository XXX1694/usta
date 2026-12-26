use ade_core::broke::Answer;
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Div, SharedString, TestSupportExt, Window, div, relative};

use super::told::place;
use crate::cockpit::{Hunt, Hunted};
use crate::motion::progress;
use crate::tokens::{broke as token, motion};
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

pub(super) fn track(hunted: &Hunted, window: &Window, cx: &App) -> AnyElement {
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
        stands_at(share(at as f32, count))
            .id(ids::broke_place(at))
            .aria_label(named)
            .tooltip(move |window, cx| Tooltip::new(told.clone()).build(window, cx))
            .child(sign(*answer, is_open, cx))
            .test_support()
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
