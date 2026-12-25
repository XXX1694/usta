use super::stage::{BEATS, NARROW, WIDE, set};
use crate::support::next_reply;
use crate::support::wakeups::live_for;
use ade_core::{PermissionDecision, Scene, Standing, UserReply};
use ade_ui::cockpit::PanelTab;
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, px, size};
use std::time::Duration;

#[gpui_kit::test]
fn a_question_the_chat_shows_is_only_pointed_to(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    set.cue(2);
    set.rest();
    let card = set.question();
    assert!(set.sees(ids::permission_card(card)));
    assert!(!set.sees(ids::team_ask(card, "card")), "one Allow, not two");
    let form = set.key(1);
    set.click(ids::team_member(Some(form)));
    assert_eq!(set.opened(), None, "the row leads to the card, not away");
    let allow = ids::permission_action(card, "allow");
    let led = set.cx.update(|window, _| window.find(allow).focused());
    let card_has_it = set.cx.update(|window, cx| window.focused(cx).is_some());
    assert!(
        led == Some(true) || card_has_it,
        "the keyboard is in the card"
    );
    let (count, _watching) = set.wakeups();
    live_for(Duration::from_secs(3), set.cx);
    assert!(count.get() <= 3 * BEATS + 5, "{} in 3 s", count.get());
}

#[gpui_kit::test]
fn a_question_out_of_sight_is_asked_beside_until_it_is_back(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, NARROW, cx);
    set.cue(2);
    set.rest();
    let card = set.question();
    set.leave_the_end();
    assert!(set.sees(ids::team_ask(card, "card")));
    let form = ids::team_member(Some(set.key(1)));
    let request = "flutter pub add image_cropper";
    assert!(!set.label(form.clone()).contains(request), "once is enough");
    set.click(ids::team_ask(card, "chat"));
    assert!(
        !set.sees(ids::team_ask(card, "card")),
        "it is in sight again"
    );
    assert!(set.label(form).contains(request));
}

#[gpui_kit::test]
fn a_permission_is_answered_from_the_team(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, NARROW, cx);
    set.cue(2);
    assert_eq!(set.standing(1), Standing::AsksYou);
    let card = set.question();
    set.leave_the_chat_unrested();
    let mut heard = set.bus.subscribe();
    let allow = ids::team_ask(card, "allow");
    set.cx.update(|window, cx| window.click(allow.clone(), cx));
    set.cx.run_until_parked();
    assert!(heard.try_recv().is_none(), "it had only just come");

    set.rest();
    set.click(allow);
    let UserReply::Permission { decision, .. } = next_reply(&mut heard) else {
        panic!("not an answer to a permission");
    };
    assert_eq!(decision, PermissionDecision::AllowOnce);
}

#[gpui_kit::test]
fn the_tab_goes_on_counting_who_works_while_one_asks(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    assert_eq!(set.at_work(), 3);
    set.cue(2);
    set.rest();
    assert_eq!(set.at_work(), 2);
}

#[gpui_kit::test]
fn a_card_that_comes_back_stands_still_again_before_it_is_answered(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, NARROW, cx);
    set.cue(2);
    set.rest();
    let card = set.question();
    let allow = ids::team_ask(card, "allow");
    set.leave_the_end();
    assert!(set.sees(allow.clone()));
    let mut heard = set.bus.subscribe();

    set.click(ids::team_ask(card, "chat"));
    assert!(!set.sees(allow.clone()), "the chat shows it");
    set.leave_the_chat_unrested();
    set.cx.update(|window, cx| window.click(allow.clone(), cx));
    set.cx.run_until_parked();
    assert!(heard.try_recv().is_none(), "it came under the pointer");

    set.rest();
    set.turn_to(PanelTab::Changes);
    assert!(!set.sees(allow.clone()));
    set.turn_to(PanelTab::Team);
    set.cx.update(|window, cx| window.click(allow.clone(), cx));
    set.cx.run_until_parked();
    assert!(heard.try_recv().is_none(), "the tab was only just opened");

    set.rest();
    set.click(allow);
    let UserReply::Permission { decision, .. } = next_reply(&mut heard) else {
        panic!("not an answer to a permission");
    };
    assert_eq!(decision, PermissionDecision::AllowOnce);
}

