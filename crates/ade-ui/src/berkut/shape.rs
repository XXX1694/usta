use std::fmt::Write as _;
use std::sync::LazyLock;

use gpui_kit::{
    LineCap, LineJoin, Path, PathBuilder, PathStyle, Pixels, Point, StrokeOptions, point, px,
};

pub type Spot = (f32, f32);

enum Step {
    Line(Spot),
    Tip(usize, Spot),
    Curve(Spot, Spot, Spot),
}

pub const FIELD: [f32; 4] = [40.0, 32.0, 460.0, 460.0];
pub const FEATHERS: usize = 5;
pub const PUPIL: Spot = (301.5, 178.1);
pub const HIGH: f32 = 428.0;
const CORNER: Spot = (56.0, 48.0);
const NECK: Spot = (200.0, 430.0);
const LIFT: [f32; FEATHERS] = [0.2, 0.2, -0.2, -0.5, -0.5];
const LARGE_EYE: f32 = 1.22;
const SMALL: f32 = 28.0;
const BENDS: usize = 10;

const HEAD_FROM: Spot = (120.4, 216.4);
const HEAD: [Step; 18] = [
    Step::Curve((129.9, 127.1), (198.3, 70.1), (285.7, 68.2)),
    Step::Curve((337.0, 67.2), (380.7, 81.5), (411.1, 111.9)),
    Step::Curve((456.7, 123.3), (489.0, 161.3), (490.9, 214.5)),
    Step::Curve((491.8, 260.1), (479.5, 300.0), (452.9, 339.9)),
    Step::Curve((454.8, 301.9), (439.6, 279.1), (407.3, 270.6)),
    Step::Line((344.6, 258.2)),
    Step::Curve((321.8, 254.4), (306.6, 265.8), (309.4, 285.8)),
    Step::Curve((315.1, 323.8), (333.2, 353.2), (361.7, 377.9)),
    Step::Tip(0, (281.9, 455.8)),
    Step::Curve((283.8, 431.1), (280.0, 410.2), (272.4, 393.1)),
    Step::Tip(1, (190.7, 455.8)),
    Step::Curve((196.4, 433.0), (194.5, 412.1), (188.8, 393.1)),
    Step::Tip(2, (101.4, 438.7)),
    Step::Curve((112.8, 415.9), (118.5, 393.1), (118.5, 372.2)),
    Step::Tip(3, (48.2, 387.4)),
    Step::Curve((76.7, 357.0), (95.7, 324.7), (103.3, 288.6)),
    Step::Tip(4, (59.6, 286.7)),
    Step::Curve((91.9, 267.7), (112.8, 244.9), (120.4, 216.4)),
];

const EYE_FROM: Spot = (245.8, 146.1);
const EYE: [Step; 3] = [
    Step::Line((361.7, 184.1)),
    Step::Curve((344.6, 201.2), (319.9, 205.0), (297.1, 196.4)),
    Step::Curve((272.4, 186.9), (253.4, 168.9), (245.8, 146.1)),
];

const BROW: (Spot, Spot) = ((226.0, 134.0), (384.0, 186.0));
const OPEN: f32 = 72.0;
const MIDDLE: Spot = (268.0, 262.0);
const INSET: Spot = (0.915, 0.905);

static BORDER: LazyLock<Vec<Spot>> = LazyLock::new(|| {
    let inset = |(x, y): &Spot| {
        (
            MIDDLE.0 + (x - MIDDLE.0) * INSET.0,
            MIDDLE.1 + (y - MIDDLE.1) * INSET.1,
        )
    };
    OUTLINE.iter().map(inset).collect()
});
static OUTLINE: LazyLock<Vec<Spot>> = LazyLock::new(|| flat(HEAD_FROM, &HEAD));
static SLIT: LazyLock<Vec<Spot>> = LazyLock::new(|| flat(EYE_FROM, &EYE));

pub fn written() -> String {
    let mut text = String::new();
    for (from, steps) in [(HEAD_FROM, &HEAD[..]), (EYE_FROM, &EYE[..])] {
        let _ = write!(text, "M{} {}", from.0, from.1);
        for step in steps {
            let _ = match *step {
                Step::Line((x, y)) | Step::Tip(_, (x, y)) => write!(text, "L{x} {y}"),
                Step::Curve(first, second, to) => write!(
                    text,
                    "C{} {} {} {} {} {}",
                    first.0, first.1, second.0, second.1, to.0, to.1
                ),
            };
        }
        text.push('Z');
    }
    text
}

