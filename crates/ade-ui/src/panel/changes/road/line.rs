use std::time::Duration;

use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, Hsla, Pixels, Role, SharedString, TestSupportExt, div, relative,
};

use super::super::passing::Passage;
use super::{Road, Stop};
use crate::look::ActiveLook as _;
use crate::motion::{come, opened, words_shown};
use crate::tokens::motion::{TURN, WORDS_GO};
use crate::tokens::{Type, ease_out, mix, road};
use crate::{fill, ids};

pub(in crate::panel::changes) fn height() -> Pixels {
    road::HERE + road::OVER_A_NAME + road::NAME_LINE
}

struct Closing {
    place: usize,
    closed: f32,
    word_goes: f32,
    word_comes: f32,
}

impl Closing {
    fn of(before: &Road, to: &Road, passed: Duration) -> Option<Self> {
        let is_behind = before.at < to.at && before.at < to.stops.len();
        let share = |length: Duration| (passed.as_secs_f32() / length.as_secs_f32()).min(1.0);
        is_behind.then(|| Self {
            place: before.at,
            closed: ease_out(share(TURN)),
            word_goes: 1.0 - share(WORDS_GO),
            word_comes: come(passed.saturating_sub(WORDS_GO)),
        })
    }
}

struct Way {
    head: f32,
    came: f32,
    closing: Option<Closing>,
}

impl Way {
    fn of(to: &Road, passage: &Passage<'_, Road>) -> Self {
        let last = to.stops.len().saturating_sub(1);
        let place = |road: &Road| road.at.min(last) as f32;
        match (passage.before, passage.passed) {
            (Some(before), Some(passed)) if before.stops == to.stops => {
                let (from, ends) = (place(before), place(to));
                Self {
                    head: from + (ends - from) * opened(passed),
                    came: words_shown(passed),
                    closing: Closing::of(before, to, passed),
                }
            }
            _ => Self {
                head: place(to),
                came: 1.0,
                closing: None,
            },
        }
    }

    fn reached(&self, place: usize) -> f32 {
        let before = place as f32 - self.head;
        1.0 - (before / road::NEAR).clamp(0.0, 1.0)
    }
}

fn disc(side: Pixels, ink: Hsla) -> Div {
    div().flex_none().size(side).rounded_full().bg(ink)
}

fn dot(road: &Road, place: usize, way: &Way, cx: &App) -> AnyElement {
    let theme = cx.theme();
    let is_the_pr = road.stops[place] == Stop::Pr;
    if is_the_pr && road.needs_you {
        return disc(road::PASSED, fill::waiting(cx)).into_any_element();
    }
    let ahead = fill::off(cx);
    if place == road.at {
        let ring = disc(
            road::AHEAD + (road::HERE - road::AHEAD) * way.came,
            theme.background,
        );
        let ink = mix(ahead, theme.ring, way.came);
        let ring = ring.border(road::EDGE).border_color(ink);
        return ring.into_any_element();
    }
    let closing = way.closing.as_ref().filter(|it| it.place == place);
    if let Some(closing) = closing.filter(|_| road.has_passed(place)) {
        let side = road::HERE + (road::PASSED - road::HERE) * closing.closed;
        let filled = mix(theme.background, theme.foreground, closing.closed);
        let edge = mix(theme.ring, theme.foreground, closing.closed);
        let ring = disc(side, filled).border(road::EDGE).border_color(edge);
        return ring.into_any_element();
    }
    let share = match road.has_passed(place) {
        true if road.has_a_pr && is_the_pr => 1.0,
        true => way.reached(place),
        false => 0.0,
    };
    let side = road::AHEAD + (road::PASSED - road::AHEAD) * share;
    disc(side, mix(ahead, theme.foreground, share)).into_any_element()
}

