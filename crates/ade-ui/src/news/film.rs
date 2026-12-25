use std::time::{Duration, Instant};

use ade_release::Release;
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, Corners, ElementId, Hsla, Pixels, Point, Role, SharedString,
    TestSupportExt, Window, canvas, div, fill, point, px, size, transparent_black,
};

use super::clip::{Actor, Clip, Ink, Kind};
use crate::feather::{Mood, paint_at};
use crate::fill as grounds;
use crate::focus::Keyboard as _;
use crate::motion::now;
use crate::theme::layout;
use crate::tokens::{news, radius};

const PLAYS: u32 = 2;

struct Playing {
    since: Option<Instant>,
}

fn stands(clip: &Clip, passed: Duration) -> Option<u32> {
    let passed = u32::try_from(passed.as_millis()).unwrap_or(u32::MAX);
    (passed < clip.ms.saturating_mul(PLAYS)).then(|| passed % clip.ms.max(1))
}

pub(super) fn film(
    id: ElementId,
    clip: &'static Clip,
    title: &'static str,
    release: &Release,
    wide: Pixels,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let begun = now(cx);
    let playing = window.use_keyed_state(id.clone(), cx, |_, _| Playing { since: Some(begun) });
    let since = playing.read(cx).since.filter(|_| !cx.reduce_motion());
    let passed = since.and_then(|since| stands(clip, begun.saturating_duration_since(since)));
    if passed.is_some() {
        window.request_animation_frame();
    }
    let (ms, release) = (passed.unwrap_or(clip.ms), release.clone());
    let painted = canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| paint(clip, ms, &release, bounds, window, cx),
    );
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(SharedString::from(title))
        .keyboard_stop(cx)
        .w(wide)
        .h(news::FILM)
        .rounded(radius::LG)
        .border_1()
        .border_color(cx.theme().border)
        .bg(cx.theme().background)
        .overflow_hidden()
        .p(layout::HAIRLINE)
        .on_click(move |_, _, cx| {
            let since = now(cx);
            playing.update(cx, |playing, cx| {
                playing.since = Some(since);
                cx.notify();
            });
        })
        .child(painted.size_full())
        .test_support()
        .into_any_element()
}

pub(super) fn still(clip: &'static Clip, ms: u32, release: Release, cx: &App) -> AnyElement {
    let painted = canvas(
        |_, _, _| (),
        move |bounds, (), window, cx| paint(clip, ms, &release, bounds, window, cx),
    );
    div()
        .flex_none()
        .w(news::CELL)
        .h(news::FILM)
        .rounded(radius::LG)
        .border_1()
        .border_color(cx.theme().border)
        .child(painted.size_full())
        .into_any_element()
}

fn ink(ink: Ink, cx: &App) -> Hsla {
    match ink {
        Ink::Text => cx.theme().foreground,
        Ink::Quiet => grounds::idle(cx),
        Ink::Line => cx.theme().border,
        Ink::Raised => grounds::hover(cx),
        Ink::Page => cx.theme().background,
        Ink::Waiting => grounds::waiting(cx),
        Ink::Agent => cx.theme().ring,
    }
}

fn paint(
    clip: &Clip,
    ms: u32,
    release: &Release,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &App,
) {
    let cell = size(news::CELL, news::FILM);
    let cell = Bounds::centered_at(bounds.center(), cell);
    for actor in &clip.actors {
        plays(actor, ms, release, cell.origin, window, cx);
    }
}

fn plays(
    actor: &Actor,
    ms: u32,
    release: &Release,
    origin: Point<Pixels>,
    window: &mut Window,
    cx: &App,
) {
    let posed = actor.posed(ms);
    if posed.seen <= 0.0 {
        return;
    }
    let place = Bounds::new(
        origin + point(px(posed.at.0), px(posed.at.1)),
        size(px(posed.size.0), px(posed.size.1)),
    );
    if actor.kind == Kind::Feather {
        let mood = Mood::Filled(posed.fill);
        paint_at(release, place, mood, posed.seen, window, cx);
        return;
    }
    let ground = ink(actor.ink, cx).opacity(posed.seen);
    let plate = fill(place, ground)
        .corner_radii(Corners::all(px(posed.round)))
        .border_color(transparent_black());
    window.paint_quad(plate);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_film_plays_twice_and_rests_on_its_last_picture() {
        let clip = Clip {
            ms: 1_000,
            actors: Vec::new(),
        };
        let at = |passed| stands(&clip, Duration::from_millis(passed));
        assert_eq!((at(0), at(999), at(1_250)), (Some(0), Some(999), Some(250)));
        assert_eq!((at(1_999), at(2_000)), (Some(999), None));
    }
}
