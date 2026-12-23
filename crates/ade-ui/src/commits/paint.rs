use std::collections::HashMap;
use std::ops::Range;

use ade_git::{Part, Standing};
use gpui_kit::{
    App, BorderStyle, Bounds, Corners, Edges, Hsla, PathBuilder, Pixels, Point, Window, fill,
    point, px, quad, size,
};

use super::look::{Inks, Look, dot_side, middle, thickness};
use crate::tokens::commits as token;

pub(super) struct Rows<'a> {
    pub(super) look: &'a Look,
    pub(super) seen: Range<usize>,
    pub(super) origin: Point<Pixels>,
    pub(super) shifted: (usize, Pixels),
}

#[derive(Clone, Copy)]
struct Run {
    from: Pixels,
    to: Pixels,
    ink: Hsla,
}

struct Bend {
    dot: Point<Pixels>,
    lane: Pixels,
    end: Pixels,
    thick: Pixels,
}

type Shade = [u32; 4];

fn shade(ink: Hsla) -> Shade {
    [ink.h, ink.s, ink.l, ink.a].map(f32::to_bits)
}

impl Rows<'_> {
    pub(super) fn top(&self, at: usize) -> Pixels {
        let (from, by) = self.shifted;
        let top = self.origin.y + self.look.shape.top(at);
        if at >= from { top - by } else { top }
    }

    fn x(&self, lane: u16) -> Pixels {
        self.origin.x + self.look.lanes.x(lane)
    }

    pub(super) fn paint(&self, window: &mut Window, cx: &App) {
        let inks = Inks::of(cx);
        let mut runs: Vec<(u16, Run)> = Vec::new();
        let mut open: HashMap<u16, Run> = HashMap::new();
        let mut bends: HashMap<Shade, (Hsla, Vec<Bend>)> = HashMap::new();
        for at in self.seen.clone() {
            let top = self.top(at);
            let bottom = top + self.look.shape.height(at);
            let dot = point(self.x(self.look.history.lane(at)), top + middle());
            for line in self.look.history.lines(at) {
                let straight = line.lane == self.look.history.lane(at);
                let (from, to) = match line.part {
                    Part::Through => (top, bottom),
                    Part::Above => (top, dot.y),
                    Part::Below => (dot.y, bottom),
                };
                if line.part == Part::Through || straight {
                    let ink = self.look.ink(at, line.lane, &inks);
                    stretch(&mut runs, &mut open, line.lane, Run { from, to, ink });
                    continue;
                }
                let ink = self.look.bend_ink(at, line, &inks);
                let end = if line.part == Part::Above { from } else { to };
                bends
                    .entry(shade(ink))
                    .or_insert_with(|| (ink, Vec::new()))
                    .1
                    .push(Bend {
                        dot,
                        lane: self.x(line.lane),
                        end,
                        thick: thickness(line.lane.max(1)),
                    });
            }
        }
        for (ink, bends) in bends.into_values() {
            bent(&bends, ink, window);
        }
        runs.extend(open);
        self.under_the_lines(&inks, window);
        for (lane, run) in runs {
            self.straight(lane, run, window);
        }
        for at in self.seen.clone() {
            self.dot(at, &inks, window);
        }
    }

    fn under_the_lines(&self, inks: &Inks, window: &mut Window) {
        for at in self.seen.clone() {
            let history = &self.look.history;
            let dot = history.lane(at);
            let reach = history
                .lines(at)
                .iter()
                .filter(|line| line.part != Part::Through)
                .map(|line| line.lane)
                .fold((dot, dot), |(low, high), lane| {
                    (low.min(lane), high.max(lane))
                });
            let y = self.top(at) + middle();
            for line in history.lines(at) {
                let crossed = line.part == Part::Through && reach.0 < line.lane;
                if crossed && line.lane < reach.1 {
                    let wide = thickness(line.lane) + token::GAP * 2.;
                    let tall = token::SPINE + px(1.);
                    let corner = point(self.x(line.lane) - wide / 2., y - tall / 2.);
                    let gap = Bounds::new(corner, size(wide, tall));
                    window.paint_quad(fill(gap, inks.ground));
                }
            }
        }
    }

    fn straight(&self, lane: u16, run: Run, window: &mut Window) {
        let wide = thickness(lane);
        let corner = point(self.x(lane) - wide / 2., run.from);
        let bar = Bounds::new(corner, size(wide, run.to - run.from));
        window.paint_quad(fill(bar, run.ink));
    }

    fn dot(&self, at: usize, inks: &Inks, window: &mut Window) {
        let history = &self.look.history;
        let lane = history.lane(at);
        let middle = point(self.x(lane), self.top(at) + middle());
        let ink = self.look.ink(at, lane, inks);
        let side = dot_side(history, at);
        if self.look.here == Some(at) {
            disc(
                middle,
                token::HERE + token::GAP * 2.,
                inks.ground,
                None,
                window,
            );
            disc(middle, token::HERE, inks.ground, Some(inks.here), window);
            disc(middle, token::DOT, inks.here, None, window);
            return;
        }
        disc(middle, side + token::GAP * 2., inks.ground, None, window);
        match history.standing(at) {
            Standing::OnlyHere => {
                let side = side + token::LINE;
                disc(middle, side, inks.ground, Some(ink), window);
            }
            Standing::Shared | Standing::OnlyThere => disc(middle, side, ink, None, window),
        }
    }
}

fn stretch(runs: &mut Vec<(u16, Run)>, open: &mut HashMap<u16, Run>, lane: u16, next: Run) {
    if let Some(run) = open.get_mut(&lane) {
        if (run.to - next.from).abs() < px(0.5) && shade(run.ink) == shade(next.ink) {
            run.to = next.to;
            return;
        }
        runs.push((lane, *run));
    }
    open.insert(lane, next);
}

fn bent(bends: &[Bend], ink: Hsla, window: &mut Window) {
    let Some(thick) = bends.first().map(|bend| bend.thick) else {
        return;
    };
    let mut path = PathBuilder::stroke(thick);
    for bend in bends {
        let aside = if bend.lane > bend.dot.x { 1. } else { -1. };
        let along = if bend.end > bend.dot.y { 1. } else { -1. };
        let round = token::BEND
            .min((bend.lane - bend.dot.x).abs())
            .min((bend.end - bend.dot.y).abs());
        let corner = point(bend.lane, bend.dot.y);
        path.move_to(bend.dot);
        path.line_to(point(bend.lane - round * aside, bend.dot.y));
        path.curve_to(point(bend.lane, bend.dot.y + round * along), corner);
        path.line_to(point(bend.lane, bend.end));
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, ink);
    }
}

fn disc(middle: Point<Pixels>, side: Pixels, ink: Hsla, edge: Option<Hsla>, window: &mut Window) {
    let corner = point(middle.x - side / 2., middle.y - side / 2.);
    window.paint_quad(quad(
        Bounds::new(corner, size(side, side)),
        Corners::all(side / 2.),
        ink,
        Edges::all(if edge.is_some() { token::LINE } else { px(0.) }),
        edge.unwrap_or(ink),
        BorderStyle::Solid,
    ));
}
