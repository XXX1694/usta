use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, SessionId, TaskSession};
use ade_ui::{Shell, ids};
use ade_words as say;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    ElementId, Entity, Modifiers, Pixels, TestAppContext, VisualTestContext, point, px,
};

use crate::support::board::label;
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

    fn pill(&self, at: usize) -> ElementId {
        ids::pill(self.sessions[at].id)
    }

    fn runs_its_sign(&self, at: usize, cx: &mut VisualTestContext) -> bool {
        let id = self.sessions[at].id;
        self.shell.read_with(cx, |shell, cx| {
            shell.strip().read(cx).running_of(id).is_some()
        })
    }

    fn spoken(&self, at: usize, cx: &mut VisualTestContext) -> String {
        label(cx, self.pill(at)).unwrap_or_default()
    }
}

fn left(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> Pixels {
    let id = id.into();
    cx.update(|window, _| window.find(id).bounds().origin.x)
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
fn a_session_that_asks_travels_to_its_new_place_when_no_hand_is_near(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(3, cx);
    assert_eq!(crowd.listed(cx), [0, 1, 2]);
    let from = left(cx, crowd.pill(2));
    let to = left(cx, crowd.pill(0));
    crowd.turns(2, AgentStatus::NeedsYou, cx);
    assert_eq!(crowd.listed(cx), [2, 0, 1]);
    pass(6, cx);
    let midway = left(cx, crowd.pill(2));
    assert!(
        midway < from && midway > to,
        "midway between old and new left: {from:?} {midway:?} {to:?}"
    );
    pass(TRAVEL, cx);
    assert_eq!(left(cx, crowd.pill(2)), to, "it ends at the first place");
    assert!(left(cx, crowd.pill(2)) < left(cx, crowd.pill(0)));
    assert!(left(cx, crowd.pill(0)) < left(cx, crowd.pill(1)));
}

#[gpui_kit::test]
fn with_reduce_motion_a_pill_that_asks_is_at_its_new_place_at_once(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(3, cx);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    frame(cx);
    let to = left(cx, crowd.pill(0));
    crowd.turns(2, AgentStatus::NeedsYou, cx);
    frame(cx);
    assert_eq!(crowd.listed(cx), [2, 0, 1]);
    assert_eq!(
        left(cx, crowd.pill(2)),
        to,
        "with reduced motion it is simply there"
    );
    assert!(left(cx, crowd.pill(2)) < left(cx, crowd.pill(0)));
}

#[gpui_kit::test]
fn nothing_changes_its_place_under_the_pointer(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(3, cx);
    cx.update(|window, cx| window.hover(crowd.pill(0), cx));
    crowd.turns(2, AgentStatus::NeedsYou, cx);
    assert_eq!(
        crowd.listed(cx),
        [0, 1, 2],
        "a click lands where it was aimed"
    );
    let waits = ids::pill_waits(crowd.sessions[2].id);
    assert!(
        cx.update(|window, _| window.try_find(waits).is_some()),
        "the pill itself says at once that it waits"
    );
    assert!(
        left(cx, crowd.pill(0)) < left(cx, crowd.pill(2)),
        "and stands where it stood"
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
    cx.update(|window, cx| window.hover(crowd.pill(0), cx));
    crowd.turns(1, AgentStatus::NeedsYou, cx);
    wait(4_900, cx);
    assert_eq!(crowd.listed(cx), [0, 1, 2]);
    wait(200, cx);
    assert_eq!(crowd.listed(cx), [1, 0, 2]);
}

#[gpui_kit::test]
fn a_pill_held_in_its_place_wears_its_new_state_at_once(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(3, cx);
    let works = say::signal::spoken_working();
    assert!(
        crowd.runs_its_sign(1, cx),
        "a pill that works runs its sign"
    );
    assert!(crowd.spoken(1, cx).contains(works));
    cx.update(|window, cx| window.hover(crowd.pill(0), cx));
    crowd.turns(1, AgentStatus::ReadyForReview, cx);
    assert_eq!(crowd.listed(cx), [0, 1, 2], "it stands where it stood");
    assert!(!crowd.runs_its_sign(1, cx), "its sign stands still at once");
    let told = crowd.spoken(1, cx);
    assert!(!told.is_empty() && !told.contains(works), "{told}");
    assert!(crowd.runs_its_sign(2, cx), "who works beside it goes on");
    wait(5_100, cx);
    assert_eq!(crowd.listed(cx), [0, 2, 1], "then it goes to its own place");
}

#[gpui_kit::test]
fn the_numbers_mean_the_same_as_long_as_command_is_held(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(3, cx);
    open_session(&crowd.shell, cx, crowd.sessions[0].id);
    cx.simulate_modifiers_change(Modifiers::command());
    crowd.turns(2, AgentStatus::NeedsYou, cx);
    wait(20_000, cx);
    assert_eq!(crowd.listed(cx), [0, 1, 2], "it is still held");
    cx.update(|window, cx| window.hover(crowd.pill(0), cx));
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
    cx.update(|window, cx| window.hover(crowd.pill(0), cx));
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
    cx.update(|window, cx| window.hover(crowd.pill(0), cx));
    let pinned = crowd.sessions[2].id;
    cockpit(&crowd.shell, cx).update(cx, |cockpit, cx| cockpit.toggle_pin(pinned, cx));
    assert_eq!(crowd.listed(cx), [2, 0, 1]);
}

#[gpui_kit::test]
fn the_plate_of_the_open_session_glides_to_the_next(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(8, cx);
    open_session(&crowd.shell, cx, crowd.sessions[0].id);
    pass(TRAVEL, cx);
    let from = left(cx, ids::STRIP_PLATE);
    assert_eq!(from, left(cx, crowd.pill(0)));
    open_session(&crowd.shell, cx, crowd.sessions[2].id);
    let to = left(cx, crowd.pill(2));
    pass(6, cx);
    let share = (left(cx, ids::STRIP_PLATE) - from) / (to - from);
    assert!((0.55..0.72).contains(&share), "{share}");
    pass(TRAVEL, cx);
    assert_eq!(left(cx, ids::STRIP_PLATE), to);
    open_session(&crowd.shell, cx, crowd.sessions[7].id);
    pass(3, cx);
    let far = left(cx, ids::STRIP_PLATE);
    assert!(
        far > to && far < left(cx, crowd.pill(7)),
        "in a strip it glides however far the next pill is: {far:?}"
    );
}
