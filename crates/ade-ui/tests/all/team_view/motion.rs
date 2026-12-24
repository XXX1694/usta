use super::stage::{BEATS, Set, WIDE, set};
use crate::support::wakeups::{let_the_toolkit_rest, live_for, watch};
use ade_core::{AgentStatus, Scene};
use ade_ui::team::TeamView;
use ade_ui::{ids, prefs, stage};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, point, px};
use std::time::Duration;

#[gpui_kit::test]
fn the_work_can_be_played_again_and_left_at_any_moment(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let verifier = set.key(3);
    set.click(ids::TEAM_REPLAY);
    let replays = |team: &TeamView, _: &_| team.is_a_replay();
    assert!(set.team.read_with(set.cx, replays));
    assert!(set.sees(ids::TEAM_FILM_TRACK));
    assert!(
        !set.sees(ids::team_member(Some(verifier))),
        "it was called later"
    );
    live_for(Duration::from_secs(15), set.cx);
    set.rest();
    assert!(set.sees(ids::team_member(Some(verifier))));
    let (count, _watching) = set.wakeups();
    live_for(Duration::from_secs(1), set.cx);
    assert_eq!(count.get(), 0, "a film that is over stands still");

    set.click(ids::TEAM_FILM_CLOSE);
    assert!(!set.team.read_with(set.cx, replays));
    assert!(!set.sees(ids::TEAM_FILM_TRACK));
}

#[gpui_kit::test]
fn a_replay_is_led_by_the_time_line_and_the_chat_steps_back(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let verifier = set.key(3);
    set.click(ids::TEAM_REPLAY);
    let at = |share: f32, set: &mut Set<'_>| {
        set.cx.update(|window, cx| {
            let track = window.find(ids::TEAM_FILM_TRACK).bounds();
            let place = point(track.size.width * share, px(20.));
            window.click_at(ids::TEAM_FILM_TRACK, place, cx);
        });
        set.rest();
    };
    at(0.99, &mut set);
    assert!(set.sees(ids::team_member(Some(verifier))), "near the end");
    at(0.4, &mut set);
    assert!(
        !set.sees(ids::team_member(Some(verifier))),
        "before it came"
    );
    let (count, _watching) = set.wakeups();
    live_for(Duration::from_secs(2), set.cx);
    assert_eq!(count.get(), 0, "it stands where it was put");
}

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
