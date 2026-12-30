use std::collections::HashMap;
use std::ops::Range;

use ade_git::{Part, Standing};
use gpui_kit::{
    App, BorderStyle, Bounds, Corners, Edges, Hsla, PathBuilder, Pixels, Point, Window, fill,
    point, px, quad, size,
};

use super::arriving::Arriving;
use super::look::{Inks, Look, dot_side, middle};
use crate::tokens::commits as token;

pub(super) struct Rows<'a> {
    pub(super) look: &'a Look,
    pub(super) seen: Range<usize>,
    pub(super) origin: Point<Pixels>,
    pub(super) arriving: &'a Arriving,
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
    drawn: f32,
}

type Shade = [u32; 4];

fn centred(at: Pixels) -> Pixels {
    let odd = (f32::from(token::LINE) * 2.).rem_euclid(2.) != 0.;
    if odd { at + px(0.25) } else { at }
}

fn shade(ink: Hsla) -> Shade {
    [ink.h, ink.s, ink.l, ink.a].map(f32::to_bits)
}

impl Rows<'_> {
    pub(super) fn top(&self, at: usize) -> Pixels {
        self.origin.y + self.arriving.top(&self.look.shape, at)
    }

    fn x(&self, lane: u16) -> Pixels {
        self.origin.x + self.look.lanes.x(lane)
    }

    pub(super) fn paint(&self, window: &mut Window, cx: &App) {
        let inks = Inks::of(self.look, cx);
        let mut runs: Vec<(u16, Run)> = Vec::new();
        let mut open: HashMap<u16, Run> = HashMap::new();
        let mut bends: HashMap<Shade, (Hsla, Vec<Bend>)> = HashMap::new();
        for at in self.seen.clone() {
            let (top, shown) = (self.top(at), self.arriving.ink_of(at));
            let bottom = self.top(at + 1);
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
                let joins = line.merges && lane != own;
                let drawn = if joins { self.arriving.joined(at) } else { 1.0 };
                let ink = if joins { ink } else { ink.opacity(shown) };
                if line.part == Part::Through || lane == own {
                    if packed && !is_live && lane == self.look.lanes.most {
                        continue;
                    }
                    let run = Run { from, to, ink };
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
                        drawn,
                    });
            }
        }
        for (ink, bends) in bends.into_values() {
            bent(&bends, ink, window);
        }
        runs.extend(open);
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
        window.paint_quad(fill(bar, inks.branch.opacity(shown)));
    }

    fn straight(&self, lane: u16, run: Run, window: &mut Window) {
        let left = centred(self.x(lane)) - token::LINE / 2.;
        let bar = Bounds::new(point(left, run.from), size(token::LINE, run.to - run.from));
        window.paint_quad(fill(bar, run.ink));
    }

    fn dot(&self, at: usize, inks: &Inks, window: &mut Window) {
        let history = &self.look.history;
        let lane = history.lane(at);
        let middle = point(self.x(lane), self.top(at) + middle());
        let is_a_merge = history.commit(at).is_some_and(|commit| commit.is_merge());
        let shown = match is_a_merge {
            true => self.arriving.ink_of_a_meeting(at),
            false => self.arriving.ink_of(at),
        };
        let ink = self.look.dot_ink(at, inks).opacity(shown);
        let side = dot_side(history, at);
        let ground = self.look.ground(at, inks);
        let is_here = self.look.here == Some(at);
        let here = inks.here.opacity(shown);
        if is_here {
            disc(middle, token::HERE + token::GAP * 2., ground, None, window);
            disc(middle, token::HERE, ground, Some(here), window);
            disc(middle, token::DOT, ink, None, window);
            return;
        }
        disc(middle, side + token::GAP * 2., ground, None, window);
        match history.standing(at) {
            Standing::OnlyHere => {
                let side = side + token::LINE;
                disc(middle, side, ground, Some(ink), window);
            }
            Standing::Shared | Standing::OnlyThere | Standing::Untold => {
                disc(middle, side, ink, None, window)
            }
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
    let mut path = PathBuilder::stroke(token::LINE);
    for bend in bends {
        let aside = if bend.lane > bend.dot.x { 1. } else { -1. };
        let along = if bend.end > bend.dot.y { 1. } else { -1. };
        let round = token::BEND
            .min((bend.lane - bend.dot.x).abs())
            .min((bend.end - bend.dot.y).abs());
        let (x, y) = (centred(bend.lane), centred(bend.dot.y));
        if bend.drawn < 1.0 {
            in_part(&mut path, bend, (x, y), (round, aside, along));
            continue;
        }
        whole(&mut path, bend, (round, aside, along));
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, ink);
    }
}

fn whole(path: &mut PathBuilder, bend: &Bend, (round, aside, along): (Pixels, f32, f32)) {
    let (x, y) = (centred(bend.lane), centred(bend.dot.y));
    path.move_to(point(bend.dot.x, y));
    path.line_to(point(x - round * aside, y));
    path.curve_to(point(x, y + round * along), point(x, y));
    path.line_to(point(x, bend.end));
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Flowing {
    pub(crate) dot: Point<Pixels>,
    pub(crate) trunk: Pixels,
    pub(crate) meets: Pixels,
    pub(crate) ink: Hsla,
    pub(crate) is_under_way: bool,
}

pub(crate) fn flowing(branch: &Flowing, window: &mut Window) {
    let bend = Bend {
        dot: branch.dot,
        lane: branch.trunk,
        end: branch.meets,
        drawn: 1.0,
    };
    let path = PathBuilder::stroke(token::LINE);
    let mut path = match branch.is_under_way {
        true => path.dash_array(&token::DASHES),
        false => path,
    };
    let round = token::BEND
        .min((bend.lane - bend.dot.x).abs())
        .min((bend.end - bend.dot.y).abs());
    whole(&mut path, &bend, (round, -1., 1.));
    if let Ok(path) = path.build() {
        window.paint_path(path, branch.ink);
    }
    disc(branch.dot, token::DOT, branch.ink, None, window);
}

pub(crate) fn trunk(top: Point<Pixels>, foot: Pixels, ink: Hsla, window: &mut Window) {
    let left = centred(top.x) - token::LINE / 2.;
    let bar = Bounds::new(point(left, top.y), size(token::LINE, foot - top.y));
    window.paint_quad(fill(bar, ink));
    disc(point(top.x, foot), token::DOT, ink, None, window);
}

fn in_part(
    path: &mut PathBuilder,
    bend: &Bend,
    (x, y): (Pixels, Pixels),
    (round, aside, along): (Pixels, f32, f32),
) {
    let down = (bend.end - y).abs() - round;
    let over = (x - bend.dot.x).abs() - round;
    let turn = round * token::TURN;
    let drawn = (down + turn + over) * bend.drawn;
    path.move_to(point(x, bend.end));
    if drawn <= down {
        path.line_to(point(x, bend.end - drawn * along));
        return;
    }
    path.line_to(point(x, y + round * along));
    let share = ((drawn - down) / turn).min(1.0);
    let towards = point(x, y + round * along * (1.0 - share));
    let left = 1.0 - share;
    let to = point(
        x - round * aside * share * share,
        y + round * along * left * left,
    );
    path.curve_to(to, towards);
    let rest = drawn - down - turn;
    if rest > Pixels::ZERO {
        path.line_to(point(x - (round + rest) * aside, y));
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
