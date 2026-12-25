use std::f32::consts::PI;
use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{Canvas, Hsla, Path, PathBuilder, Pixels, Point, Window, canvas, point, px};

use crate::motion::{left, opened};
use crate::tokens::size::{MARK, ROW};

const FOLDED: f32 = 204.0;
const FEATHERS: [(f32, f32); 5] = [
    (148.0, 36.0),
    (164.0, 34.0),
    (180.0, 31.0),
    (196.0, 27.0),
    (212.0, 23.0),
];
const FIRST: Duration = Duration::from_millis(80);
const NEXT: Duration = Duration::from_millis(40);
const APPEARS: Duration = Duration::from_millis(80);
const FOLDS: Duration = Duration::from_millis(820);
const FADES: Duration = Duration::from_millis(920);
const FADED: Duration = Duration::from_millis(180);
pub const LASTS: Duration = Duration::from_millis(1_200);
const ROOT: f32 = 8.0;
const WIDE: Pixels = px(40.0);
const TALL: Pixels = px(40.0);
const UNDER: f32 = 24.0;
const AIR: f32 = 1.0;
const QUILL: f32 = 0.08;
const HALF: f32 = 0.17;
const LEAN: f32 = 0.72;
const BELLY: f32 = 0.78;
const POINT: f32 = 0.72;
const BEND: f32 = 0.05;
const STEM: f32 = 0.012;
const STEPS: usize = 10;

fn share(passed: Duration, from: Duration, whole: Duration) -> f32 {
    let since = passed.saturating_sub(from);
    (since.as_secs_f32() / whole.as_secs_f32()).min(1.0)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Feather {
    angle: f32,
    long: f32,
    seen: f32,
}

fn feather(at: usize, passed: Duration) -> Feather {
    let (angle, long) = FEATHERS[at];
    let begins = FIRST + NEXT * at as u32;
    let spread = opened(passed.saturating_sub(begins)) * (1.0 - left(passed.saturating_sub(FOLDS)));
    Feather {
        angle: FOLDED + (angle - FOLDED) * spread,
        long,
        seen: share(passed, begins, APPEARS) * (1.0 - share(passed, FADES, FADED)),
    }
}

fn profile(at: f32) -> f32 {
    let peak = BELLY / (BELLY + POINT);
    let top = peak.powf(BELLY) * (1.0 - peak).powf(POINT);
    at.powf(BELLY) * (1.0 - at).powf(POINT) / top
}

impl Feather {
    fn spot(&self, root: Point<Pixels>, along: f32, across: f32) -> Point<Pixels> {
        let across = across + BEND * (PI * along).sin();
        let turned = self.angle.to_radians();
        let (sin, cos) = turned.sin_cos();
        let (along, across) = (along * self.long, across * self.long);
        root + point(
            px(along * cos - across * sin),
            px(-along * sin - across * cos),
        )
    }

    fn outline(&self, root: Point<Pixels>, air: f32) -> Option<Path> {
        let air = air / self.long;
        let steps = (0..=STEPS).map(|step| step as f32 / STEPS as f32);
        let edge = |share: f32, side: f32| {
            let along = QUILL + (1.0 - QUILL) * share;
            let wide = (HALF * side.abs() * profile(share)).max(STEM) + air;
            self.spot(root, along, wide * side.signum())
        };
        let mut path = PathBuilder::fill();
        path.move_to(self.spot(root, 0.0, -STEM - air));
        for share in steps.clone() {
            path.line_to(edge(share, -LEAN));
        }
        for share in steps.rev() {
            path.line_to(edge(share, 1.0));
        }
        path.line_to(self.spot(root, 0.0, STEM + air));
        path.close();
        path.build().ok()
    }

    fn paint(&self, root: Point<Pixels>, (ink, ground): (Hsla, Hsla), window: &mut Window) {
        if self.seen <= 0.0 {
            return;
        }
        for (air, color) in [(AIR, ground), (0.0, ink)] {
            if let Some(outline) = self.outline(root, air) {
                window.paint_path(outline, color.opacity(self.seen));
            }
        }
    }
}

pub fn wing(passed: Duration, ink: Hsla, ground: Hsla) -> Canvas<()> {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let root = bounds.top_right() + point(-px(AIR), px(UNDER));
            for at in 0..FEATHERS.len() {
                feather(at, passed).paint(root, (ink, ground), window);
            }
        },
    )
    .absolute()
    .right(MARK.px() / 2.0 + px(ROOT - AIR))
    .top(ROW.px() / 2.0 - px(UNDER))
    .w(WIDE)
    .h(TALL)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(milliseconds: u64) -> [Feather; FEATHERS.len()] {
        std::array::from_fn(|at| feather(at, Duration::from_millis(milliseconds)))
    }

    #[test]
    fn the_wing_stands_open_in_the_middle() {
        for (feather, (angle, _)) in all(600).iter().zip(FEATHERS) {
            assert!((feather.angle - angle).abs() < 3.0, "{feather:?}");
            assert_eq!(feather.seen, 1.0);
        }
    }

    #[test]
    fn nothing_of_the_wing_is_left_at_the_ends() {
        for moment in [0, 80, 1_100, LASTS.as_millis() as u64] {
            assert_eq!(all(moment)[0].seen, 0.0, "{moment}");
        }
        assert!(all(1_200).iter().all(|feather| feather.seen == 0.0));
    }

    #[test]
    fn the_wing_stays_in_its_field() {
        let root = point(WIDE - px(AIR), px(UNDER));
        for moment in (0..=1_200).step_by(40) {
            for feather in all(moment) {
                for step in 0..=STEPS {
                    let along = step as f32 / STEPS as f32;
                    let tip = feather.spot(root, along, 0.0);
                    assert!(tip.x >= Pixels::ZERO && tip.x <= WIDE, "{tip:?}");
                    assert!(tip.y >= Pixels::ZERO && tip.y <= TALL, "{tip:?}");
                }
            }
        }
    }
}
