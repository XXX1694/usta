use std::cell::Cell;
use std::rc::Rc;

use ade_devices::live::{Edge, Place, Turn};
use gpui_kit::{
    BorderStyle, Bounds, Corners, Edges, Hsla, Pixels, Point, Size, Window, fill, point, px, quad,
    size,
};

use super::body::{Body, Eye, Mark, Rect};
use crate::tokens::device;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Laid {
    pub body: Bounds<Pixels>,
    pub picture: Bounds<Pixels>,
    pub unit: Pixels,
    pub corner: Pixels,
}

pub(super) type Shared = Rc<Cell<Option<Laid>>>;

#[derive(Clone, Copy)]
pub(super) struct Paints {
    pub behind: Hsla,
    pub bezel: Hsla,
    pub mark: Hsla,
    pub outline: Hsla,
    pub thick: Pixels,
}

pub(super) fn room_in(bounds: Bounds<Pixels>, scale: f32) -> (u32, u32) {
    let free = |length: Pixels| {
        let length = f32::from(length - device::MARGIN * 2.) * scale;
        length.floor().max(0.) as u32
    };
    (free(bounds.size.width), free(bounds.size.height))
}

impl Laid {
    pub(super) fn in_room(
        bounds: Bounds<Pixels>,
        scale: f32,
        body: &Body,
        shown: (u32, u32),
        held: Turn,
    ) -> Option<Self> {
        let fit = body.fit(room_in(bounds, scale), shown, held)?;
        let start = |at: Pixels| px((f32::from(at + device::MARGIN) * scale).round() / scale);
        let origin = point(start(bounds.origin.x), start(bounds.origin.y));
        let length = |pixels: u32| px(pixels as f32 / scale);
        let placed = |rect: Rect| {
            Bounds::new(
                origin + point(length(rect.left), length(rect.top)),
                size(length(rect.width), length(rect.height)),
            )
        };
        Some(Self {
            body: placed(fit.body),
            picture: placed(fit.picture),
            unit: px(fit.unit / scale),
            corner: px(fit.unit / scale * body.corner),
        })
    }

    pub(super) fn within(self, room: Bounds<Pixels>) -> Self {
        let (whole, body) = (room.size, self.body.size);
        let is_inside = self.body.top() >= room.top() && self.body.bottom() <= room.bottom();
        if is_inside || body.height <= Pixels::ZERO {
            return self;
        }
        let share = (whole.height / body.height).min(whole.width / body.width);
        let share = share.min(1.);
        let from = self.body.center();
        let to = point(from.x, room.center().y);
        let placed = |one: Bounds<Pixels>| {
            let corner = |at: Point<Pixels>| to + (at - from) * share;
            Bounds::from_corners(corner(one.origin), corner(one.bottom_right()))
        };
        Self {
            body: placed(self.body),
            picture: placed(self.picture),
            unit: self.unit * share,
            corner: self.corner * share,
        }
    }

    pub(super) fn share_at(&self, position: Point<Pixels>) -> Option<Place> {
        let (width, height) = (self.picture.size.width, self.picture.size.height);
        if width <= Pixels::ZERO || height <= Pixels::ZERO {
            return None;
        }
        let from = position - self.picture.origin;
        Some(Place::new(from.x / width, from.y / height))
    }

    pub(super) fn point_of(&self, place: Place) -> Point<Pixels> {
        self.picture.origin
            + point(
                self.picture.size.width * place.x,
                self.picture.size.height * place.y,
            )
    }

    pub(super) fn paint_body(&self, body: &Body, held: Turn, paints: Paints, window: &mut Window) {
        let radius = self.unit * body.outer;
        let (across, down) = body.bezel(held);
        let cover = self.unit * (body.outer * device::COVER);
        let grown = grown(self.body, cover);
        window.paint_quad(ring(
            grown,
            radius + cover,
            even(cover + px(1.)),
            paints.behind,
        ));
        for mark in body.marks.iter() {
            window.paint_quad(fill(self.mark(mark, held), paints.mark));
        }
        let widths = Edges {
            left: self.unit * across,
            right: self.unit * across,
            top: self.unit * down,
            bottom: self.unit * down,
        };
        window.paint_quad(ring(self.body, radius, widths, paints.bezel));
        if let Some(eye) = self.eye(body.eye, held) {
            window.paint_quad(eye.paint(paints));
        }
        let edge = grown_by_half(self.body, paints.thick);
        window.paint_quad(ring(edge, radius, even(paints.thick), paints.outline));
    }

