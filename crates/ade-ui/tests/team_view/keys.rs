use crate::stage::{NARROW, Set, WIDE, set};
use crate::support::next_reply;
use crate::support::wakeups::live_for;
use ade_core::{PermissionDecision, Scene, UserReply};
use ade_ui::cockpit::PanelTab;
use ade_ui::team::TeamView;
use ade_ui::{ids, prefs};
use gpui_kit::TestAppContext;
use std::time::Duration;

fn replays(set: &mut Set<'_>) -> bool {
    let replays = |team: &TeamView, _: &_| team.is_a_replay();
    set.team.read_with(set.cx, replays)
}

#[gpui_kit::test]
fn a_replay_is_started_and_left_without_a_mouse(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    set.press("cmd-shift-t");
    set.tab_to(ids::TEAM_REPLAY);
    set.press("enter");
    assert_eq!(set.opened(), None, "no page opens instead");
    assert!(replays(&mut set));
    set.press("escape");
    assert!(!replays(&mut set));

    set.click(ids::TEAM_REPLAY);
    assert!(replays(&mut set));
    set.press("escape");
    assert!(!replays(&mut set), "the keys go along with the mouse");
}

#[gpui_kit::test]
fn allow_by_the_keyboard_allows_and_opens_nothing(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, NARROW, cx);
    set.cue(2);
    set.rest();
    let card = set.question();
    set.leave_the_end();
    set.press("cmd-shift-t");
    let mut heard = set.bus.subscribe();
    set.tab_to(ids::team_ask(card, "Allow"));
    set.press("enter");
    let UserReply::Permission { decision, .. } = next_reply(&mut heard) else {
        panic!("not an answer to a permission");
    };
    assert_eq!(decision, PermissionDecision::AllowOnce);
    assert_eq!(set.opened(), None);
}

#[gpui_kit::test]
fn a_replay_in_steps_stands_when_it_is_told_to(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    set.cx
        .update(|_, cx| prefs::change(cx, |prefs| prefs.reduce_motion = Some(true)));
    set.click(ids::TEAM_REPLAY);
    let (count, _watching) = set.wakeups();
    live_for(Duration::from_secs(3), set.cx);
    assert!(count.get() > 0, "it goes from stop to stop");
    set.click(ids::TEAM_FILM_PLAY);
    count.set(0);
    live_for(Duration::from_secs(4), set.cx);
    assert_eq!(count.get(), 0, "it was told to stand");
    set.click(ids::TEAM_FILM_PLAY);
    count.set(0);
    live_for(Duration::from_secs(3), set.cx);
    assert!(count.get() > 0, "and to go on");
}

#[gpui_kit::test]
fn everything_one_can_click_is_reached_by_tab(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let left = set.cues_left();
    set.cue(left);
    set.rest();
    let (first, checker) = (set.key(0), set.key(3));
    let after = |set: &mut Set<'_>, start: &'static str, tabs: usize| {
        set.tab_to(start);
        (0..tabs).for_each(|_| set.press("tab"));
        set.press("enter");
    };
    set.press("cmd-shift-t");
    after(&mut set, ids::TEAM_REPLAY, 1);
    assert_eq!(set.opened(), Some(Some(checker)), "what the check found");
    set.press("escape");
    after(&mut set, ids::TEAM_REPLAY, 3);
    assert_eq!(set.tab(), PanelTab::Changes, "the file two of them changed");

    set.turn_to(PanelTab::Team);
    set.click(ids::team_member(Some(first)));
    after(&mut set, ids::TEAM_CHANGES, 1);
    assert_eq!(
        set.tab(),
        PanelTab::Changes,
        "a file on the page of an agent"
    );
}

#[gpui_kit::test]
fn a_row_tells_its_state_to_who_cannot_see_the_mark(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    set.cue(4);
    set.rest();
    let label = |set: &mut Set<'_>, at: usize| {
        let row = ids::team_member(Some(set.key(at)));
        set.label(row)
    };
    assert!(
        label(&mut set, 0).contains("Done"),
        "{}",
        label(&mut set, 0)
    );
    assert!(
        label(&mut set, 2).contains("Failed"),
        "{}",
        label(&mut set, 2)
    );
}
