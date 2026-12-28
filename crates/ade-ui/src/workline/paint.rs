use gpui_kit::component::ActiveTheme;
use gpui_kit::{
    App, BorderStyle, Bounds, Hsla, Pixels, Point, Window, fill, point, px, quad, size,
    transparent_black,
};

use super::drawn::{Drawn, Sign, Tail};
use super::lay::Lay;
use crate::fill as inks;
use crate::look::ActiveLook as _;
use crate::session_sign::ink_of;
use crate::tokens::{radius, workline as token};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Moves {
    pub(crate) lay: Lay,
    pub(crate) known: usize,
    pub(crate) comes: f32,
    pub(crate) folds: f32,
    pub(crate) turns: f32,
    pub(crate) share: Option<f32>,
}

impl Moves {
    pub(crate) fn at_rest(lay: Lay, known: usize) -> Self {
        Self {
            lay,
            known,
            comes: 1.,
            folds: 0.,
            turns: 1.,
            share: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Lit {
    pub(crate) pointed: Option<usize>,
    pub(crate) seen: Option<(usize, usize)>,
    pub(crate) is_ringed: bool,
    pub(crate) card_is_seen: bool,
    pub(crate) lies_on_a_rule: bool,
    pub(crate) sought: Option<f32>,
}

struct Pen<'a> {
    left: Pixels,
    axis: Pixels,
    window: &'a mut Window,
}

impl Pen<'_> {
    fn line(&mut self, from: Pixels, to: Pixels, high: Pixels, ink: Hsla) {
        if to <= from {
            return;
        }
        let corner = point(self.left + from, self.axis - high / 2.);
        let bar = Bounds::new(corner, size(to - from, high));
        self.window.paint_quad(fill(bar, ink));
    }

    fn cut(&mut self, x: Pixels, (wide, high): (Pixels, Pixels), ink: Hsla) {
        self.line(x - wide / 2., x + wide / 2., high, ink);
    }

    fn under(&mut self, x: Pixels, below: Pixels, ink: Hsla) {
        let (wide, high) = (token::COMMIT_WIDE, token::COMMIT_HIGH);
        let corner = point(self.left + x - wide / 2., self.axis + below);
        let bar = Bounds::new(corner, size(wide, high));
        self.window.paint_quad(fill(bar, ink));
    }

    fn disc(&mut self, x: Pixels, side: Pixels, ink: Hsla) {
        let bounds = self.around(x, size(side, side));
        self.window
            .paint_quad(fill(bounds, ink).corner_radii(side / 2.));
    }

    fn ring(&mut self, x: Pixels, side: Pixels, ink: Hsla) {
        let bounds = self.around(x, size(side, side));
        self.outlined(bounds, side / 2., ink);
    }

    fn outlined(&mut self, bounds: Bounds<Pixels>, corner: Pixels, ink: Hsla) {
        self.window.paint_quad(quad(
            bounds,
            corner,
            transparent_black(),
            token::EDGE,
            ink,
            BorderStyle::Solid,
        ));
    }

    fn around(&self, x: Pixels, size: gpui_kit::Size<Pixels>) -> Bounds<Pixels> {
        let corner = point(
            self.left + x - size.width / 2.,
            self.axis - size.height / 2.,
        );
        Bounds::new(corner, size)
    }

    fn dashes(&mut self, from: Pixels, to: Pixels, ink: Hsla) {
        let mut at = from;
        while at < to {
            self.line(at, (at + token::DASH).min(to), token::THREAD, ink);
            at += token::DASH * 2.;
        }
    }
}

fn reach(sign: Sign) -> Pixels {
    match sign {
        Sign::NotChecked => token::NOT_CHECKED / 2.,
        Sign::Undone => token::SAID / 2. + token::DASH / 2.,
        Sign::Said | Sign::Passed | Sign::Fell | Sign::Now => Pixels::ZERO,
    }
}

pub(crate) fn paint(
    drawn: &Drawn,
    moves: &Moves,
    lit: Lit,
    corner: Point<Pixels>,
    window: &mut Window,
    cx: &App,
) {
    let theme = cx.theme();
    let (edge, quiet) = (cx.look().drawn.edge, theme.muted_foreground);
    let lay = &moves.lay;
    let (first, last) = (lay.before, lay.last());
    let mut pen = Pen {
        left: corner.x,
        axis: corner.y,
        window,
    };
    let Some(ends) = drawn.marks.len().checked_sub(1) else {
        return;
    };
    if let Some(at) = lit.pointed.filter(|at| lay.has(*at)) {
        let cell = pen.around(lay.x(at), size(lay.cell(), token::BAND));
        pen.window
            .paint_quad(fill(cell, inks::selected(cx)).corner_radii(radius::MD));
        if lit.is_ringed {
            pen.outlined(cell, radius::MD, theme.ring);
        }
    }
    if lit.lies_on_a_rule {
        let from = match first {
            0 => lay.x(first),
            _ => token::PAD,
        };
        pen.line(from, lay.x(last), token::THREAD, theme.background);
    }
    for (is_there, from) in [
        (lay.before > 0, token::PAD),
        (lay.after > 0, lay.x(last) + token::FOLD / 2.),
    ] {
        for dot in 0..3 {
            if is_there {
                let x = from + token::EARLIER_APART * dot as f32;
                pen.disc(x, token::EARLIER, inks::idle(cx));
            }
        }
    }
    for at in first..=last.min(ends) {
        let mark = drawn.marks[at];
        let shown = if at >= moves.known { moves.comes } else { 1. };
        let x = lay.x(at);
        if at < last.min(ends) {
            let next = drawn.marks[at + 1].sign;
            let is_seen = lit.seen.is_some_and(|(top, end)| top <= at && at <= end);
            let (from, to) = (x + reach(mark.sign), lay.x(at + 1) - reach(next));
            match mark.sign {
                Sign::Undone => pen.dashes(from, to, edge),
                _ => {
                    let ink = if is_seen { quiet } else { edge };
                    pen.line(from, to, token::THREAD, ink);
                }
            }
        }
        if mark.has_a_commit {
            let sign = match mark.sign {
                Sign::Fell => token::FELL_HIGH,
                _ => token::PASSED,
            };
            let below = sign / 2. + token::COMMIT_UNDER;
            let ink = match mark.sign {
                Sign::Undone => quiet,
                _ => theme.foreground,
            };
            pen.under(x, below, ink.opacity(shown));
        }
        let turns = if at == ends { moves.turns } else { 1. };
        let ink = |ink: Hsla| ink.opacity(shown * turns);
        match mark.sign {
            Sign::Said => pen.disc(x, token::SAID, ink(quiet)),
            Sign::NotChecked => pen.ring(x, token::NOT_CHECKED, ink(quiet)),
            Sign::Passed => pen.disc(x, token::PASSED, ink(theme.success)),
            Sign::Fell => {
                let high = token::FELL_HIGH * turns;
                pen.cut(x, (token::FELL_WIDE, high), ink(theme.danger));
            }
            Sign::Now => pen.disc(x, token::SAID, theme.foreground.opacity(shown)),
            Sign::Undone => pen.disc(x, token::SAID, ink(inks::off(cx))),
        }
    }
    if let Some(x) = lit.sought.and_then(|request| lay.beside(request)) {
        pen.ring(x, token::RING, theme.ring);
    }
    let tail = drawn.tail.filter(|_| lay.works);
    let from = lay.x(last);
    match tail {
        Some(tail) => {
            goes(&mut pen, from, tail, (moves, drawn), cx);
            if drawn.waits {
                let ink = match lit.card_is_seen {
                    true => theme.foreground,
                    false => inks::waiting(cx),
                };
                pen.disc(from + token::TAIL, token::WAITS, ink);
            }
        }
        None if moves.folds > 0. => {
            let long = (token::TAIL - token::NEAR) * moves.folds;
            let from = from + token::NEAR * moves.folds;
            pen.line(from, from + long, token::GOES, quiet.opacity(moves.folds));
        }
        None => {}
    }
}

fn under_way(drawn: &Drawn, cx: &App) -> Hsla {
    match drawn.waits {
        true => cx.theme().muted_foreground,
        false => ink_of(drawn.session, cx),
    }
}

fn goes(pen: &mut Pen<'_>, from: Pixels, tail: Tail, (moves, drawn): (&Moves, &Drawn), cx: &App) {
    let theme = cx.theme();
    let (quiet, edge) = (theme.muted_foreground, cx.look().drawn.edge);
    let waits = drawn.waits;
    let works = under_way(drawn, cx);
    let from = from + token::NEAR;
    let kept = if waits {
        token::WAITS / 2. + token::AROUND
    } else {
        px(0.)
    };
    let room = token::TAIL - token::NEAR - kept;
    match tail {
        Tail::Parts { done, all } => {
            let between = token::BETWEEN * all.saturating_sub(1) as f32;
            let part = (room - between) / all.max(1) as f32;
            for at in 0..all {
                let left = from + (part + token::BETWEEN) * at as f32;
                let ink = match at.cmp(&done) {
                    std::cmp::Ordering::Less => quiet,
                    std::cmp::Ordering::Equal => works,
                    std::cmp::Ordering::Greater => edge,
                };
                pen.line(left, left + part, token::GOES, ink);
            }
        }
        Tail::Share(share) => {
            let share = moves.share.unwrap_or(share);
            let long = (room * share).max(token::LEAST_GOES);
            pen.line(from, from + long, token::GOES, works);
        }
    }
}

#[cfg(test)]
mod tests {
    use ade_core::{TaskSession, Worn};
    use gpui_kit::TestAppContext;

    use super::*;
    use crate::{look, session_sign};

    #[gpui_kit::test]
    fn the_step_under_way_wears_the_colour_of_its_session(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            look::wear(look::usual(), false, cx);
            let mut session = TaskSession::new("Uneven splits", "", "/work/harbor");
            session.sign = Some(Worn { ink: 2, dots: 5 });
            session_sign::learn(&session, cx);
            let drawn = |waits: bool| Drawn {
                session: session.id,
                marks: Vec::new(),
                tail: None,
                waits,
            };
            let own = cx.look().sessions.inks[2];
            assert_eq!(under_way(&drawn(false), cx), own);
            assert_ne!(own, cx.theme().ring, "not the accent of the app");
            assert_eq!(under_way(&drawn(true), cx), cx.theme().muted_foreground);
        });
    }
}
