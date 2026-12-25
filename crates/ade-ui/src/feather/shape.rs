use std::f32::consts::PI;

use super::seed::{Pattern, Side, Traits};

pub const HIGH: f32 = 100.0;
const SPINE: [Spot; 3] = [(20.0, 82.0), (44.0, 46.0), (86.0, 13.0)];
const NEAR: f32 = 0.01;
const VANE_FROM: f32 = 0.08;
const BEYOND: f32 = 1.2;
const LEAST: f32 = 0.004;
const TOUCHES: f32 = 0.001;
const SMALL: Size = Size {
    cells: Some(24),
    air: 0.0,
    gap: 3.4,
    steps: 2,
    bars: 3.0,
    least_cut: 0.1,
    base: 7.0,
    tip: 2.4,
};
const USUAL: Size = Size {
    cells: None,
    air: 0.009,
    gap: 1.9,
    steps: 4,
    bars: 7.0,
    least_cut: 0.0,
    base: 3.4,
    tip: 0.7,
};
const LARGE: Size = Size {
    air: 0.0065,
    ..USUAL
};
const SMALL_UNDER: f32 = 32.0;
const LARGE_FROM: f32 = 64.0;
const STEM_ENDS: f32 = 0.9;
const STEM_STEPS: usize = 16;
const QUILL: f32 = 9.0;

pub type Spot = (f32, f32);
type Span = (f32, f32);

struct Size {
    cells: Option<usize>,
    air: f32,
    gap: f32,
    steps: usize,
    bars: f32,
    least_cut: f32,
    base: f32,
    tip: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Bright,
    Quiet,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Barb {
    pub side: Side,
    pub tone: Tone,
    pub from: f32,
    pub to: f32,
    pub outer: Vec<Spot>,
    pub inner: Vec<Spot>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub barbs: Vec<Barb>,
    pub stem: Vec<Spot>,
}

impl Barb {
    pub fn middle(&self) -> f32 {
        f32::midpoint(self.from, self.to)
    }

    pub fn grown(&self, share: f32) -> Vec<Spot> {
        let ends = self.outer.iter().zip(&self.inner);
        let ends = ends.map(|(end, root)| {
            (
                root.0 + (end.0 - root.0) * share,
                root.1 + (end.1 - root.1) * share,
            )
        });
        ends.chain(self.inner.iter().rev().copied()).collect()
    }
}

impl Shape {
    pub fn of(traits: &Traits, side: f32) -> Self {
        let size = match side {
            side if side < SMALL_UNDER => &SMALL,
            side if side >= LARGE_FROM => &LARGE,
            _ => &USUAL,
        };
        let of_side = |side| traits.barbs_of(side, size);
        Self {
            barbs: [Side::Back, Side::Front]
                .into_iter()
                .flat_map(of_side)
                .collect(),
            stem: traits.stem(size),
        }
    }
}

impl Side {
    fn sign(self) -> f32 {
        match self {
            Side::Back => 1.0,
            Side::Front => -1.0,
        }
    }
}

fn moved(from: Spot, along: Spot, by: f32) -> Spot {
    (from.0 + along.0 * by, from.1 + along.1 * by)
}

fn raised(value: f32, by: f32) -> f32 {
    (by * value.max(0.0).ln()).exp()
}

fn along(share: f32) -> f32 {
    VANE_FROM + (1.0 - VANE_FROM) * share
}

fn toward(from: Spot, to: Spot) -> Spot {
    let (across, down) = (to.0 - from.0, to.1 - from.1);
    let long = across.hypot(down);
    (across / long, down / long)
}

impl Traits {
    fn spine(&self, at: f32) -> Spot {
        let [from, bend, to] = SPINE;
        let bend = (bend.0 + self.bend, bend.1 + self.bend);
        let left = 1.0 - at;
        let curve = |from: f32, bend: f32, to: f32| {
            left * left * from + 2.0 * left * at * bend + at * at * to
        };
        (curve(from.0, bend.0, to.0), curve(from.1, bend.1, to.1))
    }

    fn across(&self, at: f32) -> Spot {
        let (before, after) = ((at - NEAR).max(0.0), (at + NEAR).min(1.0));
        let (across, down) = toward(self.spine(before), self.spine(after));
        (-down, across)
    }

    fn profile(&self, at: f32) -> f32 {
        let (belly, point) = (self.belly, self.point);
        let wide = |at: f32| raised(at, belly) * raised(1.0 - at, point);
        wide(at) / wide(belly / (belly + point))
    }

    fn edge(&self, side: Side, at: f32) -> Spot {
        let wide = match side {
            Side::Back => self.width,
            Side::Front => self.width * self.lean,
        };
        let spot = along(at);
        let far = wide * self.profile(at) + BEYOND;
        moved(self.spine(spot), self.across(spot), side.sign() * far)
    }

    fn root(&self, side: Side, at: f32, gap: f32) -> Spot {
        let at = (at - self.slope * (PI * at).sin()).max(0.0);
        let spot = along(at);
        let far = gap * ((1.0 - at) * 4.0).min(1.0);
        moved(self.spine(spot), self.across(spot), side.sign() * far)
    }

