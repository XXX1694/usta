use gpui_kit::component::ActiveTheme;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Div, Hsla, Pixels, Role, SharedString, TestSupportExt, div, relative,
};

use super::super::passing::Passage;
use super::{Road, Stop};
use crate::look::ActiveLook as _;
use crate::motion::{opened, words_shown};
use crate::tokens::{Type, mix, road};
use crate::{fill, ids};

pub(in crate::panel::changes) fn height() -> Pixels {
    road::HERE + road::OVER_A_NAME + road::NAME_LINE
}

struct Way {
    head: f32,
    came: f32,
}

impl Way {
    fn of(to: &Road, passage: &Passage<'_, Road>) -> Self {
        let last = to.stops.len().saturating_sub(1);
        let place = |road: &Road| road.at.min(last) as f32;
        match (passage.before, passage.passed) {
            (Some(before), Some(passed)) if before.stops == to.stops => {
                let (from, to) = (place(before), place(to));
                Self {
                    head: from + (to - from) * opened(passed),
                    came: words_shown(passed),
                }
            }
            _ => Self {
                head: place(to),
                came: 1.0,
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
    let share = match road.has_passed(place) {
        true if road.has_a_pr && is_the_pr => 1.0,
        true => way.reached(place),
        false => 0.0,
    };
    let side = road::AHEAD + (road::PASSED - road::AHEAD) * share;
    disc(side, mix(ahead, theme.foreground, share)).into_any_element()
}

fn name(road: &Road, place: usize, cx: &App) -> Div {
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
        .child(road.stops[place].name(road.kind, road.is_over()));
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
    let names = (0..road.stops.len()).map(|place| name(road, place, cx));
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
