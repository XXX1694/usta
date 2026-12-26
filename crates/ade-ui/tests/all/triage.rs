use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, Cause, GateStatus, Project, Trouble, UserReply};
use ade_ui::cockpit::{CenterView, HomeKey};
use ade_ui::ids;
use ade_ui::triage::Kind;
use gpui_kit::TestAppContext;

use crate::support::agent::{write, written};
use crate::support::keys::{has_focus, press};
use crate::support::pointer::bounds;
use crate::support::triage::{Desk, KEY, asks, desk, question, two_questions};
use crate::support::wakeups::{let_cards_rest, pass};
use crate::support::{cockpit, next_reply, open_session, project, session};

const UNTIL_A_DEED_IS_SEEN: usize = 60;
const UNTIL_HANDS_ARE_STILL: usize = 160;

fn projects(count: usize) -> Vec<Project> {
    let named = |at: usize| project(&format!("project_{at}"));
    (0..count).map(named).collect()
}

#[gpui_kit::test]
fn ten_matters_of_five_projects_are_gone_through_without_a_mouse(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let all = projects(5);
    desk.hears(
        all.iter()
            .map(|it| BusEvent::Project(Arc::new(it.clone())))
            .collect(),
    );
    for (at, title) in ["Total", "Table", "Login"].into_iter().enumerate() {
        let waiting = desk.asking(&all[at], title);
        desk.tells(asks(&waiting, title, "npm install"));
    }
    for (at, title) in [(3, "Picker"), (4, "Colours")] {
        let waiting = desk.asking(&all[at], title);
        desk.tells(question(&waiting, title));
    }
    let mut failed = session(&all[0], "Checks", AgentStatus::GateFailed);
    failed.gate_status = GateStatus::Failed;
    desk.knows(&failed);
    let mut fell = session(&all[1], "Crash", AgentStatus::Failed);
    fell.trouble = Some(Trouble::new(Cause::Cut).cutting_short(true));
    desk.knows(&fell);
    for (at, title) in [(2, "Export"), (3, "Import"), (4, "Search")] {
        desk.knows(&session(&all[at], title, AgentStatus::ReadyForReview));
    }
    let waiting = desk.waiting();
    let kinds: Vec<Kind> = waiting.iter().map(|matter| matter.kind).collect();
    let mut in_order = kinds.clone();
    in_order.sort_unstable();
    assert_eq!((kinds.len(), &kinds), (10, &in_order));

    press(desk.cx, KEY);
    assert!(bounds(desk.cx, ids::TRIAGE).is_some());
    for place in 1..=3 {
        assert_eq!(desk.place(), Some((place, 10)));
        let here = desk.here().unwrap();
        assert_eq!(here.kind, Kind::Permission);
        let_cards_rest(desk.cx);
        desk.walks_to(here.card.unwrap(), "allow");
        press(desk.cx, "enter");
        let UserReply::Permission { session_id, .. } = next_reply(&mut desk.replies) else {
            panic!("a decision");
        };
        assert_eq!(session_id, here.session);
        desk.goes_on();
    }
    for place in 4..=5 {
        assert_eq!(desk.place(), Some((place, 10)));
        let_cards_rest(desk.cx);
        press(desk.cx, "1");
        assert!(matches!(
            next_reply(&mut desk.replies),
            UserReply::Question { .. }
        ));
        desk.goes_on();
    }
    assert_eq!(desk.here().map(|here| here.kind), Some(Kind::Fall));
    let session = desk.here().unwrap().session;
    let mended = if session == failed.id { &failed } else { &fell };
    let mut mended = mended.clone();
    mended.gate_status = GateStatus::NotRun;
    mended.agent_status = AgentStatus::Working;
    mended.trouble = None;
    desk.knows(&mended);
    pass(UNTIL_A_DEED_IS_SEEN, desk.cx);
    assert_eq!(desk.place(), Some((7, 10)));
    let put_off = desk.here().unwrap();
    assert_eq!(put_off.kind, Kind::Fall);
    press(desk.cx, KEY);
    for place in 8..=10 {
        assert_eq!(desk.place(), Some((place, 10)));
        assert_eq!(desk.here().map(|here| here.kind), Some(Kind::Changes));
        press(desk.cx, KEY);
    }
    assert_eq!(desk.place(), None);
    assert_eq!(desk.last_line().as_deref(), Some("6 decided. 4 put off."));
    assert_eq!(desk.stands_at(), (CenterView::Home, None), "where it began");
    assert!(desk.waiting().contains(&put_off), "it waits on");
    let section = cockpit(&desk.shell, desk.cx).read_with(desk.cx, |cockpit, _| {
        let session = cockpit.state().session(put_off.session).unwrap();
        cockpit.state().section_of(session)
    });
    assert_eq!(section, HomeKey::NeedsYou);
}

