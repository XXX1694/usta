use ade_draw::{Area, Point as Spot};
use gpui_kit::prelude::*;
use gpui_kit::{
    BorderStyle, Bounds, Corners, Edges, Hsla, PathBuilder, Pixels, Point, Window, canvas, point,
    px, quad, size, transparent_black,
};

use crate::tokens::team;

pub(super) enum Mark {
    Line {
        points: Vec<Spot>,
        bend: f32,
        ink: Hsla,
    },
    Bar {
        area: Area,
        corners: Corners<Pixels>,
        ink: Hsla,
    },
}

pub(super) fn line(points: Vec<Spot>, bend: f32, ink: Hsla) -> Mark {
    Mark::Line { points, bend, ink }
}

pub(super) fn bar(area: Area, radius: f32, ink: Hsla) -> Mark {
    Mark::Bar {
        area,
        corners: Corners::all(px(radius)),
        ink,
    }
}

fn place(origin: Point<Pixels>, spot: Spot) -> Point<Pixels> {
    origin + point(px(spot.x), px(spot.y))
}

fn towards(from: Spot, to: Spot, long: f32) -> Spot {
    let share = long / from.from(to).max(f32::EPSILON);
    from.moved((to.x - from.x) * share, (to.y - from.y) * share)
}

fn bends(points: &[Spot], bend: f32) -> Vec<(Spot, Spot, Spot)> {
    let last = points.len().saturating_sub(1);
    let room = |at: usize| {
        let long = points[at].from(points[at + 1]);
        let is_shared = at > 0 && at + 1 < last;
        if is_shared { long / 2.0 } else { long }
    };
    let corners = 1..last.max(1);
    let found = corners.map(|at| {
        let bend = bend.min(room(at - 1)).min(room(at));
        let (before, corner, after) = (points[at - 1], points[at], points[at + 1]);
        (
            towards(corner, before, bend),
            corner,
            towards(corner, after, bend),
        )
    });
    found.collect()
}

fn paint(mark: &Mark, origin: Point<Pixels>, window: &mut Window) {
    match mark {
        Mark::Line { points, bend, ink } => {
            let mut path = PathBuilder::stroke(px(team::WIRE_WIDTH));
            let ends = points.first().zip(points.last());
            let Some((first, last)) = ends.filter(|_| points.len() > 1) else {
                return;
            };
            path.move_to(place(origin, *first));
            for (from, by, to) in bends(points, *bend) {
                path.line_to(place(origin, from));
                path.curve_to(place(origin, to), place(origin, by));
            }
            path.line_to(place(origin, *last));
            if let Ok(path) = path.build() {
                window.paint_path(path, *ink);
            }
        }
        Mark::Bar { area, corners, ink } => {
            let from = place(origin, Spot::new(area.x, area.y));
            let bounds = Bounds::new(from, size(px(area.width), px(area.height)));
            window.paint_quad(quad(
                bounds,
                *corners,
                *ink,
                Edges::all(px(0.)),
                transparent_black(),
                BorderStyle::Solid,
            ));
        }
    }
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
