use super::stage::{NARROW, Set, WIDE, set};
use crate::support::next_reply;
use ade_core::{PermissionDecision, Scene, UserReply};
use ade_ui::cockpit::PanelTab;
use ade_ui::ids;
use gpui_kit::TestAppContext;

#[gpui_kit::test]
fn allow_by_the_keyboard_allows_and_opens_nothing(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, NARROW, cx);
    set.cue(2);
    set.rest();
    let card = set.question();
    set.leave_the_end();
    set.press("cmd-shift-t");
    let mut heard = set.bus.subscribe();
    set.tab_to(ids::team_ask(card, "allow"));
    set.press("enter");
    let UserReply::Permission { decision, .. } = next_reply(&mut heard) else {
        panic!("not an answer to a permission");
    };
    assert_eq!(decision, PermissionDecision::AllowOnce);
    assert_eq!(set.opened(), None);
}

#[gpui_kit::test]
fn everything_one_can_click_is_reached_by_tab(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let left = set.cues_left();
    set.cue(left);
    set.rest();
    let first = set.key(0);
    let after = |set: &mut Set<'_>, start: &'static str, tabs: usize| {
        set.tab_to(start);
        (0..tabs).for_each(|_| set.press("tab"));
        set.press("enter");
    };
    set.press("cmd-shift-t");
    after(&mut set, ids::TEAM_WHOLE, 1);
    assert_eq!(set.opened(), Some(None), "the result leads to who told it");
    set.press("escape");
    after(&mut set, ids::TEAM_WHOLE, 3);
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
