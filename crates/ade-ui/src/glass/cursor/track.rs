use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_devices::live::{Area, Place};
use ade_mcp::{Act, Caller, Deed};

use super::journey::Journey;
use super::marks::{Drawn, Mark, Said, Tone};
use super::pace::{Next, share};
use super::says;
use super::steps::Steps;
use crate::agent_look::{Sign, sign_of};
use crate::tokens::cursor::{size, time};

#[derive(Clone, Debug)]
pub(super) struct Track {
    pub by: Caller,
    pub sign: Sign,
    journey: Journey,
    act: Option<Arc<Act>>,
    first: Option<u64>,
    last: Option<u64>,
    area: Option<Area>,
    drawn: Vec<Drawn>,
    said: Option<Said>,
    dips: Option<Instant>,
    steps: Steps,
    came: Instant,
    heard: Instant,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Shown {
    pub by: Caller,
    pub sign: Sign,
    pub tip: Place,
    pub ends: Place,
    pub scale: f32,
    pub alpha: f32,
    pub marks: Vec<(Mark, f32)>,
    pub said: Option<(String, Tone)>,
    pub whole: String,
    pub target: Option<Area>,
}

impl Track {
    pub(super) fn of(by: Caller, now: Instant) -> Self {
        let sign = sign_of(by.agent.as_deref());
        Self {
            by,
            sign,
            journey: Journey::resting(Place::new(size::HOME.0, size::HOME.1)),
            act: None,
            first: None,
            last: None,
            area: None,
            drawn: Vec::new(),
            said: None,
            dips: None,
            steps: Steps::default(),
            came: now,
            heard: now,
        }
    }

    pub(super) fn does(&self, act: u64) -> bool {
        self.act.as_ref().is_some_and(|doing| doing.id == act)
    }

    pub(super) fn did_only(&self, act: u64) -> bool {
        (self.first, self.last) == (Some(act), Some(act))
    }

    pub(super) fn belongs_to(&mut self, by: Caller) {
        self.sign = sign_of(by.agent.as_deref());
        self.by = by;
    }

    pub(super) fn starting_at(mut self, place: Place) -> Self {
        self.journey = Journey::resting(place);
        self
    }

    pub(super) fn let_go(&mut self, act: u64, now: Instant, calm: bool) -> Option<Arc<Act>> {
        let doing = self.act.take_if(|doing| doing.id == act)?;
        self.leave_the_last(now, calm);
        self.drawn.retain(|drawn| drawn.act != act);
        self.said = None;
        Some(doing)
    }

    pub(super) fn place(&self, now: Instant) -> Place {
        self.journey.at(now)
    }

    pub(super) fn heard(&self) -> Instant {
        self.heard
    }

    pub(super) fn is_busy(&self) -> bool {
        self.act.is_some()
    }

    pub(super) fn begin(&mut self, act: Arc<Act>, now: Instant, calm: bool) {
        self.steps.begin(now);
        self.heard = now;
        self.leave_the_last(now, calm);
        self.area = act.area;
        self.said = Some(Said {
            words: says::doing(&act),
            tone: Tone::Plain,
            typed_from: None,
            until: None,
        });
        let id = act.id;
        self.first.get_or_insert(id);
        self.last = Some(id);
        match act.deed {
            Deed::Tap | Deed::Type => {
                if let Some(area) = act.area {
                    self.reach(id, area, act.deed == Deed::Type, now, calm);
                }
            }
            Deed::Swipe {
                ends: Some((from, to)),
            } => {
                self.journey.swipe(now, from, to, calm);
                let begins = self.journey.slide().unwrap_or(now);
                self.draw(id, Mark::Trail { from, to }, begins);
            }
            Deed::Key => self.dips = Some(now),
            Deed::Check { passed } => {
                if let Some(said) = &mut self.said {
                    said.tone = if passed { Tone::Good } else { Tone::Bad };
                }
            }
            Deed::Swipe { ends: None } | Deed::Look(_) | Deed::Open => {}
        }
        self.act = Some(act);
    }

