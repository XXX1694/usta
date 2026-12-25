mod shape;

use std::f32::consts::TAU;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::LazyLock;

use ade_core::Toil;
use gpui_kit::prelude::*;
use gpui_kit::{
    Bounds, Canvas, ContentMask, ElementId, Hsla, Pixels, Point, Window, canvas, fill,
    linear_color_stop, linear_gradient, point, px, size,
};

use crate::tokens::mix;
use shape::{FEATHERS, Frame, HIGH, PUPIL, Spot, Stance, inside, span};

const FEW_ROWS: usize = 6;
const ROWS: usize = 10;
const GHOST: f32 = 0.36;
const WRITTEN: f32 = 0.6;
const JOINS: f32 = 0.09;
const LEAVES: f32 = 0.78;
const OVERLAP: f32 = 1.12;
const TOP: f32 = 60.0;
const TALL: f32 = 400.0;
const MARGIN: f32 = 16.0;
const WIDE_GAP: f32 = 20.0;
const GAP: f32 = 11.0;
const WIDE_CURSOR: f32 = 44.0;
const CURSOR: f32 = 20.0;
const DIM: f32 = 0.3;
pub const DENSE: f32 = 0.76;
const MIND: Spot = (262.0, 176.0);
const FAR: f32 = 330.0;
const WAVE_FROM: f32 = -0.2;
const WAVE_LONG: f32 = 1.7;
const AHEAD: f32 = 0.08;
const BEHIND: f32 = 0.2;
const RESTING: f32 = 0.5;
const WARM: f32 = 0.6;
const SWAY: f32 = 10.0;
const LOOSE: [f32; FEATHERS] = [0.7, 1.0, 1.05, 0.8, 0.4];
const LINES: usize = 4;
const HIGHEST: f32 = -12.0;
const LINE: f32 = 14.0;
const LEVEL: f32 = 9.0;
const JUMPS: f32 = 0.8;
const FOLLOWS: f32 = 0.22;
const SPREAD: f32 = 10.0;
const REACH: f32 = 370.0;
const NEAR: f32 = 0.7;
const BEAM: f32 = 0.9;
const PHASE_BITS: u64 = 0xffff;
const PHASE_SCALE: f32 = 65_536.0;
const DIMMED: f32 = 0.52;
const HALOS: [(f32, f32); 3] = [(150.0, 0.14), (104.0, 0.2), (66.0, 0.3)];
const FLASH: f32 = 0.9;

struct Grid {
    pitch: f32,
    rest: f32,
    grows: f32,
    edge: f32,
}

const COARSE: Grid = Grid {
    pitch: 46.0,
    rest: 9.0,
    grows: 11.0,
    edge: 6.0,
};
const FINE: Grid = Grid {
    pitch: 24.0,
    rest: 4.0,
    grows: 6.4,
    edge: 6.0,
};

static COARSE_DOTS: LazyLock<Vec<Spot>> = LazyLock::new(|| COARSE.dots());
static FINE_DOTS: LazyLock<Vec<Spot>> = LazyLock::new(|| FINE.dots());

impl Grid {
    fn dots(&self) -> Vec<Spot> {
        let step = self.pitch * 0.866;
        let count = (HIGH / step) as usize + 2;
        (0..count * count)
            .map(|index| {
                let (row, column) = (index / count, index % count);
                let shift = if row % 2 == 1 { 0.5 } else { 0.0 };
                (
                    36.0 + (column as f32 + shift) * self.pitch,
                    TOP + row as f32 * step,
                )
            })
            .filter(|(x, y)| {
                [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)]
                    .iter()
                    .all(|(across, down)| inside((x + across * self.edge, y + down * self.edge)))
            })
            .collect()
    }
}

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
    pub is_dense: bool,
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
        Mood::At(Toil::Thinks | Toil::Waits | Toil::Checks, at) => {
            thinks(origin, side, ink, at, window)
        }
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

fn ease(share: f32) -> f32 {
    1.0 - (1.0 - share.clamp(0.0, 1.0)).powf(1.3)
}

