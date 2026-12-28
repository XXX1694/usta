use gpui_kit::{App, Hsla, Path, PathBuilder, Pixels, Point, Styled, canvas, point};
use gpui_kit::{IntoElement, prelude::FluentBuilder as _};

use crate::look::ActiveLook as _;
use crate::tokens::cursor::size;

const COLORS: usize = 4;
const SHAPES: [Shape; 6] = [
    Shape::Square,
    Shape::Diamond,
    Shape::Triangle,
    Shape::Plus,
    Shape::Wedge,
    Shape::Hourglass,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shape {
    Hexagon,
    Square,
    Diamond,
    Triangle,
    Plus,
    Wedge,
    Hourglass,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Color {
    Main,
    Own(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Sign {
    pub shape: Shape,
    pub color: Color,
}

pub fn sign_of(agent: Option<&str>) -> Sign {
    let Some(agent) = agent else {
        return Sign {
            shape: Shape::Hexagon,
            color: Color::Main,
        };
    };
    let mark = mark_of(agent);
    Sign {
        shape: SHAPES[mark % SHAPES.len()],
        color: Color::Own(mark / SHAPES.len() % COLORS),
    }
}

pub(crate) fn mark_of(agent: &str) -> usize {
    let mixed = agent.bytes().fold(0x811c_9dc5_u32, |mixed, byte| {
        (mixed ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    });
    let mixed = (mixed ^ (mixed >> 15)).wrapping_mul(0x9e37_79b1);
    (mixed ^ (mixed >> 13)) as usize
}

impl Sign {
    pub fn ink(self, cx: &App) -> Hsla {
        let look = cx.look();
        match self.color {
            Color::Main => look.accent.mark,
            Color::Own(at) => look.agents.signs[at % COLORS],
        }
    }

    pub fn path(self, middle: Point<Pixels>, side: Pixels) -> Option<Path> {
        polygon(self.shape.corners().iter().map(|(x, y)| {
            let half = side / 2.;
            middle + point(half * *x, half * *y)
        }))
    }

    pub fn mark(self, side: Pixels) -> impl IntoElement {
        canvas(
            |_, _, _| {},
            move |bounds, (), window, cx| {
                if let Some(path) = self.path(bounds.center(), side) {
                    window.paint_path(path, self.ink(cx));
                }
            },
        )
        .map(|mark| mark.flex_none().w(side).h(side))
    }
}

impl Shape {
    fn corners(self) -> &'static [(f32, f32)] {
        match self {
            Shape::Hexagon => &[
                (0., -1.),
                (0.87, -0.5),
                (0.87, 0.5),
                (0., 1.),
                (-0.87, 0.5),
                (-0.87, -0.5),
            ],
            Shape::Square => &[(-0.82, -0.82), (0.82, -0.82), (0.82, 0.82), (-0.82, 0.82)],
            Shape::Diamond => &[(0., -1.1), (1.1, 0.), (0., 1.1), (-1.1, 0.)],
            Shape::Triangle => &[(0., -1.), (1.05, 0.85), (-1.05, 0.85)],
            Shape::Plus => &[
                (-0.34, -1.),
                (0.34, -1.),
                (0.34, -0.34),
                (1., -0.34),
                (1., 0.34),
                (0.34, 0.34),
                (0.34, 1.),
                (-0.34, 1.),
                (-0.34, 0.34),
                (-1., 0.34),
                (-1., -0.34),
                (-0.34, -0.34),
            ],
            Shape::Wedge => &[(-1.05, -0.85), (1.05, -0.85), (0., 1.)],
            Shape::Hourglass => &[
                (-0.95, -1.),
                (0.95, -1.),
                (0.2, 0.),
                (0.95, 1.),
                (-0.95, 1.),
                (-0.2, 0.),
            ],
        }
    }
}

pub fn arrow(tip: Point<Pixels>, scale: f32) -> Option<Path> {
    const CORNERS: [(f32, f32); 7] = [
        (0., 0.),
        (1., 0.62),
        (0.55, 0.68),
        (0.8, 0.98),
        (0.6, 1.06),
        (0.36, 0.76),
        (0.06, 1.02),
    ];
    let (width, height) = size::ARROW;
    polygon(
        CORNERS
            .iter()
            .map(|(x, y)| tip + point(width * *x * scale, height * *y * scale)),
    )
}

pub fn polygon(mut corners: impl Iterator<Item = Point<Pixels>>) -> Option<Path> {
    let mut path = PathBuilder::fill();
    path.move_to(corners.next()?);
    corners.for_each(|corner| path.line_to(corner));
    path.close();
    path.build().ok()
}

pub fn head(tip: Point<Pixels>, toward: Point<f32>) -> Option<Path> {
    let long = toward.x.hypot(toward.y).max(f32::EPSILON);
    let (x, y) = (toward.x / long, toward.y / long);
    let back = |along: f32, aside: f32| {
        tip + point(
            size::HEAD * (-x * along - y * aside),
            size::HEAD * (-y * along + x * aside),
        )
    };
    polygon([tip, back(1.5, 0.95), back(1.5, -0.95)].into_iter())
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use gpui_kit::{Rgba, px};

    use super::*;
    use crate::look;

    #[test]
    fn a_sign_belongs_to_the_agent_and_never_changes() {
        let known = sign_of(Some("a5b9cde66d1cb853c"));
        assert_eq!(known, sign_of(Some("a5b9cde66d1cb853c")));
        assert_eq!(sign_of(None).shape, Shape::Hexagon);
        let ids: Vec<String> = (0..600).map(|at| format!("a{at:016x}")).collect();
        let signs: HashSet<Sign> = ids.iter().map(|id| sign_of(Some(id))).collect();
        assert_eq!(signs.len(), SHAPES.len() * COLORS, "every sign is used");
        assert!(signs.iter().all(|sign| sign.shape != Shape::Hexagon));
    }

    #[test]
    fn no_agent_wears_the_colour_of_a_question_or_of_a_failure() {
        let look = look::usual();
        let hue = |color: Hsla| color.h * 360.;
        for color in look.agents.signs.into_iter().chain([look.accent.mark]) {
            for taken in [look.state.waits, look.state.failed] {
                let apart = (hue(color) - hue(taken)).abs();
                assert!(apart.min(360. - apart) > 25., "{color:?} is near {taken:?}");
            }
            let Rgba { r, g, b, .. } = color.into();
            let spread = r.max(g).max(b) - r.min(g).min(b);
            assert!(spread > 0.25, "{color:?} is as pale as the person's dots");
        }
    }

    #[test]
    fn every_shape_can_be_drawn() {
        for shape in SHAPES.into_iter().chain([Shape::Hexagon]) {
            let sign = Sign {
                shape,
                color: Color::Main,
            };
            assert!(sign.path(point(px(20.), px(20.)), size::SIGN).is_some());
        }
        assert!(arrow(point(px(1.), px(1.)), 1.).is_some());
        assert!(head(point(px(9.), px(9.)), point(0., -1.)).is_some());
    }
}