    pub(super) fn found(&mut self, area: Area, now: Instant, calm: bool) {
        self.area = Some(area);
        if let Some(act) = self.act.clone() {
            self.reach(act.id, area, act.deed == Deed::Type, now, calm);
        }
    }

    pub(super) fn heads(&mut self, to: Place, now: Instant, calm: bool) {
        if self.act.is_none() {
            self.journey.go_on(now, to, calm);
        }
    }

    pub(super) fn end(&mut self, failed: Option<&str>, now: Instant) {
        let Some(act) = self.act.take() else {
            return;
        };
        self.heard = now;
        if self.journey.is_moving(now) {
            self.journey.hurry(now);
            let (arrives, slides) = (self.journey.arrives(), self.journey.slide());
            for drawn in self.drawn.iter_mut().filter(|drawn| drawn.act == act.id) {
                let sooner = match drawn.mark {
                    Mark::Press { .. } => arrives,
                    Mark::Trail { .. } => slides,
                    Mark::Frame { .. } | Mark::Step { .. } => None,
                };
                drawn.begins = sooner.unwrap_or(drawn.begins).min(drawn.begins);
            }
            if self.dips.is_some_and(|dips| dips > now) {
                self.dips = arrives;
            }
        }
        let settled = self.journey.arrives().unwrap_or(now).max(now);
        for drawn in self.drawn.iter_mut().filter(|drawn| drawn.act == act.id) {
            match &mut drawn.mark {
                Mark::Frame { .. } if failed.is_none() => drawn.fades = Some(now - time::FADE),
                Mark::Frame { failed: broken, .. } => {
                    *broken = true;
                    drawn.fades = Some(settled + time::LINGER);
                }
                Mark::Trail { .. } => drawn.fades = Some(settled + time::LINGER),
                Mark::Press { .. } | Mark::Step { .. } => {}
            }
        }
        if let Some(said) = &mut self.said {
            if let Some(typed) = &mut said.typed_from {
                *typed = settled.min(*typed);
            }
            if let Some(why) = failed {
                said.words = says::failed(why);
                said.tone = Tone::Bad;
                said.typed_from = None;
            } else if said.tone == Tone::Plain {
                said.words = says::done(&act);
            }
            let stays = if said.tone == Tone::Plain {
                time::SAID
            } else {
                time::RESULT
            };
            said.until = Some(settled + stays);
        }
    }

    pub(super) fn unframe(&mut self, act: u64) {
        self.drawn
            .retain(|drawn| drawn.act != act || !matches!(drawn.mark, Mark::Frame { .. }));
    }

    fn reach(&mut self, act: u64, area: Area, types: bool, now: Instant, calm: bool) {
        let at = area.center();
        self.journey.go(now, at, calm);
        let arrives = self.journey.arrives().unwrap_or(now);
        self.dips = Some(arrives);
        self.steps.press(at, arrives);
        if area.width > 0. && area.height > 0. {
            self.draw(
                act,
                Mark::Frame {
                    area,
                    failed: false,
                },
                now,
            );
        }
        self.draw(act, Mark::Press { at }, arrives);
        if types && let Some(said) = &mut self.said {
            let letter_by_letter = !calm && !self.steps.are_quick();
            said.typed_from = letter_by_letter.then_some(arrives);
        }
    }

    fn draw(&mut self, act: u64, mark: Mark, begins: Instant) {
        self.drawn.push(Drawn {
            act,
            mark,
            begins,
            fades: None,
        });
    }

    fn is_drawing(&self, drawn: &Drawn, now: Instant) -> bool {
        self.last == Some(drawn.act)
            && self.journey.slide().is_some()
            && self.journey.is_moving(now)
    }

