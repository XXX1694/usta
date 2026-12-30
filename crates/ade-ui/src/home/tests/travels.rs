use ade_core::{AgentStatus, TaskSession};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Bounds, Pixels, TestAppContext};

use super::{Desk, RESTED, desk, told};
use crate::cockpit::HomeKey;
use crate::ids;

const MIDWAY: usize = 6;

fn card(desk: &mut Desk<'_>, session: &TaskSession) -> Bounds<Pixels> {
    let id = ids::home_card(session.id);
    desk.cx.update(|window, _| window.find(id).bounds())
}

fn lane(desk: &mut Desk<'_>, key: HomeKey) -> Bounds<Pixels> {
    let id = ids::home_lane(key.name());
    desk.cx.update(|window, _| window.find(id).bounds())
}

fn in_lane(card: Bounds<Pixels>, lane: Bounds<Pixels>) -> bool {
    card.left() >= lane.left() && card.right() <= lane.right()
}

fn ready(session: &TaskSession) -> TaskSession {
    let mut ready = session.clone();
    ready.agent_status = AgentStatus::ReadyForReview;
    ready.diff.files = 1;
    ready
}

#[gpui_kit::test]
fn a_card_that_becomes_ready_is_between_its_lanes_mid_travel(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let works = desk.session("Write the test", AgentStatus::Working);
    desk.hears(vec![told(&works)]);
    desk.pass(RESTED);
    let was = card(&mut desk, &works);
    let working = lane(&mut desk, HomeKey::Working);
    let ready_lane = lane(&mut desk, HomeKey::Review);
    assert!(in_lane(was, working), "it starts in Working");
    desk.hears(vec![told(&ready(&works))]);
    desk.pass(MIDWAY);
    let now = card(&mut desk, &works);
    let left = f32::from(now.left());
    let from = f32::from(was.left());
    let to = f32::from(ready_lane.left());
    assert!(
        left > from + 8. && left < to - 8.,
        "mid-travel the card is between Working ({from}) and Ready ({to}), not at {left}"
    );
    desk.pass(RESTED);
    let stood = card(&mut desk, &works);
    assert!(
        in_lane(stood, lane(&mut desk, HomeKey::Review)),
        "after the travel it stands in Ready"
    );
}

#[gpui_kit::test]
fn with_reduce_motion_a_card_that_becomes_ready_is_in_the_ready_lane_at_once(
    cx: &mut TestAppContext,
) {
    let mut desk = desk(cx);
    desk.cx.update(|_, cx| cx.set_reduce_motion(true));
    let works = desk.session("Write the test", AgentStatus::Working);
    desk.hears(vec![told(&works)]);
    desk.pass(RESTED);
    desk.hears(vec![told(&ready(&works))]);
    let now = card(&mut desk, &works);
    assert!(
        in_lane(now, lane(&mut desk, HomeKey::Review)),
        "reduce motion puts the card in Ready in one frame"
    );
}
