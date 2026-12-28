use std::time::{Duration, Instant};

use ade_core::SessionId;
use gpui_kit::{App, Pixels, Window};

use super::drawn::{Drawn, Tail};
use super::lay::Lay;
use super::paint::Moves;
use crate::motion::{come, left, now, opened, words_shown};
use crate::tokens::motion::{LEAVES, OPENS};

type Place = (SessionId, Pixels, usize);

#[derive(Clone, Copy)]
struct Glide {
    from: Lay,
    known: usize,
    since: Instant,
}

#[derive(Clone, Copy)]
struct Grows {
    from: f32,
    to: f32,
    since: Option<Instant>,
}

#[derive(Default)]
pub(super) struct Motion {
    place: Option<Place>,
    before: Option<(Drawn, Lay)>,
    glides: Option<Glide>,
    ended: Option<Instant>,
    grows: Option<Grows>,
}

fn passed(since: Instant, at: Instant, rests: Duration) -> Option<Duration> {
    let passed = at.saturating_duration_since(since);
    (passed < rests).then_some(passed)
}

impl Grows {
    fn reached(&self, at: Instant) -> f32 {
        let since = self.since.and_then(|since| passed(since, at, OPENS));
        since.map_or(self.to, |passed| {
            self.from + (self.to - self.from) * opened(passed)
        })
    }

    fn moves(&self, at: Instant) -> bool {
        self.since
            .is_some_and(|since| passed(since, at, OPENS).is_some())
    }
}

impl Motion {
    fn lay_at(&self, lay: Lay, at: Instant) -> Lay {
        let glide = self.glides;
        let moving = glide.and_then(|glide| Some((glide, passed(glide.since, at, OPENS)?)));
        moving.map_or(lay, |(glide, passed)| {
            glide.from.between(&lay, opened(passed))
        })
    }

    fn turns(&mut self, drawn: &Drawn, lay: Lay, at: Instant) {
        let Some((was, laid)) = self.before.take() else {
            return;
        };
        let (count, known) = (drawn.marks.len(), was.marks.len());
        let is_one_more = count == known + 1;
        if is_one_more || count == known && laid != lay {
            self.glides = Some(Glide {
                from: self.lay_at(laid, at),
                known,
                since: at,
            });
        } else if count != known {
            self.glides = None;
        }
        if was.works() && !drawn.works() && count == known {
            self.ended = Some(at);
        } else if drawn.works() {
            self.ended = None;
        }
    }

    fn grows(&mut self, drawn: &Drawn, at: Instant) -> Option<f32> {
        let Some(Tail::Share(to)) = drawn.tail else {
            self.grows = None;
            return None;
        };
        let known = self.grows.get_or_insert(Grows {
            from: to,
            to,
            since: None,
        });
        if !known.moves(at) && known.to != to {
            *known = Grows {
                from: known.to,
                to,
                since: Some(at),
            };
        }
        Some(known.reached(at))
    }

    pub(super) fn follow(
        &mut self,
        place: Place,
        drawn: &Drawn,
        lay: Lay,
        window: &Window,
        cx: &App,
    ) -> Moves {
        let known = drawn.marks.len();
        let is_the_same = self.place.replace(place) == Some(place);
        if !is_the_same || cx.reduce_motion() {
            *self = Self {
                place: Some(place),
                before: Some((drawn.clone(), lay)),
                ..Self::default()
            };
            return Moves::at_rest(lay, known);
        }
        let at = now(cx);
        self.turns(drawn, lay, at);
        self.before = Some((drawn.clone(), lay));
        let share = self.grows(drawn, at);
        let glide = self
            .glides
            .filter(|it| passed(it.since, at, OPENS).is_some());
        let ended = self.ended.and_then(|since| passed(since, at, LEAVES));
        let grows = self.grows.is_some_and(|grows| grows.moves(at));
        if glide.is_some() || ended.is_some() || grows {
            window.request_animation_frame();
        }
        Moves {
            lay: self.lay_at(lay, at),
            known: glide.map_or(known, |glide| glide.known),
            comes: glide.map_or(1., |glide| {
                come(at.saturating_duration_since(glide.since)).min(1.)
            }),
            folds: ended.map_or(0., |passed| 1. - left(passed)),
            turns: ended.map_or(1., words_shown),
            share,
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::super::drawn::{Mark, Sign};
    use super::*;

    fn drawn(count: usize, tail: Option<Tail>) -> Drawn {
        let mark = Mark {
            sign: Sign::Passed,
            has_a_commit: false,
        };
        Drawn {
            session: ade_core::SessionId::new(),
            marks: vec![mark; count],
            tail,
            waits: false,
        }
    }

    fn lay(count: usize, works: bool) -> Lay {
        Lay::of(px(580.), count, works, 0)
    }

    #[test]
    fn a_new_request_moves_the_others_and_a_read_past_does_not() {
        let start = Instant::now();
        let mut motion = Motion {
            before: Some((drawn(30, None), lay(30, false))),
            ..Motion::default()
        };
        motion.turns(&drawn(31, None), lay(31, false), start);
        let glide = motion.glides.expect("one more came");
        assert_eq!((glide.known, glide.from), (30, lay(30, false)));
        assert_eq!(motion.lay_at(lay(31, false), start + OPENS), lay(31, false));
        motion.before = Some((drawn(31, None), lay(31, false)));
        motion.turns(&drawn(60, None), lay(60, false), start);
        assert!(motion.glides.is_none());
    }

    #[test]
    fn the_end_of_a_turn_folds_once() {
        let start = Instant::now();
        let share = Some(Tail::Share(0.5));
        let mut motion = Motion {
            before: Some((drawn(3, share), lay(3, true))),
            ..Motion::default()
        };
        motion.turns(&drawn(3, None), lay(3, false), start);
        assert_eq!(motion.ended, Some(start));
        motion.before = Some((drawn(3, None), lay(3, false)));
        motion.turns(&drawn(3, None), lay(3, false), start + OPENS);
        assert_eq!(motion.ended, Some(start));
    }

    #[test]
    fn steps_that_come_fast_are_caught_up_with_in_one_move() {
        let start = Instant::now();
        let mut motion = Motion::default();
        let grown = |motion: &mut Motion, share, after| {
            let drawn = drawn(1, Some(Tail::Share(share)));
            motion.grows(&drawn, start + after).unwrap()
        };
        assert_eq!(grown(&mut motion, 0.1, Duration::ZERO), 0.1);
        assert_eq!(grown(&mut motion, 0.2, Duration::ZERO), 0.1);
        assert_eq!(grown(&mut motion, 0.4, OPENS / 2), {
            let half = opened(OPENS / 2);
            0.1 + (0.2 - 0.1) * half
        });
        assert_eq!(grown(&mut motion, 0.6, OPENS), 0.2);
        assert_eq!(grown(&mut motion, 0.6, OPENS * 2), 0.6);
    }
}
