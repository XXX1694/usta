use std::collections::HashMap;
use std::ops::Range;

use ade_git::{Part, Standing};
use gpui_kit::{
    App, BorderStyle, Bounds, Corners, Edges, Hsla, PathBuilder, Pixels, Point, Window, fill,
    point, px, quad, size,
};

use super::look::{Inks, Look, dot_side, middle};
use crate::berkut;
use crate::tokens::commits as token;

pub(super) struct Rows<'a> {
    pub(super) look: &'a Look,
    pub(super) seen: Range<usize>,
    pub(super) origin: Point<Pixels>,
    pub(super) arriving: Arriving,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Arriving {
    pub(super) rows: usize,
    pub(super) by: Pixels,
    pub(super) ink: f32,
}

impl Arriving {
    pub(super) const NOTHING: Self = Self {
        rows: 0,
        by: Pixels::ZERO,
        ink: 1.0,
    };

    pub(super) fn ink_of(&self, at: usize) -> f32 {
        if at < self.rows { self.ink } else { 1.0 }
    }
}

#[derive(Clone, Copy)]
struct Run {
    from: Pixels,
    to: Pixels,
    thick: Pixels,
    ink: Hsla,
}

struct Bend {
    dot: Point<Pixels>,
    lane: Pixels,
    end: Pixels,
    thick: Pixels,
}

type Shade = [u32; 4];

fn centred(at: Pixels, thick: Pixels) -> Pixels {
    let odd = (f32::from(thick) * 2.).rem_euclid(2.) != 0.;
    if odd { at + px(0.25) } else { at }
}

fn shade(ink: Hsla) -> Shade {
    [ink.h, ink.s, ink.l, ink.a].map(f32::to_bits)
}