    fn mark(&self, mark: &Mark, held: Turn) -> Bounds<Pixels> {
        let (from, length) = (self.unit * mark.from, self.unit * mark.length);
        let (body, thick) = (self.body.size, device::MARK);
        let (wide, tall) = if held.is_sideways() {
            (body.height, body.width)
        } else {
            (body.width, body.height)
        };
        let (at, long) = match mark.edge {
            Edge::Left => (point(-thick, from), size(thick, length)),
            Edge::Right => (point(wide, from), size(thick, length)),
            Edge::Top => (point(from, -thick), size(length, thick)),
            Edge::Bottom => (point(from, tall), size(length, thick)),
        };
        let lying = size(long.height, long.width);
        let (at, long) = match held {
            Turn::Upright => (at, long),
            Turn::Half => (
                point(wide - at.x - long.width, tall - at.y - long.height),
                long,
            ),
            Turn::Quarter => (point(tall - at.y - long.height, at.x), lying),
            Turn::ThreeQuarters => (point(at.y, wide - at.x - long.width), lying),
        };
        Bounds::new(self.body.origin + at, long)
    }

    fn eye(&self, eye: Eye, held: Turn) -> Option<Drawn> {
        let pill = |(long, thick, from): (f32, f32, f32)| {
            let across = size(self.unit * long, self.unit * thick);
            self.at_the_top(across, self.unit * from, held)
        };
        match eye {
            Eye::None => None,
            Eye::Island => Some(Drawn::solid(pill(device::ISLAND))),
            Eye::Notch => {
                let (long, thick, corner) = device::NOTCH;
                let bounds = pill((long, thick + corner, -corner));
                Some(Drawn {
                    corner: self.unit * corner,
                    ..Drawn::solid(bounds)
                })
            }
            Eye::Hole => {
                let (wide, middle) = device::HOLE;
                Some(Drawn::solid(pill((wide, wide, middle - wide / 2.))))
            }
            Eye::HomeButton => {
                let side = self.unit * device::HOME;
                let gap = self.far_bezel(held);
                let across = size(side, side);
                let bounds = self.at_the_top(across, -(gap + side) / 2., opposite(held));
                Some(Drawn {
                    hollow: true,
                    ..Drawn::solid(bounds)
                })
            }
        }
    }

    fn far_bezel(&self, held: Turn) -> Pixels {
        if held.is_sideways() {
            self.picture.left() - self.body.left()
        } else {
            self.picture.top() - self.body.top()
        }
    }

    fn at_the_top(&self, upright: Size<Pixels>, from: Pixels, held: Turn) -> Bounds<Pixels> {
        let (picture, end) = (self.picture, self.picture.bottom_right());
        let start = picture.origin;
        let lying = size(upright.height, upright.width);
        let middle = picture.center();
        match held {
            Turn::Upright => Bounds::new(
                point(middle.x - upright.width / 2., start.y + from),
                upright,
            ),
            Turn::Half => Bounds::new(
                point(middle.x - upright.width / 2., end.y - from - upright.height),
                upright,
            ),
            Turn::Quarter => Bounds::new(
                point(end.x - from - lying.width, middle.y - lying.height / 2.),
                lying,
            ),
            Turn::ThreeQuarters => {
                Bounds::new(point(start.x + from, middle.y - lying.height / 2.), lying)
            }
        }
    }
}

struct Drawn {
    bounds: Bounds<Pixels>,
    corner: Pixels,
    hollow: bool,
}

impl Drawn {
    fn solid(bounds: Bounds<Pixels>) -> Self {
        Self {
            bounds,
            corner: bounds.size.width.min(bounds.size.height) / 2.,
            hollow: false,
        }
    }

    fn paint(&self, paints: Paints) -> gpui_kit::PaintQuad {
        if self.hollow {
            return ring(self.bounds, self.corner, even(device::OUTLINE), paints.mark);
        }
        fill(self.bounds, paints.bezel).corner_radii(Corners::all(self.corner))
    }
}

fn opposite(held: Turn) -> Turn {
    match held {
        Turn::Upright => Turn::Half,
        Turn::Half => Turn::Upright,
        Turn::Quarter => Turn::ThreeQuarters,
        Turn::ThreeQuarters => Turn::Quarter,
    }
}

fn even(width: Pixels) -> Edges<Pixels> {
    Edges::all(width)
}

fn grown(bounds: Bounds<Pixels>, by: Pixels) -> Bounds<Pixels> {
    Bounds::new(
        bounds.origin - point(by, by),
        bounds.size + size(by * 2., by * 2.),
    )
}