#[gpui_kit::test]
fn a_held_enter_answers_one_card_and_no_other(cx: &mut TestAppContext) {
    let (mut desk, _) = two_questions(cx);
    press(desk.cx, KEY);
    let_cards_rest(desk.cx);
    press(desk.cx, "down");
    desk.presses("enter", false);
    assert!(matches!(
        next_reply(&mut desk.replies),
        UserReply::Question { .. }
    ));
    for _ in 0..20 {
        pass(3, desk.cx);
        desk.presses("enter", true);
    }
    assert_eq!(desk.place(), Some((2, 3)), "it went on to the next");
    assert!(desk.replies.try_recv().is_none(), "and answered nothing");
    desk.lets_go_of("enter");
    assert!(desk.replies.try_recv().is_none(), "nor when it was let go");

    let_cards_rest(desk.cx);
    press(desk.cx, "down");
    press(desk.cx, "enter");
    next_reply(&mut desk.replies);
}

#[gpui_kit::test]
fn a_held_enter_never_presses_the_button_of_the_next_card(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let harbor = project("harbor_app");
    desk.hears(vec![BusEvent::Project(Arc::new(harbor.clone()))]);
    for name in ["first", "second"] {
        let waiting = desk.asking(&harbor, name);
        desk.tells(asks(&waiting, name, "rm -rf build"));
    }
    press(desk.cx, KEY);
    let here = desk.here().unwrap();
    let deny = |card| ids::permission_action(card, "deny");
    assert!(
        has_focus(desk.cx, deny(here.card.unwrap())),
        "what cannot be undone begins at Deny, as in the chat"
    );
    desk.presses("enter", false);
    desk.lets_go_of("enter");
    assert!(desk.replies.try_recv().is_none(), "it has not rested yet");
    let_cards_rest(desk.cx);
    press(desk.cx, "enter");
    next_reply(&mut desk.replies);
    desk.presses("enter", false);
    desk.goes_on();
    let next = desk.here().unwrap();
    assert!(has_focus(desk.cx, deny(next.card.unwrap())));
    for _ in 0..10 {
        pass(3, desk.cx);
        desk.presses("enter", true);
    }
    let_cards_rest(desk.cx);
    desk.presses("enter", true);
    desk.lets_go_of("enter");
    assert!(desk.replies.try_recv().is_none());
}

#[gpui_kit::test]
fn a_card_that_the_terminal_answered_leaves_the_count(cx: &mut TestAppContext) {
    let (mut desk, [first, second, third]) = two_questions(cx);
    press(desk.cx, KEY);
    assert_eq!(desk.place(), Some((1, 3)));
    desk.is_answered_in_the_terminal(third);
    assert_eq!(desk.place(), Some((1, 2)));
    let here = desk.here().unwrap().card.unwrap();
    let (shown, other) = match here == first.id {
        true => (first, second),
        false => (second, first),
    };
    desk.is_answered_in_the_terminal(shown);
    desk.goes_on();
    assert_eq!(desk.place(), Some((1, 1)));
    assert_eq!(desk.here().unwrap().card, Some(other.id));
}

#[gpui_kit::test]
fn what_comes_meanwhile_waits_at_the_end(cx: &mut TestAppContext) {
    let (mut desk, _) = two_questions(cx);
    press(desk.cx, KEY);
    let here = desk.here();
    let harbor = project("another_app");
    desk.hears(vec![BusEvent::Project(Arc::new(harbor.clone()))]);
    let late = desk.asking(&harbor, "late");
    let card = asks(&late, "late", "npm install");
    desk.tells(card.clone());
    assert_eq!((desk.place(), desk.here()), (Some((1, 4)), here));
    for _ in 0..3 {
        press(desk.cx, KEY);
    }
    assert_eq!(desk.here().unwrap().card, Some(card.id));
}

#[gpui_kit::test]
fn who_writes_is_not_led_away_and_answers_nothing_with_the_next_words(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let harbor = project("harbor_app");
    desk.hears(vec![BusEvent::Project(Arc::new(harbor.clone()))]);
    let [first, second] = ["Checks", "Types"].map(|title| {
        let mut fell = session(&harbor, title, AgentStatus::GateFailed);
        fell.gate_status = GateStatus::Failed;
        desk.knows(&fell);
        fell
    });
    press(desk.cx, KEY);
    let here = desk.here().unwrap().session;
    let mut goes_on = if here == first.id { first } else { second };
    write(desk.cx, "and one more thing", "");
    goes_on.gate_status = GateStatus::NotRun;
    goes_on.agent_status = AgentStatus::Working;
    desk.knows(&goes_on);
    pass(UNTIL_A_DEED_IS_SEEN + UNTIL_HANDS_ARE_STILL, desk.cx);
    assert_eq!(desk.here().unwrap().session, here, "the words still stand");

    press(desk.cx, "cmd-a");
    press(desk.cx, "backspace");
    pass(UNTIL_A_DEED_IS_SEEN, desk.cx);
    assert_eq!(desk.here().unwrap().session, here, "a key was just pressed");
    pass(UNTIL_HANDS_ARE_STILL, desk.cx);
    assert_ne!(desk.here().unwrap().session, here);
    assert_eq!(desk.place(), Some((2, 2)));
}

