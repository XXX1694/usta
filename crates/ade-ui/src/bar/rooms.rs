use std::time::{Duration, Instant};

use ade_core::SessionId;
use ade_words::Tongue;
use gpui_kit::Pixels;

use super::cell::{Cell, Run, is_a_figure};
use super::fit::{Placed, Side};
use crate::motion::{Edge, left, opened};
use crate::tokens::motion::{FAST, FRESH, LEAVES, OPENS, WORDS_COME};

const STEM: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    pub room: Pixels,
    pub letters: Pixels,
    pub chat: Option<SessionId>,
    pub is_at_home: bool,
    pub tongue: Tongue,
}

#[derive(Clone, Debug)]
struct Stay {
    placed: Placed,
    from: Pixels,
    to: Pixels,
    turned: Option<Instant>,
    came: Option<Instant>,
    renewed: Option<Instant>,
}

#[derive(Clone, Debug)]
pub struct Drawn {
    pub cell: Cell,
    pub side: Side,
    pub width: Pixels,
    pub whole: Pixels,
    pub words: f32,
    pub comes: f32,
    pub lit: f32,
    pub is_leaving: bool,
}

#[derive(Default)]
pub struct Rooms {
    ground: Option<Ground>,
    stays: Vec<Stay>,
}

fn stems(runs: &[Run]) -> Vec<String> {
    let stem = |part: &str| -> String { part.chars().take(STEM).collect() };
    let words = |run: &Run| -> Vec<String> {
        let parts = run.parts().into_iter();
        let parts = parts.filter(|part| run.gives_way || !is_a_figure(part));
        parts.map(stem).collect()
    };
    runs.iter().flat_map(words).collect()
}

fn share(passed: Duration, of: Duration) -> f32 {
    (passed.as_secs_f32() / of.as_secs_f32()).min(1.0)
}

fn since(moment: Option<Instant>, now: Instant) -> Option<Duration> {
    Some(now.saturating_duration_since(moment?))
}

impl Stay {
    fn still(placed: Placed) -> Self {
        Self {
            from: placed.width,
            to: placed.width,
            placed,
            turned: None,
            came: None,
            renewed: None,
        }
    }

    fn new(placed: Placed, now: Instant) -> Self {
        Self {
            from: Pixels::ZERO,
            turned: Some(now),
            came: Some(now),
            renewed: Some(now),
            ..Self::still(placed)
        }
    }

    fn is_leaving(&self) -> bool {
        self.to == Pixels::ZERO
    }

    fn is_gone(&self, now: Instant) -> bool {
        let passed = since(self.turned, now);
        self.is_leaving() && passed.is_none_or(|passed| passed >= LEAVES)
    }

    fn width(&self, now: Instant) -> Pixels {
        let Some(passed) = since(self.turned, now) else {
            return self.to;
        };
        let share = match self.is_leaving() {
            true => left(passed),
            false => opened(passed),
        };
        self.from + (self.to - self.from) * share
    }

    fn goes_to(&mut self, width: Pixels, now: Instant) {
        if self.to != width {
            self.from = self.width(now);
            self.to = width;
            self.turned = Some(now);
        }
    }

    fn takes(&mut self, placed: Placed, now: Instant) {
        if self.is_leaving() {
            self.came = Some(now);
        }
        if stems(&self.placed.cell.runs) != stems(&placed.cell.runs) {
            self.renewed = Some(now);
        }
        self.goes_to(placed.width, now);
        self.placed = placed;
    }

    fn drawn(&self, now: Instant) -> Drawn {
        let words = match (self.is_leaving(), since(self.came, now)) {
            (true, _) => since(self.turned, now).map_or(0.0, |passed| Edge::leaving(passed).words),
            (false, Some(passed)) => Edge::opening(passed).words,
            (false, None) => 1.0,
        };
        let renewed = since(self.renewed, now);
        let is_new = self.came == self.renewed;
        Drawn {
            cell: self.placed.cell.clone(),
            side: self.placed.side,
            width: self.width(now),
            whole: self.placed.width,
            words,
            comes: renewed
                .filter(|_| !is_new)
                .map_or(1.0, |passed| share(passed, WORDS_COME)),
            lit: renewed.map_or(0.0, |passed| {
                1.0 - share(passed.saturating_sub(FRESH), FAST)
            }),
            is_leaving: self.is_leaving(),
        }
    }

    fn moves(&self, now: Instant) -> bool {
        let is_under = |moment, length| since(moment, now).is_some_and(|passed| passed < length);
        let fades =
            since(self.renewed, now).is_some_and(|passed| passed >= FRESH && passed < FRESH + FAST);
        let rests = if self.is_leaving() { LEAVES } else { OPENS };
        is_under(self.turned, rests)
            || is_under(self.came, OPENS)
            || is_under(self.renewed, WORDS_COME)
            || fades
    }
}

impl Rooms {
    pub fn follow(&mut self, placed: Vec<Placed>, ground: Ground, now: Instant, is_still: bool) {
        if self.ground.replace(ground) != Some(ground) || is_still {
            self.stays = placed.into_iter().map(Stay::still).collect();
            return;
        }
        for stay in &mut self.stays {
            let what = stay.placed.cell.what;
            if !placed.iter().any(|it| it.cell.what == what) {
                stay.goes_to(Pixels::ZERO, now);
            }
        }
        self.stays.retain(|stay| !stay.is_gone(now));
        for placed in placed {
            let what = placed.cell.what;
            let known = self.stays.iter_mut();
            match known.into_iter().find(|it| it.placed.cell.what == what) {
                Some(stay) => stay.takes(placed, now),
                None => self.stays.push(Stay::new(placed, now)),
            }
        }
        self.stays
            .sort_by_key(|stay| (stay.placed.side, stay.placed.cell.what));
    }

    pub fn drawn(&self, now: Instant) -> Vec<Drawn> {
        self.stays.iter().map(|stay| stay.drawn(now)).collect()
    }

    pub fn moves(&self, now: Instant) -> bool {
        self.stays.iter().any(|stay| stay.moves(now))
    }

    pub fn fades_in(&self, now: Instant) -> Option<Duration> {
        let left = self.stays.iter().filter_map(|stay| {
            let passed = since(stay.renewed, now)?;
            FRESH.checked_sub(passed).filter(|left| !left.is_zero())
        });
        left.min()
    }
}

#[cfg(test)]
mod tests;