fn grown_by_half(bounds: Bounds<Pixels>, thick: Pixels) -> Bounds<Pixels> {
    grown(bounds, (thick - device::OUTLINE).max(Pixels::ZERO))
}

fn ring(
    bounds: Bounds<Pixels>,
    radius: Pixels,
    widths: Edges<Pixels>,
    color: Hsla,
) -> gpui_kit::PaintQuad {
    quad(
        bounds,
        Corners::all(radius),
        gpui_kit::transparent_black(),
        widths,
        color,
        BorderStyle::Solid,
    )
}

pub(super) fn dot(at: Point<Pixels>, paint: Hsla, edge: Hsla) -> gpui_kit::PaintQuad {
    let radius = device::FINGER / 2.;
    quad(
        Bounds::new(
            at - point(radius, radius),
            size(device::FINGER, device::FINGER),
        ),
        Corners::all(radius),
        paint,
        even(device::FINGER_EDGE),
        edge,
        BorderStyle::Solid,
    )
}

#[cfg(test)]
mod tests {
    use super::super::body::Family;
    use super::*;

    fn laid(held: Turn) -> (Body, Laid) {
        let shown = if held.is_sideways() {
            (2622, 1206)
        } else {
            (1206, 2622)
        };
        let body = Family::Apple.body(shown);
        let bounds = Bounds::new(point(px(10.3), px(20.)), size(px(500.), px(600.)));
        match Laid::in_room(bounds, 2., &body, shown, held) {
            Some(laid) => (body, laid),
            None => panic!("the phone has no place"),
        }
    }

    #[test]
    fn the_picture_lies_on_whole_pixels_of_the_screen() {
        for held in [Turn::Upright, Turn::Quarter] {
            let (_, laid) = laid(held);
            for edge in [
                laid.picture.left(),
                laid.picture.top(),
                laid.picture.right(),
                laid.picture.bottom(),
            ] {
                let pixels = f32::from(edge) * 2.;
                assert!((pixels - pixels.round()).abs() < 1e-3, "{edge:?}");
            }
        }
    }

    #[test]
    fn a_place_goes_to_the_window_and_back() {
        let (_, laid) = laid(Turn::Upright);
        let place = Place::new(0.25, 0.75);
        let back = laid.share_at(laid.point_of(place));
        let near = back
            .is_some_and(|back| (back.x - place.x).abs() < 1e-3 && (back.y - place.y).abs() < 1e-3);
        assert!(near, "{back:?}");
    }

    #[test]
    fn the_buttons_turn_with_the_phone() {
        let on = |held, edge| {
            let mark = Mark {
                edge,
                from: 0.4,
                length: 0.2,
            };
            let (_, laid) = laid(held);
            (laid.body, laid.mark(&mark, held))
        };
        let near = |one: Pixels, other: Pixels| (one - other).abs() < px(0.01);
        let (body, left) = on(Turn::Upright, Edge::Left);
        assert!(near(left.right(), body.left()) && left.size.height > left.size.width);
        let (body, left) = on(Turn::Quarter, Edge::Left);
        assert!(near(left.bottom(), body.top()) && left.right() > body.center().x);
        let (body, left) = on(Turn::ThreeQuarters, Edge::Left);
        assert!(near(left.top(), body.bottom()) && left.left() < body.center().x);
        let (body, left) = on(Turn::Half, Edge::Left);
        assert!(near(left.left(), body.right()) && left.bottom() > body.center().y);
        let (body, top) = on(Turn::Quarter, Edge::Top);
        assert!(near(top.left(), body.right()) && top.size.height > top.size.width);
    }

    #[test]
    fn the_island_goes_to_the_side_the_phone_is_turned_to() {
        let island = |held| {
            let (body, laid) = laid(held);
            match laid.eye(body.eye, held) {
                Some(eye) => (laid, eye.bounds),
                None => panic!("no island"),
            }
        };
        let (upright, top) = island(Turn::Upright);
        assert!(top.top() - upright.picture.top() < upright.unit * 0.1);
        assert!(top.size.width > top.size.height);
        let (lying, right) = island(Turn::Quarter);
        assert!(lying.picture.right() - right.right() < lying.unit * 0.1);
        assert!(right.size.height > right.size.width);
        let (other, left) = island(Turn::ThreeQuarters);
        assert!(left.left() - other.picture.left() < other.unit * 0.1);
    }
}
