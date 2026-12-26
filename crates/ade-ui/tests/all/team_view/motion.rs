use super::stage::{BEATS, WIDE, set};
use crate::support::wakeups::{let_the_toolkit_rest, live_for, watch};
use ade_core::{AgentStatus, Scene};
use ade_ui::{ids, prefs, stage};
use gpui_kit::TestAppContext;
use std::time::Duration;

#[gpui_kit::test]
fn a_team_at_work_keeps_the_beat_of_the_chat_and_one_at_rest_wakes_nothing(
    cx: &mut TestAppContext,
) {
    let mut set = set(Scene::Team, WIDE, cx);
    let (count, _watching) = set.wakeups();
    live_for(Duration::from_secs(4), set.cx);
    assert!(count.get() <= 4 * BEATS + 5, "{} in 4 s", count.get());

    let left = set
        .cx
        .update(|_, cx| stage::current(cx).unwrap().read(cx).cues_left());
    set.cue(left);
    set.rest();
    let id = set.shown();
    let status = set.cockpit.read_with(set.cx, |cockpit, _| {
        cockpit.state().session(id).unwrap().agent_status
    });
    assert_eq!(status, AgentStatus::ReadyForReview);
    assert!(set.sees(ids::TEAM_FOUND), "what the check found is told");
    live_for(Duration::from_secs(3), set.cx);
    count.set(0);
    live_for(Duration::from_secs(3), set.cx);
    assert_eq!(count.get(), 0);
}

#[gpui_kit::test]
fn with_reduced_motion_a_team_at_work_wakes_nothing(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    set.cx
        .update(|_, cx| prefs::change(cx, |prefs| prefs.reduce_motion = Some(true)));
    live_for(Duration::from_secs(2), set.cx);
    let (count, _watching) = set.wakeups();
    live_for(Duration::from_secs(3), set.cx);
    assert_eq!(count.get(), 0);
}

#[gpui_kit::test]
fn an_open_team_asks_for_no_more_frames_than_the_chat_beside_it(cx: &mut TestAppContext) {
    let set = set(Scene::TeamCrowd, WIDE, cx);
    let_the_toolkit_rest(set.cx);
    let woke = watch(&set.shell, set.cx);
    live_for(Duration::from_secs(2), set.cx);
    assert!(woke.frames() <= 2 * BEATS + 2, "{} frames", woke.frames());
}