    fn tone(&self, side: Side, at: f32, size: &Size) -> Tone {
        let is_quiet = match self.pattern {
            Pattern::Plain => false,
            Pattern::Bars => (at * size.bars) as usize % 2 == 1,
            Pattern::Tip => at > 0.66,
            Pattern::Side => side == Side::Front,
            Pattern::Girdle => at > 0.4 && at < 0.64,
        };
        match is_quiet {
            true => Tone::Quiet,
            false => Tone::Bright,
        }
    }

    fn left_of(&self, side: Side, (from, to): Span, size: &Size) -> Option<Span> {
        let cuts = self.notches.iter().filter(|notch| notch.side == side);
        let left = cuts.fold(Some((from, to)), |left, notch| {
            let (from, to) = left?;
            let end = notch.at + notch.open.max(size.least_cut);
            if to <= notch.at || from >= end {
                Some((from, to))
            } else if from < notch.at {
                Some((from, notch.at))
            } else {
                (to > end).then_some((end, to))
            }
        });
        left.filter(|(from, to)| to - from >= LEAST)
    }

    fn barbs_of(&self, side: Side, size: &Size) -> Vec<Barb> {
        let count = size.cells.unwrap_or(self.barbs);
        let mut found: Vec<Barb> = Vec::new();
        for index in 0..count {
            let mark = |index: usize| index as f32 / count as f32;
            let half = size.air / 2.0;
            let cell = (mark(index) + half, mark(index + 1) - half);
            let Some((from, to)) = self.left_of(side, cell, size) else {
                continue;
            };
            let spread = |(from, to): Span, step: usize| {
                from + (to - from) * step as f32 / size.steps as f32
            };
            let steps = 0..=size.steps;
            let barb = Barb {
                side,
                tone: self.tone(side, f32::midpoint(cell.0, cell.1), size),
                from,
                to,
                outer: steps
                    .clone()
                    .map(|step| self.edge(side, spread((from, to), step)))
                    .collect(),
                inner: steps
                    .map(|step| self.root(side, spread(cell, step), size.gap))
                    .collect(),
            };
            let joined = found.last_mut().filter(|last| {
                size.cells.is_some() && last.tone == barb.tone && (last.to - from).abs() < TOUCHES
            });
            match joined {
                Some(last) => {
                    last.to = barb.to;
                    last.outer.extend(barb.outer.into_iter().skip(1));
                    last.inner.extend(barb.inner.into_iter().skip(1));
                }
                None => found.push(barb),
            }
        }
        found
    }

    fn stem(&self, size: &Size) -> Vec<Spot> {
        let edge = |sign: f32, step: usize| {
            let share = step as f32 / STEM_STEPS as f32;
            let wide = size.base + (size.tip - size.base) * share;
            let at = STEM_ENDS * share;
            moved(self.spine(at), self.across(at), sign * wide / 2.0)
        };
        let from = self.spine(0.0);
        let quill = moved(from, toward(self.spine(0.04), from), QUILL);
        let up = (0..=STEM_STEPS).map(|step| edge(1.0, step));
        let down = (0..=STEM_STEPS).rev().map(|step| edge(-1.0, step));
        std::iter::once(quill).chain(up).chain(down).collect()
    }
}

#[cfg(test)]
mod tests {
    use ade_release::Release;

    use super::*;

    fn shape(tag: &str, side: f32) -> Shape {
        Shape::of(&Traits::of(&Release::tagged(tag).unwrap()), side)
    }

    #[track_caller]
    fn is_near(found: Spot, wanted: Spot) {
        let far = (found.0 - wanted.0).hypot(found.1 - wanted.1);
        assert!(far < 0.01, "{found:?} is not {wanted:?}");
    }

    #[test]
    fn a_feather_stands_where_it_was_drawn() {
        let small = shape("v0.6.0", 28.0);
        assert_eq!(small.barbs.len(), 4);
        is_near(small.barbs[0].outer[0], (25.437_308, 77.640_33));
        is_near(small.stem[0], (14.066_177, 88.766_81));
        let large = shape("v0.6.0", 96.0);
        assert_eq!(large.barbs.len(), 22);
        is_near(large.barbs[21].outer[4], (84.693_75, 12.112_208));
        let newest = shape("v0.5.2-beta.29", 96.0);
        assert_eq!(newest.barbs.len(), 26);
        is_near(newest.barbs[25].outer[4], (84.424_3, 11.875_004));
    }

    #[test]
    fn a_feather_stays_in_its_square_and_no_barb_is_empty() {
        for build in 1..80 {
            for side in [16.0, 28.0, 48.0, 96.0] {
                let shape = shape(&format!("v0.6.0-beta.{build}"), side);
                assert!(shape.barbs.len() >= 2, "{build} at {side}");
                let spots = shape.barbs.iter().flat_map(|barb| barb.grown(1.0));
                let mut spots = spots.chain(shape.stem);
                assert!(
                    spots.all(|(x, y)| (0.0..=HIGH).contains(&x) && (0.0..=HIGH).contains(&y)),
                    "{build} at {side}"
                );
            }
        }
    }

    #[test]
    fn a_barb_grows_from_its_root_to_its_edge() {
        let shape = shape("v0.6.0", 96.0);
        let barb = &shape.barbs[4];
        is_near(barb.grown(0.0)[0], barb.inner[0]);
        is_near(barb.grown(1.0)[0], barb.outer[0]);
    }
}