fn along(from: Spot, first: Spot, second: Spot, to: Spot, share: f32) -> Spot {
    let rest = 1.0 - share;
    let bend = |a: f32, b: f32, c: f32, d: f32| {
        rest.powi(3) * a
            + 3.0 * rest.powi(2) * share * b
            + 3.0 * rest * share.powi(2) * c
            + share.powi(3) * d
    };
    (
        bend(from.0, first.0, second.0, to.0),
        bend(from.1, first.1, second.1, to.1),
    )
}

fn flat(start: Spot, steps: &[Step]) -> Vec<Spot> {
    let mut spots = vec![start];
    let mut from = start;
    for step in steps {
        match *step {
            Step::Line(to) | Step::Tip(_, to) => {
                spots.push(to);
                from = to;
            }
            Step::Curve(first, second, to) => {
                spots.extend(
                    (1..=BENDS)
                        .map(|bend| along(from, first, second, to, bend as f32 / BENDS as f32)),
                );
                from = to;
            }
        }
    }
    spots
}

fn crossings(outline: &[Spot], y: f32) -> impl Iterator<Item = f32> + '_ {
    let next = outline.iter().cycle().skip(1);
    outline
        .iter()
        .zip(next)
        .filter(move |(from, to)| (from.1 > y) != (to.1 > y))
        .map(move |(from, to)| from.0 + (y - from.1) / (to.1 - from.1) * (to.0 - from.0))
}

fn holds(outline: &[Spot], (x, y): Spot) -> bool {
    crossings(outline, y).filter(|edge| *edge > x).count() % 2 == 1
}

fn between(from: Spot, to: Spot, share: f32) -> Spot {
    (
        from.0 + (to.0 - from.0) * share,
        from.1 + (to.1 - from.1) * share,
    )
}

fn stretch(outline: &[Spot], from: f32, long: f32) -> Vec<Spot> {
    let next = outline.iter().cycle().skip(1);
    let edges: Vec<(Spot, Spot)> = outline.iter().copied().zip(next.copied()).collect();
    let far = |(from, to): &(Spot, Spot)| (to.0 - from.0).hypot(to.1 - from.1);
    let whole: f32 = edges.iter().map(far).sum();
    let (begins, ends) = (
        from.rem_euclid(1.0) * whole,
        (from.rem_euclid(1.0) + long) * whole,
    );
    let mut spots = Vec::new();
    let mut gone = 0.0;
    for edge in edges.iter().chain(&edges) {
        let length = far(edge);
        let (starts, stops) = (gone, gone + length);
        gone = stops;
        if stops <= begins || length <= 0.0 {
            continue;
        }
        if starts >= ends {
            break;
        }
        if spots.is_empty() {
            let share = ((begins - starts) / length).max(0.0);
            spots.push(between(edge.0, edge.1, share));
        }
        let share = ((ends - starts) / length).min(1.0);
        spots.push(between(edge.0, edge.1, share));
    }
    spots
}

pub fn inside(spot: Spot) -> bool {
    holds(&OUTLINE, spot) && !holds(&SLIT, spot)
}

pub fn span(from: f32, to: f32) -> (f32, f32) {
    let heights = [from, (from + to) / 2.0, to];
    let edges = || heights.iter().flat_map(|y| crossings(&OUTLINE, *y));
    let left = edges().fold(f32::INFINITY, f32::min);
    let right = edges().fold(f32::NEG_INFINITY, f32::max);
    if left < right {
        (left, right)
    } else {
        (PUPIL.0, PUPIL.0)
    }
}

#[derive(Clone, Copy, Default)]
pub struct Stance {
    pub tilt: f32,
    pub sway: [f32; FEATHERS],
}

#[derive(Clone, Copy)]
pub struct Frame {
    origin: Point<Pixels>,
    scale: f32,
    stance: Stance,
}

impl Frame {
    pub fn new(origin: Point<Pixels>, side: Pixels, stance: Stance) -> Self {
        Self {
            origin,
            scale: f32::from(side) / HIGH,
            stance,
        }
    }

    pub fn at(&self, (x, y): Spot) -> Point<Pixels> {
        let (sin, cos) = self.stance.tilt.to_radians().sin_cos();
        let (across, down) = (x - NECK.0, y - NECK.1);
        self.level((
            NECK.0 + across * cos - down * sin,
            NECK.1 + across * sin + down * cos,
        ))
    }

    pub fn level(&self, (x, y): Spot) -> Point<Pixels> {
        self.origin + point(self.long(x - CORNER.0), self.long(y - CORNER.1))
    }

    pub fn long(&self, length: f32) -> Pixels {
        px(length * self.scale)
    }

    pub fn is_small(&self) -> bool {
        self.scale * HIGH < SMALL
    }

    pub fn head(&self) -> Option<Path> {
        let mut path = PathBuilder::fill();
        self.trace(&mut path, HEAD_FROM, &HEAD, |spot| spot);
        self.trace_eye(&mut path);
        path.build().ok()
    }

