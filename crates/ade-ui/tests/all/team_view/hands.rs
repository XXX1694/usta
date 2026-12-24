use super::stage::{NARROW, Set, WIDE, set};
use crate::support::wakeups::live_for;
use ade_core::{Scene, WordKind, time};
use ade_ui::ids;
use ade_ui::team::TeamView;
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt;
use std::time::Duration;

#[gpui_kit::test]
fn the_team_is_walked_without_a_mouse(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let form = set.key(1);
    set.press("cmd-shift-t");
    set.press("down");
    set.press("down");
    set.press("enter");
    assert_eq!(set.opened(), Some(Some(form)));
    set.press("left");
    set.press("home");
    set.press("enter");
    assert_eq!(set.opened(), Some(None), "the main agent is the first row");
}

#[gpui_kit::test]
fn what_is_done_folds_in_a_low_window_and_opens_without_a_mouse(cx: &mut TestAppContext) {
    let mut set = set(Scene::TeamCrowd, NARROW, cx);
    let done = set.key(0);
    assert!(!set.sees(ids::team_member(Some(done))));
    assert!(set.sees_words("2 done"));
    set.press("cmd-shift-t");
    set.press("home");
    set.press("down");
    set.press("enter");
    assert!(set.sees(ids::team_member(Some(done))));
}

#[gpui_kit::test]
fn the_last_message_opens_into_all_of_them_and_back(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    assert!(!set.sees(ids::TEAM_FEED), "one line is enough");
    set.click(ids::TEAM_LAST);
    assert!(set.sees(ids::TEAM_FEED));
    assert!(set.sees(ids::TEAM_FILTER));
    set.press("cmd-shift-t");
    set.press("end");
    set.press("enter");
    assert!(!set.sees(ids::TEAM_FEED));
}

#[gpui_kit::test]
fn the_frame_of_the_keyboard_comes_only_with_a_key_that_walks(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let walks = |team: &TeamView, _: &_| team.is_walked();
    set.press("cmd-shift-t");
    assert!(!set.team.read_with(set.cx, walks), "it was only opened");
    set.press("down");
    assert!(set.team.read_with(set.cx, walks));
    set.click(ids::TEAM_LAST);
    assert!(!set.team.read_with(set.cx, walks), "the mouse took over");
}

#[gpui_kit::test]
fn a_message_under_the_pointer_lights_who_wrote_it_and_who_got_it(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let id = set.shown();
    let word = set.cockpit.read_with(set.cx, |cockpit, _| {
        let picture = cockpit.state().team(id).unwrap().picture(time::now());
        let said = picture.words.iter();
        let mut said = said.filter(|word| word.kind == WordKind::Message);
        said.next().unwrap().id()
    });
    let lit = |team: &TeamView, _: &_| team.lit();
    assert_eq!(set.team.read_with(set.cx, lit), None);
    set.cx.update(|window, cx| window.hover(ids::TEAM_LAST, cx));
    set.rest();
    assert_eq!(set.team.read_with(set.cx, lit), Some(word));
}

fn no_plate_lies_over_the_card(set: &mut Set<'_>) {
    set.cue(2);
    set.rest();
    let card = ids::permission_card(set.question());
    for at in 0..4 {
        let row = ids::team_member(Some(set.key(at)));
        set.hover(row);
        live_for(Duration::from_millis(700), set.cx);
        let is_apart = set.cx.update(|window, _| {
            let plate = window.find(ids::TEAM_PLATE).bounds();
            let card = window.find(card.clone()).bounds();
            let is_whole = plate.bottom() <= window.viewport_size().height;
            is_whole && !plate.intersects(&card)
        });
        assert!(is_apart, "agent {at}");
    }
}

#[gpui_kit::test]
fn what_an_agent_does_never_covers_the_card_that_waits(cx: &mut TestAppContext) {
    no_plate_lies_over_the_card(&mut set(Scene::Team, WIDE, cx));
}

#[gpui_kit::test]
fn nor_does_it_in_a_small_window(cx: &mut TestAppContext) {
    no_plate_lies_over_the_card(&mut set(Scene::Team, NARROW, cx));
}

#[gpui_kit::test]
fn what_an_agent_does_is_told_beside_its_row_and_only_after_a_rest(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let (first, second) = (set.key(0), set.key(1));
    set.hover(ids::team_member(Some(first)));
    live_for(Duration::from_millis(400), set.cx);
    assert!(!set.sees(ids::TEAM_PLATE), "the pointer may only pass by");
    live_for(Duration::from_millis(200), set.cx);
    assert!(set.sees(ids::TEAM_PLATE));
    assert_eq!(set.label(ids::team_spent(Some(first))), "1m 24s");
    set.hover(ids::team_member(Some(second)));
    assert!(
        set.sees(ids::team_spent(Some(second))),
        "the next one does not wait"
    );
    let (plate, row) = set.cx.update(|window, _| {
        let plate = window.find(ids::TEAM_PLATE).bounds();
        (plate, window.find(ids::team_member(Some(second))).bounds())
    });
    assert!(plate.right() <= row.left(), "it covers no other row");
    set.click(ids::team_member(Some(second)));
    assert!(!set.sees(ids::TEAM_PLATE), "a click opens the page instead");
}