fn typed(at: f32, row: usize, rows: usize) -> f32 {
    let pen = at / WRITTEN * (rows as f32 + OVERLAP - 1.0);
    ((pen - row as f32) / OVERLAP).clamp(0.0, 1.0)
}

fn joined(at: f32) -> f32 {
    smooth((at - WRITTEN) / JOINS)
}

fn kept(at: f32) -> f32 {
    1.0 - smooth((at - LEAVES) / (1.0 - LEAVES))
}

fn ghost(at: f32) -> f32 {
    GHOST * (1.0 - joined(at) * kept(at))
}

fn writes(origin: Point<Pixels>, side: Pixels, ink: Ink, at: f32, window: &mut Window) {
    let frame = frame(origin, side, Stance::default());
    let (join, stays) = (joined(at), kept(at));
    let color = ink.body.opacity(stays);
    body(&frame, ink.body.opacity(ghost(at)), window);
    if join >= 1.0 {
        body(&frame, color, window);
        let glint = 1.0 - smooth((at - WRITTEN - JOINS) / 0.16);
        eye(&frame, ink.spark.opacity(glint * stays), window);
        return;
    }
    let (rows, gap, cursor) = if frame.is_small() {
        (FEW_ROWS, WIDE_GAP, WIDE_CURSOR)
    } else {
        (ROWS, GAP, CURSOR)
    };
    let step = TALL / rows as f32;
    let gap = gap * (1.0 - join);
    for row in 0..rows {
        let done = typed(at, row, rows);
        if done <= 0.0 {
            break;
        }
        let from = TOP + row as f32 * step;
        let (left, right) = span(from, from + step);
        let (left, right) = (left - MARGIN, right + MARGIN);
        let end = left + (right - left) * ease(done);
        let (from, to) = (from + gap / 2.0, from + step - gap / 2.0);
        within(&frame, (left, from), (end, to), color, window);
        if done < 1.0 {
            let begin = (end - cursor).max(left);
            within(&frame, (begin, from), (end, to), ink.spark, window);
        }
    }
}

fn lift(away: f32, at: f32) -> f32 {
    let front = WAVE_FROM + WAVE_LONG * at;
    let wide = if away > front { AHEAD } else { BEHIND };
    (-((away - front) / wide).powi(2)).exp()
}

fn thinks(origin: Point<Pixels>, side: Pixels, ink: Ink, at: f32, window: &mut Window) {
    let mut sway = [0.0; FEATHERS];
    for (feather, sway) in sway.iter_mut().enumerate() {
        *sway = (at * TAU - feather as f32 * 0.75).sin() * SWAY * LOOSE[feather];
    }
    let stance = Stance {
        sway,
        ..Stance::default()
    };
    let frame = frame(origin, side, stance);
    let seen = if ink.is_dense { DENSE } else { DIM };
    body(&frame, ink.body.opacity(seen), window);
    let (grid, dots) = if frame.is_small() {
        (&COARSE, &COARSE_DOTS)
    } else {
        (&FINE, &FINE_DOTS)
    };
    for dot in dots.iter() {
        let warm = lift((dot.0 - MIND.0).hypot(dot.1 - MIND.1) / FAR, at);
        let radius = frame.long(grid.rest + grid.grows * warm);
        let corner = frame.at(*dot) - point(radius, radius);
        let bounds = Bounds::new(corner, size(radius * 2.0, radius * 2.0));
        let color = mix(ink.body, ink.spark, warm * WARM);
        window.paint_quad(
            fill(bounds, color.opacity(RESTING + (1.0 - RESTING) * warm)).corner_radii(radius),
        );
    }
    eye(&frame, ink.spark.opacity(lift(0.0, at)), window);
}

struct Glance {
    aim: f32,
    reach: f32,
}

