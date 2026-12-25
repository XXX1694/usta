use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, SessionId, TaskSession};
use ade_ui::cockpit::GroupKey;
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    ElementId, Entity, Modifiers, Pixels, TestAppContext, VisualTestContext, point, px,
};

use crate::support::wakeups::pass;
use crate::support::{cockpit, feed, frame, open, open_session, project, session};

const TRAVEL: usize = 30;

struct Crowd {
    shell: Entity<Shell>,
    sessions: Vec<TaskSession>,
}

fn crowd(count: usize, cx: &mut TestAppContext) -> (Crowd, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let sessions: Vec<TaskSession> = (0..count)
        .map(|at| session(&harbor, &format!("Task {at}"), AgentStatus::Working))
        .collect();
    let mut events = vec![BusEvent::Project(Arc::new(harbor))];
    let told = sessions.iter().cloned().map(Arc::new);
    events.extend(told.map(BusEvent::Session));
    feed(&shell, cx, events);
    pass(TRAVEL, cx);
    (Crowd { shell, sessions }, cx)
}

impl Crowd {
    fn turns(&self, at: usize, status: AgentStatus, cx: &mut VisualTestContext) {
        let mut turned = self.sessions[at].clone();
        turned.agent_status = status;
        turned.touch();
        let event = BusEvent::Session(Arc::new(turned));
        feed(&self.shell, cx, vec![event]);
    }

    fn listed(&self, cx: &mut VisualTestContext) -> Vec<usize> {
        let listed = cockpit(&self.shell, cx).read_with(cx, |view, _| view.listed_sessions());
        let place = |id: &SessionId| self.sessions.iter().position(|known| known.id == *id);
        listed.iter().filter_map(place).collect()
    }

    fn row(&self, at: usize) -> ElementId {
        ids::sidebar_session(self.sessions[at].id)
    }
}

