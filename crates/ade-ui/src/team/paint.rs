use ade_draw::write::{Piece, pieces};
use ade_draw::{Area, Point as Spot};
use gpui_kit::prelude::*;
use gpui_kit::{
    BorderStyle, Bounds, Corners, Edges, Hsla, PathBuilder, Pixels, Point, Window, canvas, point,
    px, quad, size, transparent_black,
};

use crate::drawing::trimmed;
use crate::tokens::team;

const HAIR: f32 = 1.0;

pub(super) enum Mark {
    Line { points: Vec<Spot>, ink: Hsla },
    Dot { at: Spot, radius: f32, ink: Hsla },
    Bar { area: Area, ink: Hsla },
}

pub(super) fn line(points: Vec<Spot>, ink: Hsla) -> Mark {
    Mark::Line { points, ink }
}

pub(super) fn on_the_way(points: &[Spot], share: f32, ink: Hsla) -> Option<Mark> {
    let is_moving = share > 0.0 && share < 1.0;
    let at = trimmed(points, share).last().copied();
    at.filter(|_| is_moving).map(|at| Mark::Dot {
        at,
        radius: team::DOT,
        ink,
    })
}

fn place(origin: Point<Pixels>, spot: Spot, nudge: Pixels) -> Point<Pixels> {
    origin + point(px(spot.x) + nudge, px(spot.y) + nudge)
}

fn paint(mark: &Mark, origin: Point<Pixels>, window: &mut Window) {
    match mark {
        Mark::Line { points, ink } => {
            let nudge = match window.scale_factor() < 1.5 {
                true => px(0.5),
                false => px(0.),
            };
            let mut path = PathBuilder::stroke(px(HAIR));
            for piece in pieces(points, team::CORNER) {
                match piece {
                    Piece::Move(to) => path.move_to(place(origin, to, nudge)),
                    Piece::Line(to) => path.line_to(place(origin, to, nudge)),
                    Piece::Bend(by, to) => {
                        path.curve_to(place(origin, to, nudge), place(origin, by, nudge));
                    }
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, *ink);
            }
        }
        Mark::Dot { at, radius, ink } => {
            let around = Area::around(*at, radius * 2.0, radius * 2.0);
            solid(around, *radius, *ink, origin, window);
        }
        Mark::Bar { area, ink } => solid(*area, HAIR * 2.0, *ink, origin, window),
    }
}

fn solid(area: Area, radius: f32, ink: Hsla, origin: Point<Pixels>, window: &mut Window) {
    let bounds = Bounds::new(
        place(origin, Spot::new(area.x, area.y), px(0.)),
        size(px(area.width), px(area.height)),
    );
    window.paint_quad(quad(
        bounds,
        Corners::all(px(radius)),
        ink,
        Edges::all(px(0.)),
        transparent_black(),
        BorderStyle::Solid,
    ));
}

pub(super) fn sketch(
    marks: impl FnOnce(Bounds<Pixels>) -> Vec<Mark> + 'static,
) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            for mark in marks(bounds) {
                paint(&mark, bounds.origin, window);
            }
        },
    )
    .absolute()
    .inset_0()
}
