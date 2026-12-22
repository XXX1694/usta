mod shape;

use std::f32::consts::TAU;
use std::hash::{DefaultHasher, Hash, Hasher};

use ade_core::Toil;
use gpui_kit::prelude::*;
use gpui_kit::{
    Bounds, Canvas, ContentMask, ElementId, Hsla, Pixels, Point, Window, canvas, fill,
    linear_color_stop, linear_gradient, point, px, size,
};

use crate::tokens::mix;
use shape::{Frame, PUPIL, Stance};

const ROWS: usize = 6;
const GHOST: f32 = 0.18;
const WRITTEN_IN: f32 = 0.4;
const WIPED_FROM: f32 = 0.9;
const CURSOR: f32 = 44.0;
const TOP: f32 = 48.0;
const LEFT: f32 = 60.0;
const WIDE: f32 = 416.0;
const GAP: f32 = 22.0;
const BANDS: usize = 12;
const COLD: f32 = 0.6;
const HEAT: f32 = 0.3;
const WAVES: f32 = 1.0;
const SWAY: f32 = 15.0;
const SWING: f32 = 19.0;
const LOWERED: f32 = 5.0;
const FOLLOWS: f32 = 0.2;
const SPREAD: f32 = 12.0;
const REACH: f32 = 350.0;
const BEAM: f32 = 0.75;
const PHASE_BITS: u64 = 0xffff;
const PHASE_SCALE: f32 = 65_536.0;
const DIMMED: f32 = 0.52;
const HALOS: [(f32, f32); 3] = [(150.0, 0.14), (104.0, 0.2), (66.0, 0.3)];
const FLASH: f32 = 0.9;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mood {
    Still,
    At(Toil, f32),
    Proud(f32),
}

#[derive(Clone, Copy)]
pub struct Ink {
    pub body: Hsla,
    pub spark: Hsla,
    pub glow: Hsla,
}

pub fn phase(id: &ElementId) -> f32 {
    let mut hasher = DefaultHasher::new();
    id.hash(&mut hasher);
    (hasher.finish() & PHASE_BITS) as f32 / PHASE_SCALE
}

pub fn berkut(extent: Pixels, ink: Ink, mood: Mood) -> Canvas<()> {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| paint(bounds.origin, extent, ink, mood, window),
    )
    .flex_none()
    .size(extent)
}

fn paint(origin: Point<Pixels>, side: Pixels, ink: Ink, mood: Mood, window: &mut Window) {
    match mood {
        Mood::Still => body(&frame(origin, side, Stance::default()), ink.body, window),
        Mood::At(Toil::Thinks, at) => thinks(origin, side, ink, at, window),
        Mood::At(Toil::Reads, at) => reads(origin, side, ink, at, window),
        Mood::At(Toil::Writes, at) => writes(origin, side, ink, at, window),
        Mood::Proud(at) => proud(origin, side, ink, at, window),
    }
}

fn frame(origin: Point<Pixels>, side: Pixels, stance: Stance) -> Frame {
    Frame::new(origin, side, stance)
}

fn body(frame: &Frame, color: Hsla, window: &mut Window) {
    if let Some(head) = frame.head() {
        window.paint_path(head, color);
    }
}

fn eye(frame: &Frame, color: Hsla, window: &mut Window) {
    if let Some(eye) = frame.eye() {
        window.paint_path(eye, color);
    }
}

fn within(frame: &Frame, from: (f32, f32), to: (f32, f32), color: Hsla, window: &mut Window) {
    if to.0 <= from.0 || to.1 <= from.1 {
        return;
    }
    let bounds = Bounds::from_corners(frame.at(from), frame.at(to));
    window.with_content_mask(Some(ContentMask { bounds }), |window| {
        body(frame, color, window);
    });
}

