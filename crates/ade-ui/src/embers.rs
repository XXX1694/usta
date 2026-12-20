use std::f32::consts::TAU;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::LazyLock;

use gpui_kit::component::Icon;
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
const VIEW: f32 = 100.0;

static RESTING: LazyLock<String> = LazyLock::new(resting_svg);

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

fn resting_svg() -> String {
    let center = VIEW / 2.0;
    let radius = VIEW * (SMALL + (LARGE - SMALL) * MIDDLE) / 2.0;
    let dots: String = (0..=RING)
        .map(|index| {
            let ember = ember(0, index);
            format!(
                r#"<circle cx="{:.2}" cy="{:.2}" r="{radius:.2}"/>"#,
                center + ember.x * VIEW * SPREAD,
                center + ember.y * VIEW * SPREAD,
            )
        })
        .collect();
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {VIEW} {VIEW}" fill-opacity="{REST}">{dots}</svg>"#
    )
}

pub fn resting_icon() -> Icon {
    Icon::default().data(RESTING.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_resting_mark_draws_every_ember_inside_its_box() {
        let drawn = resting_svg();
        assert_eq!(drawn.matches("<circle").count(), RING + 1);
        assert!(drawn.contains(r#"cx="50.00" cy="50.00""#));
        assert!(drawn.contains(r#"cx="77.00" cy="50.00""#));
        for circle in drawn.split("<circle").skip(1) {
            let value = |name: &str| -> f32 {
                circle
                    .split(&format!(" {name}=\""))
                    .nth(1)
                    .and_then(|rest| rest.split('"').next())
                    .and_then(|text| text.parse().ok())
                    .unwrap_or(f32::NAN)
            };
            let (x, y, r) = (value("cx"), value("cy"), value("r"));
            assert!(r > 0.0, "{circle}");
            assert!(x - r >= 0.0 && x + r <= VIEW, "{circle}");
            assert!(y - r >= 0.0 && y + r <= VIEW, "{circle}");
        }
    }
}