impl Rows<'_> {
    pub(super) fn top(&self, at: usize) -> Pixels {
        self.origin.y + self.look.shape.top(at) - self.arriving.by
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
            let (top, shown) = (self.top(at), self.arriving.ink_of(at));
            let bottom = top + self.look.shape.height(at);
            let own = self.look.lanes.drawn(self.look.history.lane(at));
            let dot = point(self.x(own), top + middle());
            let span = |part: Part| match part {
                Part::Through => (top, bottom),
                Part::Above => (top, dot.y),
                Part::Below => (dot.y, bottom),
            };
            let packed = self.look.is_packed(at);
            if packed {
                self.band(at, span, &inks, shown, window);
            }
            for line in self.look.history.lines(at) {
                let lane = self.look.lanes.drawn(line.lane);
                let (from, to) = span(line.part);
                let (ink, is_live) = self.look.line_ink(at, line, &inks);
                let ink = ink.opacity(shown);
                if line.part == Part::Through || lane == own {
                    if packed && !is_live && lane == self.look.lanes.most {
                        continue;
                    }
                    let thick = self.look.thickness(at, line);
                    let run = Run {
                        from,
                        to,
                        thick,
                        ink,
                    };
                    stretch(&mut runs, &mut open, lane, run);
                    continue;
                }
                let end = if line.part == Part::Above { from } else { to };
                bends
                    .entry(shade(ink))
                    .or_insert_with(|| (ink, Vec::new()))
                    .1
                    .push(Bend {
                        dot,
                        lane: self.x(lane),
                        end,
                        thick: token::LINE,
                    });
            }
        }
        for (ink, bends) in bends.into_values() {
            bent(&bends, ink, window);
        }
        runs.extend(open);
        if self.look.passes_under() {
            self.under_the_lines(&inks, window);
        }
        for (lane, run) in runs {
            self.straight(lane, run, window);
        }
        for at in self.seen.clone() {
            self.dot(at, &inks, window);
        }
    }

    fn band(
        &self,
        at: usize,
        span: impl Fn(Part) -> (Pixels, Pixels),
        inks: &Inks,
        shown: f32,
        window: &mut Window,
    ) {
        let most = self.look.lanes.most;
        let lines = self.look.history.lines(at).iter();
        let shared = lines.filter(|line| line.lane >= most);
        let ends = shared.map(|line| span(line.part));
        let Some((from, to)) = ends.reduce(|one, other| (one.0.min(other.0), one.1.max(other.1)))
        else {
            return;
        };
        let corner = point(self.x(most) - token::BAND / 2., from);
        let bar = Bounds::new(corner, size(token::BAND, to - from));
        window.paint_quad(fill(bar, inks.crowd.opacity(shown)));
    }

    fn under_the_lines(&self, inks: &Inks, window: &mut Window) {
        for at in self.seen.clone() {
            let history = &self.look.history;
            let drawn = |lane: u16| self.look.lanes.drawn(lane);
            let dot = drawn(history.lane(at));
            let reach = history
                .lines(at)
                .iter()
                .filter(|line| line.part != Part::Through)
                .map(|line| drawn(line.lane))
                .fold((dot, dot), |(low, high), lane| {
                    (low.min(lane), high.max(lane))
                });
            let y = self.top(at) + middle();
            for line in history.lines(at) {
                let lane = drawn(line.lane);
                let crossed = line.part == Part::Through && reach.0 < lane;
                if crossed && lane < reach.1 {
                    let wide = self.look.thickness(at, line) + token::UNDER * 2.;
                    let tall = token::SPINE + px(1.);
                    let corner = point(self.x(lane) - wide / 2., y - tall / 2.);
                    let gap = Bounds::new(corner, size(wide, tall));
                    window.paint_quad(fill(gap, self.look.ground(at, inks)));
                }
            }
        }
    }

    fn straight(&self, lane: u16, run: Run, window: &mut Window) {
        let left = centred(self.x(lane), run.thick) - run.thick / 2.;
        let bar = Bounds::new(point(left, run.from), size(run.thick, run.to - run.from));
        window.paint_quad(fill(bar, run.ink));
    }

    fn dot(&self, at: usize, inks: &Inks, window: &mut Window) {
        let history = &self.look.history;
        let lane = history.lane(at);
        let middle = point(self.x(lane), self.top(at) + middle());
        let shown = self.arriving.ink_of(at);
        let ink = self.look.dot_ink(at, inks).opacity(shown);
        let side = dot_side(history, at);
        let ground = self.look.ground(at, inks);
        let is_here = self.look.here == Some(at);
        let here = inks.here.opacity(shown);
        if self.look.is_perch(at) {
            let ring = is_here.then_some(here);
            let room = if is_here { token::RING } else { token::PERCH };
            disc(middle, room, ground, ring, window);
            let half = token::MARK / 2.;
            let corner = point(middle.x - half, middle.y - half);
            berkut::stand(corner, token::MARK, ink, window);
            return;
        }
        if is_here {
            disc(middle, token::HERE + token::GAP * 2., ground, None, window);
            disc(middle, token::HERE, ground, Some(here), window);
            disc(middle, token::DOT, here, None, window);
            return;
        }
        disc(middle, side + token::GAP * 2., ground, None, window);
        match history.standing(at) {
            Standing::OnlyHere => {
                let side = side + token::LINE;
                disc(middle, side, ground, Some(ink), window);
            }
            Standing::Shared | Standing::OnlyThere => disc(middle, side, ink, None, window),
        }
    }
}

fn stretch(runs: &mut Vec<(u16, Run)>, open: &mut HashMap<u16, Run>, lane: u16, next: Run) {
    if let Some(run) = open.get_mut(&lane) {
        if (run.to - next.from).abs() < px(0.5)
            && run.thick == next.thick
            && shade(run.ink) == shade(next.ink)
        {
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
        let (x, y) = (centred(bend.lane, thick), centred(bend.dot.y, thick));
        let corner = point(x, y);
        path.move_to(point(bend.dot.x, y));
        path.line_to(point(x - round * aside, y));
        path.curve_to(point(x, y + round * along), corner);
        path.line_to(point(x, bend.end));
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