#[gpui_kit::test]
fn what_is_not_shown_whole_or_cannot_be_undone_is_not_allowed_beside(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, NARROW, cx);
    set.cue(2);
    let card = set.question();
    set.leave_the_end();
    let long = format!(
        "echo {} && rm -rf ~/Documents",
        "a word or two ".repeat(120)
    );
    for (command, whole) in [
        ("flutter pub add image_picker", true),
        (long.as_str(), false),
        ("git push origin main", true),
        ("rm -rf old", false),
        ("git push --force origin main", false),
        ("rm -rf \"$(pwd)/build\"", false),
        ("git push --force origin `git branch --show-current`", false),
        ("psql shop <<EOF\nDROP TABLE orders;\nEOF", false),
    ] {
        set.asks_for(card, command);
        set.rest();
        assert_eq!(set.sees(ids::team_ask(card, "allow")), whole, "{command}");
        assert_eq!(set.sees(ids::team_ask(card, "deny")), whole);
        assert!(set.sees(ids::team_ask(card, "chat")));
    }
}

#[gpui_kit::test]
fn a_column_made_narrower_on_a_page_takes_allow_away(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let (narrow, wide) = (px(320.), px(560.));
    set.cue(2);
    let card = set.question();
    let allow = ids::team_ask(card, "allow");
    set.leave_the_end();
    let command = format!("echo {} && make", "a word or two ".repeat(20));
    set.asks_for(card, &command);
    set.widens_to(narrow);
    assert!(!set.sees(allow.clone()), "its end is cut in the list");
    set.widens_to(wide);
    assert!(set.sees(allow.clone()), "the whole command is there");

    let another = set.key(0);
    set.click(ids::team_member(Some(another)));
    assert_eq!(set.opened(), Some(Some(another)));
    assert!(set.sees(allow.clone()), "and on a page");
    set.widens_to(narrow);
    assert!(set.sees(ids::team_ask(card, "chat")));
    assert!(!set.sees(allow.clone()), "its end is cut on a page too");

    set.widens_to(wide);
    let mut heard = set.bus.subscribe();
    set.narrows_unrested(narrow);
    if set.sees(allow.clone()) {
        set.cx.update(|window, cx| window.click(allow, cx));
        set.cx.run_until_parked();
    }
    assert!(heard.try_recv().is_none(), "not in the very same frame");
}

#[gpui_kit::test]
fn a_request_brings_the_chat_back_from_behind_a_replay(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, WIDE, cx);
    let is_dim = |set: &mut super::stage::Set<'_>| {
        set.cockpit
            .read_with(set.cx, |cockpit, _| cockpit.has_stepped_back())
    };
    set.click(ids::TEAM_REPLAY);
    assert!(is_dim(&mut set));
    set.cue(2);
    set.rest();
    assert!(!is_dim(&mut set), "somebody waits for an answer");
}

#[gpui_kit::test]
fn of_several_requests_one_card_stands_beside_and_none_out_of_sight(cx: &mut TestAppContext) {
    let mut set = set(Scene::Team, NARROW, cx);
    set.cue(2);
    let first = set.question();
    let others = [
        set.somebody_else_asks(first, 0),
        set.somebody_else_asks(first, 2),
    ];
    set.leave_the_end();
    set.rest();
    assert!(set.sees(ids::team_ask(first, "allow")));
    for other in others {
        assert!(!set.sees(ids::team_ask(other, "card")), "one at a time");
        assert!(!set.sees(ids::team_ask(other, "allow")));
    }
    let allow = ids::team_ask(first, "allow");
    let lowest = set
        .cx
        .update(|window, _| window.find(allow.clone()).bounds().bottom());
    assert!(lowest <= px(NARROW.1), "{lowest:?}");

    set.cx.simulate_resize(size(px(NARROW.0), px(150.)));
    set.rest();
    if set.sees(allow.clone()) {
        let mut heard = set.bus.subscribe();
        set.tab_to(allow);
        set.press("enter");
        assert!(heard.try_recv().is_none(), "the command is out of sight");
    }
}