fn glance(at: f32) -> Glance {
    let now = at.rem_euclid(1.0) * LINES as f32;
    let line = (now as usize).min(LINES - 1);
    let part = now - line as f32;
    let jump = smooth((part - JUMPS) / (1.0 - JUMPS));
    let height = |line: usize| HIGHEST + LINE * (line % LINES) as f32;
    let along = smooth(part / JUMPS) * (1.0 - jump);
    Glance {
        aim: height(line) + (height(line + 1) - height(line)) * jump,
        reach: REACH * (NEAR + (1.0 - NEAR) * along),
    }
}

fn reads(origin: Point<Pixels>, side: Pixels, ink: Ink, at: f32, window: &mut Window) {
    let Glance { aim, reach } = glance(at);
    let stance = Stance {
        tilt: (aim - LEVEL) * FOLLOWS,
        ..Stance::default()
    };
    let frame = frame(origin, side, stance);
    if let Some(beam) = frame.beam(aim, SPREAD, reach) {
        window.paint_path(
            beam,
            linear_gradient(
                90.0,
                linear_color_stop(ink.spark.opacity(BEAM), 0.0),
                linear_color_stop(ink.body.opacity(0.0), 1.0),
            ),
        );
    }
    body(&frame, ink.body, window);
    eye(&frame, ink.spark, window);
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
    use std::time::Duration;

    use super::*;
    use crate::tokens::motion;

    fn is_whole(share: f32) -> bool {
        (share - 1.0).abs() < 1e-4
    }

    #[test]
    fn the_lines_are_written_from_the_top_and_join_into_a_head() {
        assert_eq!(typed(0.0, 0, FEW_ROWS), 0.0);
        let middle = WRITTEN / 2.0;
        assert_eq!(typed(middle, 0, FEW_ROWS), 1.0);
        assert_eq!(typed(middle, FEW_ROWS - 1, FEW_ROWS), 0.0);
        assert!(is_whole(typed(WRITTEN, FEW_ROWS - 1, FEW_ROWS)));
        assert_eq!(joined(WRITTEN), 0.0);
        assert!(is_whole(joined(WRITTEN + JOINS)));
    }

    #[test]
    fn a_written_head_leaves_slowly_and_never_goes_out() {
        let leaves = motion::MARK.mul_f32(1.0 - LEAVES);
        assert!(leaves >= Duration::from_millis(400), "{leaves:?}");
        assert_eq!(kept(WRITTEN + JOINS), 1.0, "it is whole before it leaves");
        for step in 0..=100 {
            let at = step as f32 / 100.0;
            let whole = joined(at) * kept(at);
            let shown = 1.0 - (1.0 - whole) * (1.0 - ghost(at));
            assert!(shown > DIM, "{shown} at {at}");
        }
    }

    #[test]
    fn a_thought_starts_behind_the_eye_and_leaves_at_the_feathers() {
        let warmest = |at: f32| {
            (0..=20)
                .map(|step| step as f32 / 20.0)
                .max_by(|a, b| lift(*a, at).total_cmp(&lift(*b, at)))
                .unwrap_or_default()
        };
        assert!(warmest(0.2) < warmest(0.4) && warmest(0.4) < warmest(0.65));
    }

    #[test]
    fn every_animation_ends_where_it_began() {
        assert_eq!(kept(1.0), 0.0);
        assert_eq!(ghost(0.0), ghost(1.0));
        assert_eq!(typed(0.0, 0, ROWS), 0.0);
        for away in [0.0, 0.5, 1.0] {
            assert!(lift(away, 0.0) < 0.01 && lift(away, 1.0) < 0.01);
        }
        assert!((glance(0.0).aim - glance(1.0).aim).abs() < f32::EPSILON);
        assert!((glance(0.0).reach - glance(0.9999).reach).abs() < 1.0);
    }

    #[test]
    fn the_dots_fill_the_head_and_spare_the_eye() {
        for dots in [&COARSE_DOTS, &FINE_DOTS] {
            assert!(dots.len() > 30);
            assert!(dots.iter().all(|dot| inside(*dot)));
        }
        assert!(!inside(PUPIL));
    }
}
