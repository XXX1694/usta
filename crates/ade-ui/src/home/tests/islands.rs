use ade_core::AgentStatus;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, px, size as sized};

use super::{Desk, RESTED, desk, told, two_who_wait};
use crate::cockpit::CenterView;
use crate::ids;
use crate::tokens::home;

#[gpui_kit::test]
fn who_does_not_ask_is_one_island_and_what_waits_stands_first(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let works = desk.session("Write the test", AgentStatus::Working);
    let ready = desk.session("Rename it", AgentStatus::ReadyForReview);
    let waits = desk.session("Choose a port", AgentStatus::NeedsYou);
    desk.hears(vec![told(&works), told(&ready), told(&waits)]);
    let places = |desk: &mut Desk<'_>| {
        [waits.id, works.id, ready.id].map(|id| {
            let row = ids::session_menu("home", id);
            desk.cx.update(|window, _| window.find(row).bounds())
        })
    };
    assert!(places(&mut desk).is_sorted_by(|one, next| one.right() <= next.left()));
    let height = |desk: &mut Desk<'_>| {
        let line = ids::home_card(works.id);
        desk.cx
            .update(|window, _| window.find(line).bounds().size.height)
    };
    assert_eq!(height(&mut desk), home::ISLAND);
    desk.cx.simulate_resize(sized(px(880.), px(640.)));
    desk.pass(1);
    assert_eq!(
        height(&mut desk),
        home::ISLAND,
        "an island keeps its height"
    );
    let [_, at_work, done] = places(&mut desk);
    assert!(at_work.bottom() <= done.top(), "ready goes under working");
    desk.click(ids::home_card(works.id));
    desk.shell.read_with(desk.cx, |shell, cx| {
        assert_eq!(shell.cockpit().read(cx).shown_session(), Some(works.id));
    });
}

#[gpui_kit::test]
fn the_open_question_leads_to_its_chat(cx: &mut TestAppContext) {
    let (mut desk, port, _) = two_who_wait(cx);
    desk.pass(RESTED);
    desk.click(ids::HOME_ASK_CHAT);
    desk.shell.read_with(desk.cx, |shell, cx| {
        let view = shell.cockpit().read(cx);
        assert_eq!(view.view(), CenterView::Session);
        assert_eq!(view.shown_session(), Some(port.id));
    });
}
