use crate::stage::{NARROW, WIDE, set};
use ade_core::{Scene, WordKind, time};
use ade_ui::ids;
use ade_ui::team::TeamView;
use gpui_kit::TestAppContext;
use gpui_kit::test::TestWindowExt;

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
fn a_message_and_its_dot_on_the_bar_are_one_thing(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let id = set.shown();
    let word = set.cockpit.read_with(set.cx, |cockpit, _| {
        let picture = cockpit.state().team(id).unwrap().picture(time::now());
        let said = picture.words.iter();
        let mut said = said.filter(|word| word.kind == WordKind::Report);
        said.next().unwrap().id()
    });
    let lit = |team: &TeamView, _: &_| team.lit();
    assert_eq!(set.team.read_with(set.cx, lit), None);
    set.cx
        .update(|window, cx| window.hover(ids::team_said(word), cx));
    set.rest();
    assert_eq!(set.team.read_with(set.cx, lit), Some(word));
}
