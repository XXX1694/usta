use chrono::Local;
use gpui_kit::base::test_support::texts;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Modifiers, Pixels, TestAppContext, point, px};

use super::night::{Slept, a_night};
use super::{Desk, RESTED};
use crate::ids;
use crate::prefs;

impl Desk<'_> {
    fn hours(&mut self) -> (Pixels, Pixels) {
        self.cx.update(|window, _| {
            let hours = window.find(ids::HOME_NIGHT_HOURS).bounds();
            (hours.left(), hours.size.width)
        })
    }

    fn points_at_the_night(&mut self, night: &Slept, x: Pixels) {
        let row = ids::queue_over(night.tasks[1].id);
        let y = self
            .cx
            .update(|window, _| window.find(row).bounds().center().y);
        let none = Modifiers::none();
        self.cx.simulate_mouse_move(point(x, y), None, none);
    }

    fn moment(&mut self) -> Option<String> {
        self.cx.update(|window, _| {
            let moment = ids::HOME_NIGHT_MOMENT.into();
            let drawn = texts(window);
            let own = drawn.iter().find(|text| text.path().contains(&moment));
            own.map(|text| text.text().to_owned())
        })
    }
}

fn half_way(night: &Slept) -> [String; 2] {
    let half = night.at((5 + 9 * 60) / 2);
    [half, half + chrono::TimeDelta::minutes(1)]
        .map(|at| at.with_timezone(&Local).format("%H:%M").to_string())
}

#[gpui_kit::test]
fn the_pointer_over_the_night_tells_its_time_over_every_row(cx: &mut TestAppContext) {
    let (mut desk, night, _) = a_night(cx);
    assert_eq!(desk.moment(), None);
    let (left, width) = desk.hours();
    desk.points_at_the_night(&night, left + width / 2.);
    desk.pass(RESTED);
    let told = desk.moment().expect("the time under the pointer");
    assert!(half_way(&night).contains(&told), "{told}");

    desk.points_at_the_night(&night, left - px(40.));
    desk.pass(RESTED);
    assert_eq!(desk.moment(), None, "a name has no time of its own");

    desk.points_at_the_night(&night, left + width / 4.);
    desk.pass(RESTED);
    assert!(desk.moment().is_some_and(|other| other < told));
    desk.press("down");
    desk.pass(RESTED);
    assert_eq!(desk.moment(), None, "the keyboard walks without it");
}

#[gpui_kit::test]
fn with_reduce_motion_the_time_is_there_and_gone_at_once(cx: &mut TestAppContext) {
    let (mut desk, night, _) = a_night(cx);
    desk.cx
        .update(|_, cx| prefs::change(cx, |prefs| prefs.reduce_motion = Some(true)));
    desk.pass(RESTED);
    let (left, width) = desk.hours();
    desk.points_at_the_night(&night, left + width / 2.);
    desk.pass(1);
    assert!(desk.moment().is_some());
    desk.points_at_the_night(&night, left - px(40.));
    desk.pass(1);
    assert_eq!(desk.moment(), None);
}