fn name(road: &Road, place: usize, is_over: bool, cx: &App) -> Div {
    let last = road.stops.len() - 1;
    let is_reached = place == road.at || road.has_passed(place);
    let ink = match is_reached {
        true => cx.theme().foreground,
        false => fill::idle(cx),
    };
    let told = div()
        .absolute()
        .top_0()
        .type_caption()
        .text_color(ink)
        .whitespace_nowrap()
        .child(road.stops[place].name(road.kind, is_over));
    match place {
        0 => told.left_0(),
        _ if place == last => told.right_0(),
        _ => told
            .left(relative(place as f32 / last as f32))
            .ml(-(road::NAME / 2.))
            .w(road::NAME)
            .text_center(),
    }
}

pub(in crate::panel::changes) fn line(
    road: &Road,
    passage: &Passage<'_, Road>,
    cx: &App,
) -> impl IntoElement + use<> {
    let theme = cx.theme();
    let way = Way::of(road, passage);
    let last = (road.stops.len() - 1) as f32;
    let share = |place: usize| place as f32 / last;
    let track = div()
        .absolute()
        .left_0()
        .right_0()
        .top((road::HERE - road::LINE) / 2.)
        .h(road::LINE)
        .bg(cx.look().drawn.edge);
    let gone = div()
        .h_full()
        .w(relative(way.head / last))
        .bg(theme.foreground);
    let stops = (0..road.stops.len()).map(|place| {
        div()
            .absolute()
            .top_0()
            .left(relative(share(place)))
            .ml(-road::CUT / 2.)
            .w(road::CUT)
            .h(road::HERE)
            .flex()
            .items_center()
            .justify_center()
            .bg(theme.background)
            .child(dot(road, place, &way, cx))
    });
    let is_over = road.is_over();
    let ends = way.closing.as_ref().filter(|_| is_over);
    let names = (0..road.stops.len()).flat_map(|place| {
        let now = name(road, place, is_over, cx);
        match ends.filter(|ends| ends.place == place) {
            Some(ends) => {
                let was = name(road, place, false, cx).opacity(ends.word_goes);
                vec![was, now.opacity(ends.word_comes)]
            }
            None => vec![now],
        }
    });
    div()
        .id(ids::CHANGES_ROAD)
        .role(Role::Group)
        .aria_label(SharedString::from(road.spoken()))
        .relative()
        .flex_none()
        .w_full()
        .h(height())
        .child(
            div()
                .absolute()
                .top_0()
                .left(road::HERE / 2.)
                .right(road::HERE / 2.)
                .h(road::HERE)
                .child(track.child(gone))
                .children(stops),
        )
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(road::HERE + road::OVER_A_NAME)
                .h(road::NAME_LINE)
                .children(names),
        )
        .test_support()
}

#[cfg(test)]
mod tests {
    use ade_core::forge::Kind;

    use super::super::ALL;
    use super::*;

    fn at(at: usize) -> Road {
        Road {
            stops: ALL.to_vec(),
            at,
            has_a_pr: true,
            needs_you: false,
            kind: Kind::GitHub,
        }
    }

    fn way(before: &Road, to: &Road, millis: u64) -> Way {
        let passed = Some(Duration::from_millis(millis));
        let before = passed.map(|_| before);
        Way::of(to, &Passage { before, passed })
    }

    #[test]
    fn the_ring_closes_to_a_dot_and_the_word_turns_when_it_is_merged() {
        let (merges, merged) = (at(3), at(4));
        let closing = |millis| way(&merges, &merged, millis).closing.unwrap();
        let first = closing(0);
        assert_eq!((first.place, first.closed), (3, 0.0), "it is still a ring");
        assert_eq!((first.word_goes, first.word_comes), (1.0, 0.0));
        let half = closing(60);
        assert!(half.closed > 0.0 && half.closed < 1.0);
        assert_eq!((half.word_goes, half.word_comes), (0.0, 0.0), "never both");
        let last = closing(240);
        assert_eq!((last.closed, last.word_comes), (1.0, 1.0));
    }

    #[test]
    fn back_to_the_beginning_or_without_motion_nothing_closes() {
        assert!(way(&at(2), &at(0), 40).closing.is_none());
        let still = Passage {
            before: None,
            passed: None,
        };
        let way = Way::of(&at(4), &still);
        assert!(way.closing.is_none());
        assert_eq!((way.head, way.came), (3.0, 1.0));
    }
}
