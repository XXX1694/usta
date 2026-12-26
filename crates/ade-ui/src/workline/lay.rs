use gpui_kit::Pixels;

use crate::tokens::workline as token;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Lay {
    pub(crate) before: usize,
    pub(crate) shown: usize,
    pub(crate) after: usize,
    pub(crate) step: Pixels,
    pub(crate) from: Pixels,
    pub(crate) works: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Spot {
    Request(usize),
    End,
    Earlier,
    Later,
}

fn fits(room: Pixels) -> usize {
    let steps = (room.max(Pixels::ZERO) / token::LEAST).floor();
    steps as usize + 1
}

impl Lay {
    pub(crate) fn of(room: Pixels, count: usize, works: bool, back: usize) -> Self {
        let after = back.min(count.saturating_sub(1));
        let works = works && after == 0;
        let tail = match (works, after) {
            (true, _) => token::TAIL,
            (false, 0) => Pixels::ZERO,
            (false, _) => token::FOLD,
        };
        let free = room - token::PAD * 2. - tail;
        let here = count - after;
        let lay = |shown: usize, from: Pixels, room: Pixels| Self {
            before: here - shown,
            shown,
            after,
            step: match shown {
                0 | 1 => token::STEP,
                _ => token::STEP.min(room / (shown - 1) as f32),
            },
            from,
            works,
        };
        if here <= fits(free) {
            return lay(here, token::PAD, free);
        }
        let free = free - token::FOLD;
        lay(fits(free).min(here), token::PAD + token::FOLD, free)
    }

    pub(crate) fn at_home(room: Pixels, count: usize) -> Self {
        let shown = count.min(token::ON_HOME);
        let taken = token::LEAST * shown.saturating_sub(1) as f32;
        Self {
            before: count - shown,
            shown,
            after: 0,
            step: token::LEAST,
            from: room - token::TAIL - taken,
            works: true,
        }
    }

    pub(crate) fn x(&self, request: usize) -> Pixels {
        self.from + self.step * (request as f32 - self.before as f32)
    }

    pub(crate) fn beside(&self, request: f32) -> Option<Pixels> {
        let x = self.from + self.step * (request - self.before as f32);
        let is_there = x >= self.from - self.step && x <= self.x(self.last()) + self.step;
        is_there.then(|| x.max(token::RING / 2.))
    }

    pub(crate) fn last(&self) -> usize {
        (self.before + self.shown).saturating_sub(1)
    }

    pub(crate) fn has(&self, request: usize) -> bool {
        request >= self.before && request < self.before + self.shown
    }

    pub(crate) fn cell(&self) -> Pixels {
        self.step.min(token::CELL)
    }

    pub(crate) fn ends(&self) -> Pixels {
        let last = self.x(self.last());
        match (self.works, self.after) {
            (true, _) => last + token::TAIL + token::WAITS / 2.,
            (false, 0) => last + token::CELL / 2.,
            (false, _) => last + token::FOLD,
        }
    }

    pub(crate) fn spot(&self, x: Pixels) -> Spot {
        let last = self.x(self.last());
        if self.before > 0 && x < self.from - self.step / 2. {
            return Spot::Earlier;
        }
        if self.after > 0 && x > last + self.step / 2. {
            return Spot::Later;
        }
        if self.works && x > last + token::NEAR {
            return Spot::End;
        }
        let steps = ((x - self.from) / self.step).round().max(0.) as usize;
        Spot::Request((self.before + steps).min(self.last()))
    }

    pub(crate) fn between(&self, other: &Self, share: f32) -> Self {
        let (from, step) = (self.x(0), self.step);
        let step = step + (other.step - step) * share;
        let first = from + (other.x(0) - from) * share;
        Self {
            step,
            from: first + step * other.before as f32,
            ..*other
        }
    }

    pub(crate) fn pages(&self) -> usize {
        self.shown.saturating_sub(1).max(1)
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::px;

    use super::*;

    const ROOMS: [(f32, usize, usize); 5] = [
        (580., 60, 64),
        (600., 62, 66),
        (448., 45, 49),
        (368., 36, 41),
        (300., 29, 33),
    ];

    #[test]
    fn as_many_requests_stand_apart_as_the_design_says() {
        for (room, works, rests) in ROOMS {
            for (most, works) in [(works, true), (rests, false)] {
                let whole = Lay::of(px(room), most, works, 0);
                assert_eq!((whole.before, whole.shown), (0, most), "{room}");
                let folded = Lay::of(px(room), most + 1, works, 0);
                assert!(folded.before > 0, "{room}");
            }
        }
        assert_eq!(Lay::of(px(448.), 60, true, 0).before, 18);
        assert_eq!(Lay::of(px(368.), 60, true, 0).before, 27);
    }

    #[test]
    fn a_line_never_leaves_its_room_and_its_steps_are_never_too_close() {
        for (room, ..) in ROOMS {
            let room = px(room);
            for count in [1, 3, 20, 36, 45, 60, 64, 200] {
                for (works, back) in [(true, 0), (false, 0), (false, 30), (true, 199)] {
                    let lay = Lay::of(room, count, works, back);
                    let told = format!("{room} {count} {works} {back}: {lay:?}");
                    assert_eq!(lay.before + lay.shown + lay.after, count, "{told}");
                    assert!(lay.shown > 0 && lay.x(lay.before) >= token::PAD, "{told}");
                    assert!(lay.step >= token::LEAST, "{told}");
                    assert!(lay.step <= token::STEP, "{told}");
                    assert!(lay.ends() <= room + token::CELL / 2., "{told}");
                }
            }
        }
    }

    #[test]
    fn three_requests_stand_at_the_beginning() {
        let lay = Lay::of(px(580.), 3, false, 0);
        assert_eq!([lay.x(0), lay.x(1), lay.x(2)], [px(4.), px(32.), px(60.)]);
    }

    #[test]
    fn the_nearest_request_is_pointed_at() {
        let lay = Lay::of(px(580.), 3, true, 0);
        for (x, spot) in [
            (0., Spot::Request(0)),
            (17., Spot::Request(0)),
            (19., Spot::Request(1)),
            (60., Spot::Request(2)),
            (65., Spot::Request(2)),
            (80., Spot::End),
        ] {
            assert_eq!(lay.spot(px(x)), spot, "{x}");
        }
        let folded = Lay::of(px(368.), 60, true, 0);
        assert_eq!(folded.spot(px(8.)), Spot::Earlier);
        assert_eq!(folded.spot(folded.x(27)), Spot::Request(27));
        let back = Lay::of(px(368.), 60, true, folded.pages());
        assert_eq!(back.spot(back.ends()), Spot::Later);
        assert!(!back.works && back.has(27), "{back:?}");
    }

    #[test]
    fn at_home_all_lines_end_on_one_place() {
        let room = px(136.);
        for count in [1, 3, 10, 60] {
            let lay = Lay::at_home(room, count);
            assert_eq!(lay.x(count - 1), room - token::TAIL, "{count}");
            assert!(lay.x(lay.before) >= px(0.), "{count}");
        }
    }

    #[test]
    fn a_line_goes_from_one_place_to_the_other() {
        let (was, is) = (
            Lay::of(px(580.), 20, false, 0),
            Lay::of(px(580.), 40, false, 0),
        );
        let near = |one: Pixels, other: Pixels| (one - other).abs() < px(0.01);
        assert!(near(was.between(&is, 0.).x(7), was.x(7)));
        assert!(near(was.between(&is, 1.).x(7), is.x(7)));
        let folded = Lay::of(px(368.), 60, false, 0);
        assert!(near(was.between(&folded, 1.).x(40), folded.x(40)));
    }
}
