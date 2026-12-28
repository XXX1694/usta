use ade_core::AgentStatus;
use ade_ui::ServicesView;
use gpui_kit::{AppContext as _, TestAppContext, VisualTestContext};

use crate::services_acts::{nothing, yard};
use crate::support::frame;

#[gpui_kit::test]
fn a_pinned_panel_asks_about_everybody_but_its_own_session(cx: &mut TestAppContext) {
    let others = [("Trip export", AgentStatus::Working)];
    let (yard, cx) = yard(cx, nothing, &others);
    let named = |cx: &mut VisualTestContext| {
        yard.cockpit
            .read_with(cx, |cockpit, _| cockpit.who_shares_services(yard.project))
    };
    assert_eq!(named(cx), ["Trip export"]);
    yard.cockpit.update(cx, |cockpit, cx| {
        let here = cockpit.selected();
        let sessions = cockpit.state().sessions().iter();
        let mut other = sessions.filter(|session| Some(session.id) != here);
        let other = other.next().map(|session| session.id).unwrap();
        cockpit.panel_stands_apart(true, cx);
        cockpit.keep_the_panel_with(here, cx);
        cockpit.open_session(other, cx);
    });
    assert_eq!(
        named(cx),
        ["Trip export"],
        "the panel is still of the first"
    );
}

#[gpui_kit::test]
fn only_the_panel_that_is_seen_asks_docker(cx: &mut TestAppContext) {
    let (yard, cx) = yard(cx, nothing, &[]);
    let watches =
        |cx: &mut VisualTestContext| yard.view.read_with(cx, |view, _| view.is_watching());
    assert!(watches(cx));
    for (is_apart, is_asked) in [(true, false), (false, true)] {
        yard.cockpit
            .update(cx, |cockpit, cx| cockpit.panel_stands_apart(is_apart, cx));
        frame(cx);
        assert_eq!(watches(cx), is_asked);
    }
}

#[gpui_kit::test]
fn the_window_of_the_panel_knows_its_services_at_once(cx: &mut TestAppContext) {
    let (yard, cx) = yard(cx, nothing, &[]);
    yard.cockpit
        .update(cx, |cockpit, cx| cockpit.panel_stands_apart(true, cx));
    frame(cx);
    let chat = yard.view.read_with(cx, |view, _| view.session().clone());
    let new = cx.update(|_, cx| {
        let new = cx.new(|cx| ServicesView::new(yard.cockpit.clone(), chat, cx));
        new.update(cx, |new, cx| new.stands_apart(cx));
        new
    });
    assert!(new.read_with(cx, |new, _| new.is_watching()));
}