fn top(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> Pixels {
    let id = id.into();
    cx.update(|window, _| window.find(id).bounds().origin.y)
}

fn wait(millis: u64, cx: &mut VisualTestContext) {
    cx.executor().advance_clock(Duration::from_millis(millis));
    cx.run_until_parked();
    frame(cx);
}

fn leaves_the_list(cx: &mut VisualTestContext) {
    cx.simulate_mouse_move(point(px(900.), px(500.)), None, Modifiers::default());
    frame(cx);
}

#[gpui_kit::test]
fn a_session_that_asks_goes_up_at_once_when_no_hand_is_near(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(3, cx);
    assert_eq!(crowd.listed(cx), [0, 1, 2]);
    crowd.turns(2, AgentStatus::NeedsYou, cx);
    assert_eq!(crowd.listed(cx), [2, 0, 1]);
    pass(TRAVEL, cx);
    let above = top(cx, ids::sidebar_group(GroupKey::NeedsYou));
    assert!(above < top(cx, ids::sidebar_group(GroupKey::Working)));
}

#[gpui_kit::test]
fn nothing_changes_its_place_under_the_pointer(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(3, cx);
    cx.update(|window, cx| window.hover(crowd.row(0), cx));
    crowd.turns(2, AgentStatus::NeedsYou, cx);
    assert_eq!(
        crowd.listed(cx),
        [0, 1, 2],
        "a click lands where it was aimed"
    );
    let waits = ids::sidebar_waiting(crowd.sessions[2].id);
    assert!(
        cx.update(|window, _| window.try_find(waits).is_some()),
        "the row itself says at once that it waits"
    );
    leaves_the_list(cx);
    wait(250, cx);
    assert_eq!(crowd.listed(cx), [0, 1, 2]);
    wait(60, cx);
    assert_eq!(crowd.listed(cx), [2, 0, 1]);
}

#[gpui_kit::test]
fn a_pointer_left_over_the_list_holds_it_for_five_seconds_only(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(3, cx);
    cx.update(|window, cx| window.hover(crowd.row(0), cx));
    crowd.turns(1, AgentStatus::NeedsYou, cx);
    wait(4_900, cx);
    assert_eq!(crowd.listed(cx), [0, 1, 2]);
    wait(200, cx);
    assert_eq!(crowd.listed(cx), [1, 0, 2]);
}

#[gpui_kit::test]
fn the_numbers_mean_the_same_as_long_as_command_is_held(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(3, cx);
    open_session(&crowd.shell, cx, crowd.sessions[0].id);
    cx.simulate_modifiers_change(Modifiers::command());
    crowd.turns(2, AgentStatus::NeedsYou, cx);
    wait(20_000, cx);
    assert_eq!(crowd.listed(cx), [0, 1, 2], "it is still held");
    cx.update(|window, cx| window.hover(crowd.row(0), cx));
    leaves_the_list(cx);
    wait(400, cx);
    assert_eq!(
        crowd.listed(cx),
        [0, 1, 2],
        "the pointer is gone, the key is not"
    );
    cx.simulate_modifiers_change(Modifiers::default());
    wait(250, cx);
    assert_eq!(crowd.listed(cx), [0, 1, 2]);
    wait(60, cx);
    assert_eq!(crowd.listed(cx), [2, 0, 1]);
}

#[gpui_kit::test]
fn a_key_that_comes_up_does_not_take_the_list_from_under_the_pointer(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(3, cx);
    open_session(&crowd.shell, cx, crowd.sessions[0].id);
    cx.update(|window, cx| window.hover(crowd.row(0), cx));
    crowd.turns(2, AgentStatus::NeedsYou, cx);
    for keys in [
        Modifiers::shift(),
        Modifiers::command(),
        Modifiers::default(),
    ] {
        cx.simulate_modifiers_change(keys);
        wait(400, cx);
        assert_eq!(crowd.listed(cx), [0, 1, 2], "{keys:?}");
    }
    wait(5_000, cx);
    assert_eq!(crowd.listed(cx), [2, 0, 1]);
}

#[gpui_kit::test]
fn what_the_person_does_to_the_list_is_done_at_once(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(3, cx);
    cx.update(|window, cx| window.hover(crowd.row(0), cx));
    let pinned = crowd.sessions[2].id;
    cockpit(&crowd.shell, cx).update(cx, |cockpit, cx| cockpit.toggle_pin(pinned, cx));
    assert_eq!(crowd.listed(cx), [2, 0, 1]);
}

#[gpui_kit::test]
fn a_row_travels_to_its_new_place_and_the_others_part(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(4, cx);
    let (from, still) = (top(cx, crowd.row(3)), top(cx, crowd.row(0)));
    let below = top(cx, ids::SIDEBAR_PROJECTS);
    crowd.turns(3, AgentStatus::NeedsYou, cx);
    let begins = top(cx, crowd.row(3));
    pass(6, cx);
    let sixth = top(cx, crowd.row(3));
    pass(5, cx);
    let eleventh = top(cx, crowd.row(3));
    pass(TRAVEL, cx);
    let to = top(cx, crowd.row(3));
    assert!(to < from && to < top(cx, crowd.row(0)));
    let share = |at: Pixels| (from - at) / (from - to);
    assert!(
        share(begins) < 0.05,
        "it begins where it was: {}",
        share(begins)
    );
    assert!((share(sixth) - 0.62).abs() < 0.04, "{}", share(sixth));
    assert!((share(eleventh) - 0.89).abs() < 0.03, "{}", share(eleventh));
    assert!(top(cx, crowd.row(0)) > still, "the others made room");
    assert!(top(cx, ids::SIDEBAR_PROJECTS) > below, "a heading came");
}

#[gpui_kit::test]
fn a_row_with_a_long_way_goes_out_and_comes_up_there(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(9, cx);
    let from = top(cx, crowd.row(8));
    crowd.turns(8, AgentStatus::NeedsYou, cx);
    pass(2, cx);
    assert_eq!(top(cx, crowd.row(8)), from);
    pass(3, cx);
    let there = top(cx, crowd.row(8));
    assert!(there < top(cx, crowd.row(0)), "it is never seen on its way");
    pass(TRAVEL, cx);
    assert_eq!(top(cx, crowd.row(8)), there);
}

#[gpui_kit::test]
fn the_plate_of_the_open_session_glides_to_the_next(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(8, cx);
    open_session(&crowd.shell, cx, crowd.sessions[0].id);
    pass(TRAVEL, cx);
    let from = top(cx, ids::SIDEBAR_PLATE);
    assert_eq!(from, top(cx, crowd.row(0)));
    open_session(&crowd.shell, cx, crowd.sessions[2].id);
    let to = top(cx, crowd.row(2));
    pass(6, cx);
    let share = (top(cx, ids::SIDEBAR_PLATE) - from) / (to - from);
    assert!((0.55..0.72).contains(&share), "{share}");
    pass(TRAVEL, cx);
    assert_eq!(top(cx, ids::SIDEBAR_PLATE), to);
    open_session(&crowd.shell, cx, crowd.sessions[0].id);
    pass(TRAVEL, cx);
    open_session(&crowd.shell, cx, crowd.sessions[7].id);
    assert_eq!(
        top(cx, ids::SIDEBAR_PLATE),
        top(cx, crowd.row(7)),
        "farther than five rows it does not travel"
    );
}
