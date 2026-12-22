use std::f32::consts::TAU;
use std::hash::{DefaultHasher, Hash, Hasher};

use gpui_kit::prelude::*;
use gpui_kit::{Bounds, Canvas, ElementId, Hsla, Pixels, canvas, fill, point, px, size};

const RING: usize = 6;
const SPREAD: f32 = 0.27;
const SMALL: f32 = 0.15;
const LARGE: f32 = 0.24;
const DIM: f32 = 0.25;
const REST: f32 = 0.7;
const MIDDLE: f32 = 0.5;
const SWELL_LAG: f32 = 1.0;
const SPEEDS: [f32; 3] = [1.0, 2.0, 3.0];
const PHASE_BITS: u64 = 0xffff;
const PHASE_SCALE: f32 = 65_536.0;
const SPEED_SHIFT: u32 = 16;

struct Ember {
    x: f32,
    y: f32,
    phase: f32,
    speed: f32,
}

pub fn seed(id: &ElementId) -> u64 {
    let mut hasher = DefaultHasher::new();
    id.hash(&mut hasher);
    hasher.finish()
}

fn ember(seed: u64, index: usize) -> Ember {
    let (x, y) = if index == 0 {
        (0.0, 0.0)
    } else {
        let angle = (index - 1) as f32 * TAU / RING as f32;
        (angle.cos(), angle.sin())
    };
    let mut hasher = DefaultHasher::new();
    (seed, index).hash(&mut hasher);
    let bits = hasher.finish();
    let pick = usize::try_from(bits >> SPEED_SHIFT).unwrap_or(0) % SPEEDS.len();
    Ember {
        x,
        y,
        phase: (bits & PHASE_BITS) as f32 / PHASE_SCALE * TAU,
        speed: SPEEDS[pick],
    }
}

fn wave(turn: f32) -> f32 {
    MIDDLE + MIDDLE * turn.sin()
}

pub fn embers(extent: Pixels, color: Hsla, at: Option<f32>, seed: u64) -> Canvas<()> {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let side = f32::from(extent);
            let center = side / 2.0;
            for index in 0..=RING {
                let ember = ember(seed, index);
                let (strength, swell) = match at {
                    Some(at) => {
                        let turn = TAU * at * ember.speed + ember.phase;
                        (DIM + (1.0 - DIM) * wave(turn), wave(turn + SWELL_LAG))
                    }
                    None => (REST, MIDDLE),
                };
                let diameter = side * (SMALL + (LARGE - SMALL) * swell);
                let corner = point(
                    bounds.origin.x + px(center + ember.x * side * SPREAD - diameter / 2.0),
                    bounds.origin.y + px(center + ember.y * side * SPREAD - diameter / 2.0),
                );
                let dot = Bounds::new(corner, size(px(diameter), px(diameter)));
                window.paint_quad(
                    fill(dot, color.opacity(strength)).corner_radii(px(diameter / 2.0)),
                );
            }
        },
    )
    .flex_none()
    .size(extent)
}
