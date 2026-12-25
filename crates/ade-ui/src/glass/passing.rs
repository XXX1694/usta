use std::sync::Arc;
use std::time::{Duration, Instant};

use ade_devices::live::Turn;
use gpui_kit::{Bounds, Context, Pixels, Window, fill, point, px};

use super::body::{Body, Eye};
use super::draw::{Laid, Paints};
use super::{Screen, Shown};
use crate::motion::{now, opened};
use crate::tokens::ease_out;
use crate::tokens::motion::{OPENS, TURN, WORDS_GO, WORDS_WAIT};

#[derive(Clone)]
pub(crate) struct Before {
    laid: Laid,
    body: Body,
    held: Turn,
    picture: Option<Arc<Shown>>,
}

#[derive(Clone)]
pub(super) struct Passing {
    before: Before,
    since: Instant,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Step {
    contour: f32,
    is_of_the_new: bool,
    shown: f32,
}

impl Step {
    fn after(passed: Duration) -> Option<Self> {
        let is_of_the_new = passed >= WORDS_WAIT;
        let share = |of: Duration, length: Duration| of.as_secs_f32() / length.as_secs_f32();
        let shown = match is_of_the_new {
            true => ease_out(share(passed - WORDS_WAIT, TURN)),
            false => 1.0 - share(passed, WORDS_GO).min(1.0),
        };
        (passed < OPENS).then(|| Self {
            contour: opened(passed),
            is_of_the_new,
            shown,
        })
    }
}

impl Passing {
    pub(super) fn begins(before: Before, now: Instant) -> Self {
        Self { before, since: now }
    }

    pub(super) fn step(&self, now: Instant) -> Option<Step> {
        Step::after(now.saturating_duration_since(self.since))
    }
}

impl Before {
    fn towards(
        &self,
        (to, room): (&Laid, Bounds<Pixels>),
        body: &Body,
        step: Step,
    ) -> (Laid, Body) {
        let from = self.laid.within(room);
        let between = |one: Pixels, other: Pixels| one + (other - one) * step.contour;
        let bounds = |one: Bounds<Pixels>, other: Bounds<Pixels>| {
            Bounds::from_corners(
                point(
                    between(one.left(), other.left()),
                    between(one.top(), other.top()),
                ),
                point(
                    between(one.right(), other.right()),
                    between(one.bottom(), other.bottom()),
                ),
            )
        };
        let unit = between(from.unit, to.unit).max(px(1.));
        let of_the_unit = |one: f32, other: f32| between(from.unit * one, to.unit * other) / unit;
        let laid = Laid {
            body: bounds(from.body, to.body),
            picture: bounds(from.picture, to.picture),
            unit,
            corner: between(from.corner, to.corner),
        };
        let (eye, marks) = match step.is_of_the_new {
            true => (body.eye, body.marks),
            false => (Eye::None, self.body.marks),
        };
        let body = Body {
            corner: of_the_unit(self.body.corner, body.corner),
            outer: of_the_unit(self.body.outer, body.outer),
            side: of_the_unit(self.body.side, body.side),
            ends: of_the_unit(self.body.ends, body.ends),
            eye,
            marks,
        };
        (laid, body)
    }
}

pub(super) struct Face<'a> {
    pub(super) laid: Laid,
    pub(super) body: Body,
    pub(super) held: Turn,
    pub(super) picture: Option<&'a Arc<Shown>>,
    pub(super) shown: f32,
}

impl<'a> Face<'a> {
    pub(super) fn on_its_way(
        self,
        passing: Option<&'a Passing>,
        room: Bounds<Pixels>,
        now: Instant,
    ) -> Self {
        let step = passing.and_then(|passing| Some((passing.step(now)?, &passing.before)));
        let Some((step, before)) = step else {
            return self;
        };
        let (laid, body) = before.towards((&self.laid, room), &self.body, step);
        let face = Self { laid, body, ..self };
        match step.is_of_the_new {
            true => Self {
                shown: face.shown.min(step.shown),
                ..face
            },
            false => Self {
                held: before.held,
                picture: before.picture.as_ref(),
                shown: step.shown,
                ..face
            },
        }
    }

