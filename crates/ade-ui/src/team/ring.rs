use std::f32::consts::{FRAC_PI_2, TAU};

use ade_core::Standing;
use ade_core::team::Member;
use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, Icon, Sizable, Size, h_flex};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Hsla, PathBuilder, Pixels, Point, Role as Aria, SharedString, Window, canvas,
    div, point, px,
};

use super::who::{sign, wire};
use super::words;
use crate::fill;
use crate::ids;
use crate::pulse::in_time;
use crate::tokens::team;
use crate::widgets::{dot, inline_icon};

const DASH_SHARE: f32 = 0.55;

#[derive(Clone, Copy)]
struct Arc {
    from: f32,
    long: f32,
    ink: Hsla,
}

fn on_the_ring(middle: Point<Pixels>, radius: f32, share: f32) -> Point<Pixels> {
    let angle = share * TAU - FRAC_PI_2;
    middle + point(px(radius * angle.cos()), px(radius * angle.sin()))
}

fn stroke(arc: Arc, middle: Point<Pixels>, radius: f32, window: &mut Window) {
    let mut path = PathBuilder::stroke(px(team::RING_WIDTH));
    let halves = [arc.from + arc.long / 2.0, arc.from + arc.long];
    path.move_to(on_the_ring(middle, radius, arc.from));
    for share in halves {
        let to = on_the_ring(middle, radius, share);
        path.arc_to(point(px(radius), px(radius)), px(0.), false, true, to);
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, arc.ink);
    }
}

fn arcs(side: Pixels, arcs: Vec<Arc>) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let radius = (f32::from(side) - team::RING_WIDTH) / 2.0;
            for arc in arcs {
                stroke(arc, bounds.center(), radius, window);
            }
        },
    )
    .flex_none()
    .size(side)
    .into_any_element()
}

fn whole(ink: Hsla) -> Arc {
    Arc {
        from: 0.0,
        long: 0.999,
        ink,
    }
}

fn dashed(side: Pixels, count: usize, ink: Hsla) -> AnyElement {
    let each = 1.0 / count as f32;
    let dashes = (0..count).map(|at| Arc {
        from: at as f32 * each,
        long: each * DASH_SHARE,
        ink,
    });
    arcs(side, dashes.collect())
}

fn turning(side: Pixels, arc: Arc, track: Option<Hsla>, turns: bool) -> AnyElement {
    let drawn = move |from: f32| {
        let arc = Arc { from, ..arc };
        arcs(side, track.map(whole).into_iter().chain([arc]).collect())
    };
    match turns {
        true => in_time(team::RING_TURNS, drawn).into_any_element(),
        false => drawn(0.0),
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Mood {
    pub(super) is_asked_beside: bool,
    pub(super) turns: bool,
}

fn alive(long: f32, cx: &App) -> Arc {
    Arc {
        from: 0.0,
        long,
        ink: cx.theme().ring,
    }
}

fn icon(icon: IconName, side: Pixels, ink: Hsla) -> AnyElement {
    Icon::new(icon)
        .with_size(Size::Size(side))
        .text_color(ink)
        .into_any_element()
}

fn closing(standing: Standing) -> Option<IconName> {
    match standing {
        Standing::Done => Some(IconName::Check),
        Standing::Failed => Some(IconName::X),
        Standing::Stopped | Standing::Left => Some(IconName::Minus),
        _ => None,
    }
}

fn closing_ink(standing: Standing, cx: &App) -> Hsla {
    match standing {
        Standing::Failed => cx.theme().danger,
        _ => fill::idle(cx),
    }
}

pub(super) fn state(member: &Member, mood: Mood, cx: &App) -> AnyElement {
    let standing = member.standing();
    let ring = |arc| arcs(team::RING, vec![arc]);
    let mark = match standing {
        Standing::Starts | Standing::Works => {
            let arc = alive(team::RING_ARC, cx);
            turning(team::RING, arc, Some(wire()), mood.turns)
        }
        Standing::Waits => dashed(team::RING, team::RING_DASHES, fill::idle(cx)),
        Standing::AsksYou if mood.is_asked_beside => ring(whole(fill::idle(cx))),
        Standing::AsksYou => dot(fill::waiting(cx)).into_any_element(),
        _ => {
            let ink = closing_ink(standing, cx);
            let sign = closing(standing).map(|sign| inline_icon(sign).text_color(ink));
            div().children(sign).into_any_element()
        }
    };
    h_flex()
        .id(ids::team_state(member.key()))
        .role(Aria::Image)
        .aria_label(SharedString::from(words::standing(member)))
        .flex_none()
        .size(team::SLOT)
        .justify_center()
        .child(mark)
        .into_any_element()
}

pub(super) fn worn(member: &Member, mood: Mood, ink: Hsla, cx: &App) -> AnyElement {
    let standing = member.standing();
    let side = team::RING_WORN;
    let role = || match member.is_main() {
        true => div()
            .size(team::ROOT)
            .rounded_full()
            .bg(ink)
            .into_any_element(),
        false => sign(member, team::WORN_ICON, ink).into_any_element(),
    };
    let (outline, within) = match standing {
        Standing::Starts | Standing::Works => {
            let arc = alive(1.0 - team::RING_GAP, cx);
            (turning(side, arc, None, mood.turns), role())
        }
        Standing::Waits => {
            let ink = fill::idle(cx);
            (dashed(side, team::RING_DASHES_WORN, ink), role())
        }
        Standing::AsksYou if mood.is_asked_beside => {
            (arcs(side, vec![whole(fill::idle(cx))]), role())
        }
        Standing::AsksYou => (
            arcs(side, vec![whole(wire())]),
            dot(fill::waiting(cx)).into_any_element(),
        ),
        _ => {
            let own = closing_ink(standing, cx);
            let edge = match standing {
                Standing::Failed => own,
                _ => wire(),
            };
            let sign = closing(standing).map(|sign| icon(sign, team::WORN_ICON, own));
            let sign = div().children(sign).into_any_element();
            (arcs(side, vec![whole(edge)]), sign)
        }
    };
    div()
        .id(ids::team_state(member.key()))
        .role(Aria::Image)
        .aria_label(SharedString::from(words::standing(member)))
        .relative()
        .flex_none()
        .size(side)
        .child(outline)
        .child(h_flex().absolute().inset_0().justify_center().child(within))
        .into_any_element()
}
