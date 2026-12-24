use super::stage::{BEATS, Set, WIDE, set};
use crate::support::frame;
use crate::support::wakeups::{let_the_toolkit_rest, live_for, watch};
use ade_core::{Scene, SessionId};
use ade_ui::team::{TeamView, View};
use ade_ui::{ids, prefs};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Pixels, TestAppContext, px};
use std::time::Duration;

fn view(set: &mut Set<'_>) -> View {
    let view = |team: &TeamView, _: &_| team.view();
    set.team.read_with(set.cx, view)
}

fn turn(set: &mut Set<'_>, view: View) {
    set.team.update(set.cx, |team, cx| team.turn_to(view, cx));
    frame(set.cx);
}

fn list_height(set: &mut Set<'_>) -> Pixels {
    let last = ids::team_member(Some(set.key(3)));
    let first = ids::team_member(None);
    set.cx.update(|window, _| {
        let (first, last) = (window.find(first).bounds(), window.find(last).bounds());
        last.bottom() - first.top()
    })
}

#[gpui_kit::test]
fn the_other_view_is_reached_with_the_keyboard_and_shows_the_same_agents(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    assert_eq!(
        view(&mut set),
        View::Tree,
        "the tree is what one sees first"
    );
    set.press("cmd-shift-t");
    let before = (0..4).map(|at| set.key(at)).collect::<Vec<_>>();
    assert!(set.sees(ids::team_clock(Some(before[1]))), "it works");
    assert!(!set.sees(ids::team_clock(Some(before[0]))), "it is done");
    turn(&mut set, View::Time);
    set.rest();
    for key in before {
        assert!(set.sees(ids::team_member(Some(key))));
        assert!(!set.sees(ids::team_clock(Some(key))), "the bar tells it");
    }
    set.press("cmd-shift-t");
    set.press("home");
    set.press("down");
    set.press("enter");
    let first = set.key(0);
    assert_eq!(set.opened(), Some(Some(first)), "rows are walked in both");
}

#[gpui_kit::test]
fn the_choice_stays_with_its_session(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    turn(&mut set, View::Time);
    let own = set.shown();
    let other = set.cockpit.read_with(set.cx, |cockpit, _| {
        let sessions = cockpit.state().sessions();
        let mut others = sessions.iter().map(|session| session.id);
        others.find(|id| *id != own).unwrap()
    });
    let open = |id: SessionId, set: &mut Set<'_>| {
        set.cockpit
            .update(set.cx, |cockpit, cx| cockpit.open_session(id, cx));
        set.rest();
    };
    open(other, &mut set);
    assert_eq!(view(&mut set), View::Tree);
    open(own, &mut set);
    assert_eq!(view(&mut set), View::Time);
}

#[gpui_kit::test]
fn a_replay_goes_to_the_bars_and_back_to_where_one_was(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    for from in [View::Tree, View::Time] {
        turn(&mut set, from);
        set.rest();
        set.click(ids::TEAM_REPLAY);
        assert_eq!(view(&mut set), View::Time);
        assert!(!set.sees(ids::TEAM_VIEW), "a replay has only the bars");
        set.click(ids::TEAM_FILM_CLOSE);
        assert_eq!(view(&mut set), from);
    }
}

#[gpui_kit::test]
fn a_question_opens_its_line_softly_and_keeps_it_among_the_bars(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let calm = list_height(&mut set);
    set.cue(2);
    let just_come = list_height(&mut set);
    assert!(just_come < calm + px(12.), "it opens: {just_come:?}");
    set.rest();
    let asked = list_height(&mut set);
    assert!(
        asked > calm + px(20.),
        "{asked:?} is not more than {calm:?}"
    );
    turn(&mut set, View::Time);
    set.rest();
    assert_eq!(
        list_height(&mut set),
        asked,
        "what it wants stands there too"
    );
}

#[gpui_kit::test]
fn who_waits_for_the_person_is_marked_once_and_before_its_name_in_its_bar(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    set.cue(2);
    set.rest();
    let asks = ids::team_asks(Some(set.key(1)));
    let place = |set: &mut Set<'_>| {
        let row = ids::team_member(None);
        set.cx.update(|window, _| {
            let dot = window.find(asks.clone()).bounds();
            (dot.center().x - window.find(row).bounds().left()) / px(1.)
        })
    };
    let at_the_edge = place(&mut set);
    turn(&mut set, View::Time);
    set.rest();
    let in_the_bar = place(&mut set);
    assert!(
        at_the_edge > in_the_bar + 200.,
        "it goes from the edge at {at_the_edge} to its name at {in_the_bar}"
    );
    for other in [0, 2, 3] {
        let other = ids::team_asks(Some(set.key(other)));
        assert!(!set.sees(other));
    }
}

#[gpui_kit::test]
fn a_turn_of_the_view_ends_and_then_nothing_moves(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let left = set.cues_left();
    set.cue(left);
    set.rest();
    turn(&mut set, View::Time);
    live_for(Duration::from_millis(600), set.cx);
    let (count, _watching) = set.wakeups();
    live_for(Duration::from_secs(3), set.cx);
    assert_eq!(count.get(), 0, "all is done, so no time runs");
}

#[gpui_kit::test]
fn bars_that_grow_ask_for_no_more_frames_than_the_chat_beside_them(cx: &mut TestAppContext) {
    let mut set = set(Scene::TeamCrowd, WIDE, cx);
    turn(&mut set, View::Time);
    set.rest();
    let_the_toolkit_rest(set.cx);
    let woke = watch(&set.shell, set.cx);
    live_for(Duration::from_secs(2), set.cx);
    assert!(woke.frames() <= 2 * BEATS + 2, "{} frames", woke.frames());
}

#[gpui_kit::test]
fn with_reduced_motion_the_other_view_is_there_at_once(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    set.cue(2);
    set.rest();
    set.cx
        .update(|_, cx| prefs::change(cx, |prefs| prefs.reduce_motion = Some(true)));
    turn(&mut set, View::Time);
    frame(set.cx);
    let at_once = list_height(&mut set);
    let works = set.key(2);
    assert!(!set.sees(ids::team_clock(Some(works))));
    live_for(Duration::from_secs(2), set.cx);
    let (count, _watching) = set.wakeups();
    live_for(Duration::from_secs(3), set.cx);
    assert_eq!(count.get(), 0);
    assert_eq!(list_height(&mut set), at_once);
}