    pub(super) fn paint(self, paints: Paints, window: &mut Window) {
        let place = self.laid.picture;
        match self.picture {
            Some(picture) => picture.paint(place, window),
            None => window.paint_quad(fill(place, paints.bezel)),
        }
        if self.shown < 1.0 {
            let veil = paints.bezel.opacity(1.0 - self.shown);
            window.paint_quad(fill(place, veil));
        }
        self.laid.paint_body(&self.body, self.held, paints, window);
    }
}

impl Screen {
    pub(crate) fn is_watched(&self) -> bool {
        self.watched
    }

    pub(crate) fn leaves_its_place(&self) -> Option<Before> {
        let (_, held) = self.face();
        Some(Before {
            laid: self.laid.get()?,
            body: self.body(),
            held,
            picture: self.shown.clone(),
        })
    }

    pub(crate) fn comes_instead(&mut self, before: Before, cx: &mut Context<Self>) {
        if !cx.reduce_motion() {
            self.passing = Some(Passing::begins(before, now(cx)));
            cx.notify();
        }
    }

    pub fn is_coming(&self) -> bool {
        self.passing.is_some()
    }

    pub(super) fn body(&self) -> Body {
        let (size, _) = self.face();
        let masked = self.status.source.not_the_best.is_none();
        self.family.body_of(self.live.shape(), size, masked)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use gpui_kit::size;

    use super::super::body::Family;
    use super::*;

    const APPLE: (u32, u32) = (1206, 2622);
    const ANDROID: (u32, u32) = (1280, 2856);

    fn after(millis: u64) -> Option<Step> {
        Step::after(Duration::from_millis(millis))
    }

    fn laid(family: Family, shown: (u32, u32)) -> (Laid, Body) {
        let body = family.body(shown);
        let room = Bounds::new(point(px(0.), px(0.)), size(px(440.), px(700.)));
        let laid = Laid::in_room(room, 2., &body, shown, Turn::Upright);
        (laid.unwrap(), body)
    }

    #[test]
    fn the_old_picture_is_gone_in_60_ms_and_the_new_one_comes_from_90_for_240() {
        let shown = |millis| after(millis).map(|step| (step.is_of_the_new, step.shown));
        assert_eq!(shown(0), Some((false, 1.0)));
        assert_eq!(shown(60), Some((false, 0.0)));
        assert_eq!(shown(89), Some((false, 0.0)));
        assert_eq!(shown(90), Some((true, 0.0)));
        assert_eq!(shown(330), Some((true, 1.0)));
        assert!(shown(200).unwrap().1 < 1.0);
        assert_eq!(shown(430), None, "nothing moves after the contour stands");
    }

    #[test]
    fn the_contour_goes_from_one_phone_to_the_other_and_never_beyond() {
        let ((from, one), (to, other)) =
            (laid(Family::Apple, APPLE), laid(Family::Android, ANDROID));
        let before = Before {
            laid: from,
            body: one,
            held: Turn::Upright,
            picture: None,
        };
        let near = |a: Pixels, b: Pixels| (a - b).abs() < px(0.01);
        let room = Bounds::new(point(px(0.), px(0.)), size(px(440.), px(700.)));
        let at = |millis| before.towards((&to, room), &other, after(millis).unwrap());
        let (begins, body) = at(0);
        assert!(near(begins.body.size.width, from.body.size.width));
        assert!(near(begins.unit * body.outer, from.unit * one.outer));
        let widths: Vec<Pixels> = (0..430)
            .step_by(17)
            .map(|millis| at(millis).0.body.size.width)
            .collect();
        let grows = to.body.size.width > from.body.size.width;
        assert!(
            widths
                .windows(2)
                .all(|two| (two[1] >= two[0]) == grows || two[1] == two[0])
        );
        let low = Bounds::new(point(px(0.), px(0.)), size(px(440.), px(600.)));
        let (fitted, _) = before.towards((&to, low), &other, after(0).unwrap());
        assert!(fitted.body.bottom() <= low.bottom() + px(0.01));
        assert!(near(fitted.body.center().x, from.body.center().x));
        let (ends, body) = at(429);
        assert!((ends.body.size.width - to.body.size.width).abs() < px(0.3));
        assert!((ends.unit * body.outer - to.unit * other.outer).abs() < px(0.3));
    }
}
