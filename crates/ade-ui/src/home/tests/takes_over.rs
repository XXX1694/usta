use ade_core::{AgentStatus, TaskSession};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Pixels, TestAppContext, px};

use super::{Desk, RESTED, TICK, told, two_who_wait};
use crate::tokens::waits::ANSWER_ON_HOME_STANDS;
use crate::{ids, prefs};

const MOST_IN_A_FRAME: f32 = 0.2;
const NEAR: f32 = 6.;
const A_ROUNDING: f32 = 1.;

impl Desk<'_> {
    fn head_of(&mut self, session: &TaskSession) -> Pixels {
        let (sheet, row) = (
            ids::lit_on_home(session.id),
            ids::session_menu("home", session.id),
        );
        self.cx.update(|window, _| {
            let island = window.try_find(sheet).map(|sheet| sheet.bounds());
            island.unwrap_or_else(|| window.find(row).bounds()).top()
        })
    }

    fn goes_to_work(&mut self, session: &TaskSession) {
        let mut works = session.clone();
        works.agent_status = AgentStatus::Working;
        self.hears(vec![told(&works)]);
    }

    fn until_it_turns(&mut self) {
        let ticks = ANSWER_ON_HOME_STANDS.as_millis() / TICK.as_millis();
        self.pass(ticks as usize);
    }
}

fn steps(tops: &[Pixels]) -> f32 {
    let (Some(first), Some(last)) = (tops.first(), tops.last()) else {
        return 0.;
    };
    let way = (*last - *first).abs();
    let steps = tops.windows(2).map(|pair| (pair[1] - pair[0]).abs() / way);
    steps.fold(0., f32::max)
}

fn goes_one_way(tops: &[Pixels]) -> bool {
    let near = px(A_ROUNDING);
    let up = tops.windows(2).all(|pair| pair[1] <= pair[0] + near);
    up || tops.windows(2).all(|pair| pair[1] + near >= pair[0])
}

#[gpui_kit::test]
fn the_next_question_glides_to_the_place_of_the_answered_one(cx: &mut TestAppContext) {
    let (mut desk, port, install) = two_who_wait(cx);
    let below = desk.session("Write the test", AgentStatus::Working);
    desk.hears(vec![told(&below)]);
    desk.pass(RESTED);
    let place = desk.head_of(&port);
    desk.press("1");
    desk.goes_to_work(&port);
    assert_eq!(desk.head_of(&port), place, "the answer stands");
    let (mut next, mut under) = (vec![desk.head_of(&install)], vec![desk.head_of(&below)]);
    desk.until_it_turns();
    for _ in 0..RESTED {
        next.push(desk.head_of(&install));
        under.push(desk.head_of(&below));
        desk.pass(1);
    }
    assert!(steps(&next) < MOST_IN_A_FRAME, "{next:?}");
    assert!(steps(&under) < MOST_IN_A_FRAME, "{under:?}");
    assert!(goes_one_way(&under), "it dips and comes back: {under:?}");
    assert!(next.is_sorted_by(|one, after| one >= after), "{next:?}");
    let rested = desk.head_of(&install);
    assert!((rested - place).abs() < px(NEAR), "{rested} and {place}");
}

#[gpui_kit::test]
fn the_last_answer_folds_and_what_is_below_glides_up(cx: &mut TestAppContext) {
    let (mut desk, port, install) = two_who_wait(cx);
    let below = desk.session("Write the test", AgentStatus::Working);
    desk.goes_to_work(&install);
    desk.hears(vec![told(&below)]);
    desk.pass(RESTED);
    desk.press("1");
    desk.goes_to_work(&port);
    let mut tops = vec![desk.head_of(&below)];
    desk.until_it_turns();
    for _ in 0..RESTED {
        tops.push(desk.head_of(&below));
        desk.pass(1);
    }
    assert!(steps(&tops) < MOST_IN_A_FRAME, "{tops:?}");
    assert!(goes_one_way(&tops), "{tops:?}");
}

#[gpui_kit::test]
fn without_motion_the_next_question_is_simply_there(cx: &mut TestAppContext) {
    let (mut desk, port, install) = two_who_wait(cx);
    desk.cx
        .update(|_, cx| prefs::change(cx, |prefs| prefs.reduce_motion = Some(true)));
    desk.pass(RESTED);
    let place = desk.head_of(&port);
    desk.press("1");
    desk.goes_to_work(&port);
    assert_eq!(desk.head_of(&port), place, "the answer is still told");
    desk.until_it_turns();
    desk.pass(1);
    let top = desk.head_of(&install);
    desk.pass(1);
    assert_eq!(desk.head_of(&install), top);
    assert!((top - place).abs() < px(NEAR), "{top} and {place}");
}