#[gpui_kit::test]
fn a_digit_typed_on_does_not_answer_the_question_that_just_came(cx: &mut TestAppContext) {
    let (mut desk, _) = two_questions(cx);
    press(desk.cx, KEY);
    let_cards_rest(desk.cx);
    desk.presses("1", false);
    assert!(matches!(
        next_reply(&mut desk.replies),
        UserReply::Question { .. }
    ));
    for _ in 0..3 {
        desk.presses("1", true);
    }
    assert_eq!(written(&desk.shell, desk.cx), "", "it is no word either");
    desk.goes_on();
    assert_eq!(desk.place(), Some((2, 3)));
    for _ in 0..3 {
        desk.presses("1", true);
    }
    desk.presses("space", false);
    pass(UNTIL_A_DEED_IS_SEEN, desk.cx);
    assert_eq!(desk.place(), Some((2, 3)), "only the first one is answered");
}

#[gpui_kit::test]
fn escape_ends_it_where_one_stands_and_so_does_going_elsewhere(cx: &mut TestAppContext) {
    let (mut desk, cards) = two_questions(cx);
    press(desk.cx, KEY);
    let stood = desk.stands_at();
    press(desk.cx, "escape");
    assert_eq!((desk.place(), desk.stands_at()), (None, stood));
    assert_eq!(desk.last_line(), None);

    press(desk.cx, KEY);
    assert!(desk.place().is_some());
    let here = desk.here().unwrap().session;
    let other = cards.iter().find(|card| card.session_id != here).unwrap();
    open_session(&desk.shell, desk.cx, other.session_id);
    assert_eq!(desk.place(), None);
    assert_eq!(desk.waiting().len(), 3, "all of them wait on");
}

#[gpui_kit::test]
fn one_alone_is_opened_without_a_strip_and_nobody_says_so(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    press(desk.cx, KEY);
    assert_eq!(desk.last_line().as_deref(), Some("Nothing needs you."));
    let harbor = project("harbor_app");
    desk.hears(vec![BusEvent::Project(Arc::new(harbor.clone()))]);
    let waiting = desk.asking(&harbor, "alone");
    desk.tells(question(&waiting, "alone"));
    press(desk.cx, KEY);
    assert_eq!(desk.stands_at(), (CenterView::Session, Some(waiting.id)));
    assert_eq!(desk.place(), None);
    assert!(bounds(desk.cx, ids::TRIAGE).is_none());
}

#[gpui_kit::test]
fn the_panel_comes_for_the_changes_and_goes_with_them(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let harbor = project("harbor_app");
    desk.hears(vec![BusEvent::Project(Arc::new(harbor.clone()))]);
    let waiting = desk.asking(&harbor, "asks");
    desk.tells(question(&waiting, "asks"));
    desk.knows(&session(&harbor, "ready", AgentStatus::ReadyForReview));
    let view = cockpit(&desk.shell, desk.cx);
    view.update(desk.cx, |cockpit, cx| {
        if !cockpit.panel_collapsed() {
            cockpit.toggle_panel(cx);
        }
    });
    open_session(&desk.shell, desk.cx, waiting.id);
    if !view.read_with(desk.cx, |cockpit, _| cockpit.panel_collapsed()) {
        view.update(desk.cx, |cockpit, cx| cockpit.toggle_panel(cx));
    }
    press(desk.cx, KEY);
    let is_shut = |desk: &mut Desk<'_>| {
        cockpit(&desk.shell, desk.cx).read_with(desk.cx, |cockpit, _| cockpit.panel_collapsed())
    };
    assert!(is_shut(&mut desk));
    press(desk.cx, KEY);
    assert_eq!(desk.here().unwrap().kind, Kind::Changes);
    assert!(!is_shut(&mut desk));
    press(desk.cx, KEY);
    assert_eq!(desk.place(), None);
    assert!(is_shut(&mut desk), "as it was before");
    assert_eq!(desk.stands_at().1, Some(waiting.id));
}