    fn leave_the_last(&mut self, now: Instant, calm: bool) {
        let here = self.journey.at(now);
        let last = self.last.filter(|_| {
            self.journey.is_moving(now) && self.journey.slide().is_some_and(|from| from <= now)
        });
        for drawn in &mut self.drawn {
            if let Mark::Trail { to, .. } = &mut drawn.mark
                && last == Some(drawn.act)
            {
                *to = here;
            }
            match drawn.mark {
                Mark::Press { .. } => drawn.begins = drawn.begins.min(now),
                Mark::Trail { to, .. } if drawn.begins > now => {
                    drawn.mark = Mark::Trail { from: to, to };
                    drawn.fades = Some(now);
                }
                Mark::Trail { .. } | Mark::Frame { .. } | Mark::Step { .. } => {
                    let fades = drawn.fades.unwrap_or(now).min(now);
                    drawn.fades = Some(if calm { now - time::FADE } else { fades });
                }
            }
        }
        self.act = None;
        self.area = None;
    }

    pub(super) fn look(&mut self, now: Instant, calm: bool) -> (Option<Shown>, Next) {
        let mut next = Next::Never;
        if self.act.is_none() && now >= self.leaves(calm) {
            return (None, next);
        }
        let mut alpha = if calm {
            1.
        } else {
            next = next.change(now, self.came + time::FADE, true);
            share(now, self.came, time::FADE)
        };
        if let Some(arrives) = self.journey.arrives() {
            next = next.change(now, arrives, true);
        }
        let marks = self.marks(now, calm, &mut next);
        let saying = self.said.as_ref();
        let said = saying.and_then(|said| said.shown(now, calm, &mut next));
        let whole = saying.filter(|_| said.is_some());
        let whole = whole.map(|said| said.words.clone()).unwrap_or_default();
        if self.act.is_none() {
            let goes = self.heard + time::LEAVES;
            next = next.change(now, goes, false);
            if !calm && now >= goes {
                alpha *= 1. - share(now, goes, time::FADE);
                next = Next::Frame;
            }
        }
        let shown = Shown {
            by: self.by.clone(),
            sign: self.sign,
            tip: self.journey.at(now),
            ends: self.journey.ends(),
            scale: self.dipping(now, calm, &mut next),
            alpha,
            marks,
            said,
            whole,
            target: self.area,
        };
        (Some(shown), next)
    }

    fn leaves(&self, calm: bool) -> Instant {
        let fade = if calm { Duration::ZERO } else { time::FADE };
        self.heard + time::LEAVES + fade
    }

    fn dipping(&self, now: Instant, calm: bool, next: &mut Next) -> f32 {
        let Some(dips) = self.dips.filter(|_| !calm) else {
            return 1.;
        };
        *next = next.change(now, dips + time::DIP, true);
        let at = share(now, dips, time::DIP);
        1. - (1. - size::DIP) * (at * std::f32::consts::PI).sin()
    }

    fn marks(&mut self, now: Instant, calm: bool, next: &mut Next) -> Vec<(Mark, f32)> {
        let fade = if calm { Duration::ZERO } else { time::FADE };
        self.drawn.retain(|drawn| match drawn.mark {
            Mark::Press { .. } => now < drawn.begins + time::PRESS,
            _ => drawn.fades.is_none_or(|fades| now < fades + fade),
        });
        let mut marks = self.steps.marks(now, calm, next);
        for drawn in &self.drawn {
            if now < drawn.begins {
                *next = next.change(now, drawn.begins, false);
                continue;
            }
            if let Mark::Press { .. } = drawn.mark {
                *next = next.change(now, drawn.begins + time::PRESS, !calm);
                let grown = share(now, drawn.begins, time::PRESS);
                marks.push((drawn.mark, if calm { 0.5 } else { grown }));
                continue;
            }
            let shown = match (drawn.fades, calm) {
                (Some(fades), false) if now >= fades => {
                    *next = Next::Frame;
                    1. - share(now, fades, time::FADE)
                }
                (Some(fades), _) => {
                    *next = next.change(now, fades, false);
                    1.
                }
                (None, _) => 1.,
            };
            let mark = match drawn.mark {
                Mark::Trail { from, .. } if self.is_drawing(drawn, now) => Mark::Trail {
                    from,
                    to: self.journey.at(now),
                },
                mark => mark,
            };
            marks.push((mark, shown));
        }
        marks
    }
}
