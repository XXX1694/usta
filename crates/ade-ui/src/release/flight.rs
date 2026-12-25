use std::cell::Cell;
use std::f32::consts::PI;
use std::rc::Rc;
use std::time::Duration;

use ade_release::Release;
use gpui_kit::prelude::*;
use gpui_kit::{Bounds, Pixels, Point, Window, canvas, point};

use crate::feather::{Mood, paint_at};
use crate::motion::opened;
use crate::tokens::feather::{FALLS_FROM, FALLS_TO, SWAYS, TILTS, TURNS};
use crate::tokens::motion::{FALL, FALL_ROOM, FALL_SEEN, OPENS, WORDS_COME, WORDS_WAIT};
use crate::tokens::size;

const STEPS: u32 = 12;

pub(super) type Slot = Rc<Cell<Option<Point<Pixels>>>>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Flight(Duration);

#[derive(Clone, Copy, Debug, PartialEq)]
struct Fallen {
    at: (f32, f32),
    tilt: f32,
    seen: f32,
}

impl Flight {
    pub(super) fn after(passed: Duration) -> Option<Self> {
        (passed < FALL + OPENS).then_some(Self(passed))
    }

    pub(super) fn has_room(self) -> bool {
        self.0 >= FALL_ROOM
    }

    fn extent(self) -> Pixels {
        let (large, small) = (size::LOGO.px(), size::ICON_SM.px());
        large + (small - large) * opened(self.0.saturating_sub(FALL_ROOM))
    }

    pub(crate) fn words(self) -> f32 {
        let since = self.0.saturating_sub(FALL + WORDS_WAIT);
        (since.as_secs_f32() / WORDS_COME.as_secs_f32()).min(1.0)
    }

    pub(crate) fn has_landed(self) -> bool {
        self.0 >= FALL
    }

    fn fallen(self, to: (f32, f32)) -> Fallen {
        let share = (self.0.as_secs_f32() / FALL.as_secs_f32()).min(1.0);
        let left = 1.0 - share;
        let calms = left * left.sqrt();
        let sways = (TURNS * PI * share).sin() * left;
        let falls = f32::midpoint(1.0, -(PI * share).cos());
        Fallen {
            at: (
                to.0 + (FALLS_FROM.0 - to.0) * calms + SWAYS * sways,
                FALLS_FROM.1 + (to.1 - FALLS_FROM.1) * falls,
            ),
            tilt: TILTS * (TURNS * PI * share).cos() * calms,
            seen: (self.0.as_secs_f32() / FALL_SEEN.as_secs_f32()).min(1.0),
        }
    }
}

pub(super) fn keeps_its_place(slot: &Slot) -> impl IntoElement + use<> {
    let slot = Rc::clone(slot);
    canvas(
        move |bounds, _, _| slot.set(Some(bounds.center())),
        |_, (), _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

pub(super) fn down_to_the_bar(
    release: Release,
    flight: Flight,
    slot: &Slot,
) -> impl IntoElement + Styled + use<> {
    let slot = Rc::clone(slot);
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, (), window: &mut Window, cx| {
            let Some(slot) = slot.get().filter(|_| !flight.has_landed()) else {
                return;
            };
            let to = slot - bounds.origin;
            let fallen = flight.fallen((to.x.into(), to.y.into()));
            let at = bounds.origin + point(fallen.at.0.into(), fallen.at.1.into());
            let extent = flight.extent();
            let place = Bounds::centered_at(at, gpui_kit::size(extent, extent));
            let mood = Mood::Falls(fallen.tilt);
            paint_at(&release, place, mood, fallen.seen, window, cx);
        },
    )
}

pub(crate) fn steps_of_a_fall(release: Release) -> impl IntoElement + use<> {
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, (), window: &mut Window, cx| {
            let extent = size::LOGO.px();
            let to = (FALLS_TO.0, f32::from(bounds.size.height) - FALLS_TO.1);
            for step in 0..=STEPS {
                let fallen = Flight(FALL * step / STEPS).fallen(to);
                let at = bounds.origin + point(fallen.at.0.into(), fallen.at.1.into());
                let place = Bounds::centered_at(at, gpui_kit::size(extent, extent));
                paint_at(&release, place, Mood::Falls(fallen.tilt), 1.0, window, cx);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLOT: (f32, f32) = (34.0, 636.0);

    #[test]
    fn the_feather_falls_as_it_was_drawn() {
        for (at, x, y, tilt) in [
            (0, 150.0, 72.0, 42.0),
            (200, 167.0, 110.0, 0.0),
            (400, 97.0, 213.0, -23.0),
            (600, 48.0, 354.0, 0.0),
            (800, 56.0, 495.0, 8.0),
            (1_000, 51.0, 598.0, 0.0),
            (1_200, 34.0, 636.0, 0.0),
        ] {
            let fallen = Flight(Duration::from_millis(at)).fallen(SLOT);
            assert!((fallen.at.0 - x).abs() < 2.0, "x {fallen:?} at {at}");
            assert!((fallen.at.1 - y).abs() < 2.0, "y {fallen:?} at {at}");
            assert!((fallen.tilt - tilt).abs() < 2.0, "tilt {fallen:?} at {at}");
        }
    }

    #[test]
    fn it_only_goes_down_and_then_rests() {
        let at = |passed: u64| Flight(Duration::from_millis(passed));
        let mut before = at(0).fallen(SLOT).at.1;
        for passed in (0..=1_200).step_by(16) {
            let now = at(passed).fallen(SLOT).at.1;
            assert!(now >= before, "{passed}");
            before = now;
        }
        assert!(!at(700).has_room() && at(770).has_room());
        assert_eq!(at(700).extent(), size::LOGO.px());
        assert_eq!(at(1_200).extent(), size::ICON_SM.px());
        assert_eq!(at(1_280).words(), 0.0);
        assert!(!at(1_199).has_landed() && at(1_200).has_landed());
        assert_eq!(Flight::after(Duration::from_millis(1_630)), None);
    }
}