    pub fn eye(&self) -> Option<Path> {
        let mut path = PathBuilder::fill();
        self.trace_eye(&mut path);
        path.build().ok()
    }

    pub fn whole_head(&self) -> Option<Path> {
        let mut path = PathBuilder::fill();
        self.trace(&mut path, HEAD_FROM, &HEAD, |spot| spot);
        path.build().ok()
    }

    pub fn watching_head(&self, lid: f32) -> Option<Path> {
        let mut path = PathBuilder::fill();
        self.trace(&mut path, HEAD_FROM, &HEAD, |spot| spot);
        let ((ax, ay), (bx, by)) = BROW;
        let deep = OPEN * (1.0 - lid);
        let lowest = ((ax + bx) / 2.0 - 14.0, by + deep * 0.78 - 34.0 * lid);
        let spot = |spot: Spot| self.at(spot);
        path.move_to(spot((ax, ay)));
        path.line_to(spot((bx, by)));
        path.cubic_bezier_to(
            spot(lowest),
            spot((bx - 8.0, by + deep * 0.75)),
            spot((bx - 62.0, by + deep)),
        );
        path.cubic_bezier_to(
            spot((ax, ay)),
            spot((ax + 22.0, by + deep * 0.5 - 44.0 * lid)),
            spot((ax + 4.0, ay + 34.0 * (1.0 - lid))),
        );
        path.close();
        path.build().ok()
    }

    fn stroke(&self, thick: f32) -> PathBuilder {
        let style = PathStyle::Stroke(StrokeOptions {
            line_width: f32::from(self.long(thick)),
            line_cap: LineCap::Butt,
            line_join: LineJoin::Round,
            ..StrokeOptions::default()
        });
        PathBuilder::stroke(self.long(thick)).with_style(style)
    }

    fn through(&self, spots: &[Spot], thick: f32, is_closed: bool) -> Option<Path> {
        let (first, rest) = spots.split_first()?;
        let mut path = self.stroke(thick);
        path.move_to(self.at(*first));
        for spot in rest {
            path.line_to(self.at(*spot));
        }
        if is_closed {
            path.close();
        }
        path.build().ok()
    }

    pub fn border(&self, thick: f32) -> Option<Path> {
        self.through(&BORDER, thick, true)
    }

    pub fn run(&self, from: f32, long: f32, thick: f32) -> Option<Path> {
        self.through(&stretch(&BORDER, from, long), thick, false)
    }

    fn trace_eye(&self, path: &mut PathBuilder) {
        let large = if self.is_small() { LARGE_EYE } else { 1.0 };
        self.trace(path, EYE_FROM, &EYE, |(x, y)| {
            (
                PUPIL.0 + (x - PUPIL.0) * large,
                PUPIL.1 + (y - PUPIL.1) * large,
            )
        });
    }

    fn trace(
        &self,
        path: &mut PathBuilder,
        from: Spot,
        steps: &[Step],
        sized: impl Fn(Spot) -> Spot,
    ) {
        let spot = |spot: Spot| self.at(sized(spot));
        path.move_to(spot(from));
        for step in steps {
            match *step {
                Step::Line(to) => path.line_to(spot(to)),
                Step::Tip(feather, (x, y)) => {
                    let sway = self.stance.sway[feather];
                    path.line_to(spot((x + sway, y + sway * LIFT[feather])));
                }
                Step::Curve(first, second, to) => {
                    path.cubic_bezier_to(spot(to), spot(first), spot(second));
                }
            }
        }
        path.close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SQUARE: [Spot; 4] = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];

    #[test]
    fn the_mark_is_written_as_the_icon_draws_it() {
        let icon = include_str!("../../../../assets/icon/usta-mark.svg");
        let outline = format!(" d=\"{}\"", written());
        assert!(icon.contains(&outline), "{outline}");
        let [left, top, wide, high] = FIELD;
        let field = format!("viewBox=\"{left} {top} {wide} {high}\"");
        assert!(icon.contains(&field), "{field}");
    }

    #[test]
    fn a_light_runs_along_the_border_and_over_its_end() {
        assert_eq!(stretch(&SQUARE, 0.0, 0.25), [(0.0, 0.0), (10.0, 0.0)]);
        let round = stretch(&SQUARE, 0.875, 0.25);
        assert_eq!(round, [(0.0, 5.0), (0.0, 0.0), (5.0, 0.0)]);
    }

    #[test]
    fn the_border_leaves_the_head_only_between_the_feathers() {
        let is_out = |spot: &&Spot| !holds(&OUTLINE, **spot);
        let out = BORDER.iter().filter(is_out).count();
        assert!(out * 5 < BORDER.len(), "{out} of {}", BORDER.len());
    }
}