fn smooth(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

fn line_length(turn: f32) -> (f32, bool) {
    let written = (turn / WRITTEN_IN).clamp(0.0, 1.0);
    let wiped = smooth((turn - WIPED_FROM) / (1.0 - WIPED_FROM));
    let length = (1.0 - (1.0 - written).powf(1.6) - wiped).max(0.0);
    (length, written < 1.0)
}

fn writes(origin: Point<Pixels>, side: Pixels, ink: Ink, at: f32, window: &mut Window) {
    let frame = frame(origin, side, Stance::default());
    body(&frame, ink.body.opacity(GHOST), window);
    let step = (shape_height()) / ROWS as f32;
    for row in 0..ROWS {
        let turn = (at - row as f32 / ROWS as f32).rem_euclid(1.0);
        let (length, writing) = line_length(turn);
        let (from, to) = (TOP + row as f32 * step, TOP + (row + 1) as f32 * step - GAP);
        let end = LEFT + WIDE * length;
        within(&frame, (LEFT, from), (end, to), ink.body, window);
        if writing {
            let begin = (end - CURSOR).max(LEFT);
            within(&frame, (begin, from), (end, to), ink.spark, window);
        }
    }
}

const fn shape_height() -> f32 {
    428.0
}

fn heat(band: f32, at: f32) -> f32 {
    let wave = (at * WAVES).rem_euclid(1.0);
    let front = -HEAT + (1.0 + 2.0 * HEAT) * wave;
    smooth(1.0 - (band - front).abs() / HEAT)
}

fn thinks(origin: Point<Pixels>, side: Pixels, ink: Ink, at: f32, window: &mut Window) {
    let sway = |feather: f32| (at * WAVES * TAU - feather * 0.9).sin() * SWAY;
    let stance = Stance {
        sway: [sway(0.0) * 0.7, sway(1.0), sway(2.0) * 1.2],
        ..Stance::default()
    };
    let frame = frame(origin, side, stance);
    let step = shape_height() / BANDS as f32;
    for band in 0..BANDS {
        let up = 1.0 - (band as f32 + 0.5) / BANDS as f32;
        let warm = heat(up, at);
        let color = mix(ink.body, ink.spark, warm * warm * 0.75);
        let from = TOP + band as f32 * step;
        within(
            &frame,
            (0.0, from),
            (LEFT + WIDE + SWAY, from + step),
            color.opacity(COLD + (1.0 - COLD) * warm),
            window,
        );
    }
    let met = heat(0.7, at);
    if met > 0.0 {
        eye(&frame, ink.spark.opacity(met), window);
    }
}

fn reads(origin: Point<Pixels>, side: Pixels, ink: Ink, at: f32, window: &mut Window) {
    let swing = -(at * TAU).cos() * SWING;
    let stance = Stance {
        tilt: swing * FOLLOWS,
        ..Stance::default()
    };
    let frame = frame(origin, side, stance);
    body(&frame, ink.body, window);
    eye(&frame, ink.spark, window);
    if let Some(beam) = frame.beam(swing + LOWERED, SPREAD, REACH) {
        window.paint_path(
            beam,
            linear_gradient(
                90.0,
                linear_color_stop(ink.spark.opacity(BEAM), 0.0),
                linear_color_stop(ink.body.opacity(0.0), 1.0),
            ),
        );
    }
}

fn proud(origin: Point<Pixels>, side: Pixels, ink: Ink, at: f32, window: &mut Window) {
    let frame = frame(origin, side, Stance::default());
    let lit = smooth((at - 0.12) / 0.2);
    let flash = lit * (1.0 - smooth((at - 0.32) / 0.6));
    let dimmed = 1.0 - (1.0 - DIMMED) * smooth(at / 0.14);
    body(&frame, ink.body.opacity(dimmed), window);
    let center = frame.at(PUPIL);
    for (reach, strength) in HALOS {
        let radius = frame.long(reach * (1.0 + FLASH * flash));
        let corner = center - point(radius, radius);
        let halo = Bounds::new(corner, size(radius * 2.0, radius * 2.0));
        window.paint_quad(
            fill(halo, ink.glow.opacity(strength * lit)).corner_radii(radius.max(px(0.0))),
        );
    }
    eye(&frame, ink.spark.opacity(lit), window);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_written_then_kept_then_wiped() {
        assert_eq!(line_length(0.0).0, 0.0);
        assert!(line_length(0.2).0 > 0.5 && line_length(0.2).1);
        assert_eq!(line_length(0.6), (1.0, false));
        assert!(line_length(0.999).0 < 0.01);
    }

    #[test]
    fn the_heat_rises_from_the_feathers_and_leaves_at_the_crown() {
        let warmest = |at: f32| {
            (0..=20)
                .map(|step| step as f32 / 20.0)
                .max_by(|a, b| heat(*a, at / WAVES).total_cmp(&heat(*b, at / WAVES)))
                .unwrap_or_default()
        };
        assert!(warmest(0.24) < warmest(0.5) && warmest(0.5) < warmest(0.76));
        assert_eq!(heat(0.5, 0.0), 0.0);
        assert_eq!(heat(0.5, 1.0 / WAVES), 0.0);
    }

    #[test]
    fn every_animation_ends_where_it_began() {
        for row in 0..ROWS {
            let turn = |at: f32| (at - row as f32 / ROWS as f32).rem_euclid(1.0);
            assert_eq!(line_length(turn(0.0)), line_length(turn(1.0)));
        }
        assert!((heat(0.3, 0.0) - heat(0.3, 1.0)).abs() < f32::EPSILON);
    }
}
