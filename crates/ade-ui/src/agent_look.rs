use gpui_kit::{Hsla, Path, PathBuilder, Pixels, Point, Styled, canvas, point, rgb};
use gpui_kit::{IntoElement, prelude::FluentBuilder as _};

pub const MAIN: u32 = 0x2ddcc8;
const COLORS: [u32; 4] = [0x6ea8fe, 0xb794f6, 0xee86c6, 0xb9d24e];
const SHAPES: [Shape; 6] = [
    Shape::Square,
    Shape::Diamond,
    Shape::Triangle,
    Shape::Plus,
    Shape::Wedge,
    Shape::Hourglass,
];

pub mod size {
    use gpui_kit::{Pixels, px};

    pub const SIGN: Pixels = px(10.);
    pub const ARROW: (Pixels, Pixels) = (px(13.), px(17.));
    pub const EDGE: Pixels = px(1.5);
    pub const FRAME: Pixels = px(2.);
    pub const HAIR: Pixels = px(1.);
    pub const FAINT: f32 = 0.45;
    pub const FRAME_GAP: Pixels = px(3.);
    pub const PRESS: (Pixels, Pixels) = (px(7.), px(17.));
    pub const TRAIL: Pixels = px(3.);
    pub const HEAD: Pixels = px(7.);
    pub const STEP: Pixels = px(2.5);
    pub const STEPS: [f32; 3] = [0.6, 0.4, 0.2];
    pub const TEXT: Pixels = px(12.);
    pub const LINE: Pixels = px(16.);
    pub const PAD: (Pixels, Pixels) = (px(6.), px(3.));
    pub const AWAY: Pixels = px(6.);
    pub const DIP: f32 = 0.84;
    pub const HOME: (f32, f32) = (0.8, 0.88);
}

pub mod time {
    use std::time::Duration;

    pub const NEAR: Duration = Duration::from_millis(120);
    pub const FAR: Duration = Duration::from_millis(260);
    pub const HURRY: Duration = Duration::from_millis(50);
    pub const DWELL: Duration = Duration::from_millis(30);
    pub const AHEAD: Duration = Duration::from_millis(100);
    pub const QUICK: Duration = Duration::from_millis(900);
    pub const STEPS: Duration = Duration::from_millis(1_200);
    pub const SLIDE: Duration = Duration::from_millis(320);
    pub const PRESS: Duration = Duration::from_millis(340);
    pub const DIP: Duration = Duration::from_millis(150);
    pub const FADE: Duration = Duration::from_millis(160);
    pub const LINGER: Duration = Duration::from_millis(260);
    pub const LETTER: Duration = Duration::from_millis(26);
    pub const SAID: Duration = Duration::from_millis(1_400);
    pub const RESULT: Duration = Duration::from_millis(2_400);
    pub const LEAVES: Duration = Duration::from_secs(6);
    pub const PROOF: Duration = Duration::from_millis(80);
}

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
pub struct Sign {
    pub shape: Shape,
    pub color: u32,
}

pub fn sign_of(agent: Option<&str>) -> Sign {
    let Some(agent) = agent else {
        return Sign {
            shape: Shape::Hexagon,
            color: MAIN,
        };
    };
    let mark = mark_of(agent);
    Sign {
        shape: SHAPES[mark % SHAPES.len()],
        color: COLORS[mark / SHAPES.len() % COLORS.len()],
    }
}

fn mark_of(agent: &str) -> usize {
    let mixed = agent.bytes().fold(0x811c_9dc5_u32, |mixed, byte| {
        (mixed ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    });
    let mixed = (mixed ^ (mixed >> 15)).wrapping_mul(0x9e37_79b1);
    (mixed ^ (mixed >> 13)) as usize
}

impl Sign {
    pub fn ink(self) -> Hsla {
        rgb(self.color).into()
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
            move |bounds, (), window, _| {
                if let Some(path) = self.path(bounds.center(), side) {
                    window.paint_path(path, self.ink());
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

    fn hue(color: u32) -> f32 {
        Hsla::from(rgb(color)).h * 360.
    }

    #[test]
    fn a_sign_belongs_to_the_agent_and_never_changes() {
        let known = sign_of(Some("a5b9cde66d1cb853c"));
        assert_eq!(known, sign_of(Some("a5b9cde66d1cb853c")));
        assert_eq!(sign_of(None).shape, Shape::Hexagon);
        let ids: Vec<String> = (0..600).map(|at| format!("a{at:016x}")).collect();
        let signs: HashSet<Sign> = ids.iter().map(|id| sign_of(Some(id))).collect();
        assert_eq!(
            signs.len(),
            SHAPES.len() * COLORS.len(),
            "every sign is used"
        );
        assert!(signs.iter().all(|sign| sign.shape != Shape::Hexagon));
    }

    #[test]
    fn no_agent_wears_the_colour_of_a_question_or_of_a_failure() {
        for color in COLORS.into_iter().chain([MAIN]) {
            for (taken, near) in [(0xe2a646, 25.), (0xf07b82, 25.)] {
                let apart = (hue(color) - hue(taken)).abs();
                assert!(
                    apart.min(360. - apart) > near,
                    "{color:#x} is near {taken:#x}"
                );
            }
            let Rgba { r, g, b, .. } = rgb(color);
            let spread = r.max(g).max(b) - r.min(g).min(b);
            assert!(spread > 0.25, "{color:#x} is as pale as the person's dots");
        }
    }

    #[test]
    fn every_shape_can_be_drawn() {
        for shape in SHAPES.into_iter().chain([Shape::Hexagon]) {
            let sign = Sign { shape, color: MAIN };
            assert!(sign.path(point(px(20.), px(20.)), size::SIGN).is_some());
        }
        assert!(arrow(point(px(1.), px(1.)), 1.).is_some());
        assert!(head(point(px(9.), px(9.)), point(0., -1.)).is_some());
    }
}
