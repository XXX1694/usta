use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent};
use ade_ui::ids;
use ade_words as say;
use gpui_kit::base::test_support::texts;
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{ElementId, TestAppContext};

use crate::bar::plan;
use crate::strip::{Desk, desk};
use crate::support::wakeups::{UNTIL_IT_STANDS, pass};
use crate::support::{feed, frame, open_session, project, session};

const UNTIL_A_TOOLTIP_SHOWS: Duration = Duration::from_secs(2);

fn hints(desk: &mut Desk) -> Vec<String> {
    frame(desk.cx);
    let popup = ElementId::from("tooltip-popup");
    desk.cx.update(|window, _| {
        let said = texts(window).into_iter();
        let said = said.filter(|text| text.path().contains(&popup));
        said.map(|text| text.text().to_owned()).collect()
    })
}

fn rests_on(desk: &mut Desk, id: &'static str) {
    desk.cx.update(|window, cx| window.hover(id, cx));
    frame(desk.cx);
}

fn waits(desk: &mut Desk) {
    desk.cx.executor().advance_clock(UNTIL_A_TOOLTIP_SHOWS);
    desk.cx.run_until_parked();
}

#[gpui_kit::test]
fn a_door_of_the_strip_says_its_name_to_a_resting_pointer(cx: &mut TestAppContext) {
    let mut desk = desk(2, cx);
    rests_on(&mut desk, ids::STRIP_SEARCH);
    waits(&mut desk);
    assert_eq!(hints(&mut desk), [say::sidebar::search()]);
}

#[gpui_kit::test]
fn the_doors_home_and_to_the_limits_say_where_they_lead(cx: &mut TestAppContext) {
    let mut desk = desk(2, cx);
    let mut limited = session(&project("harbor"), "Limits", AgentStatus::Working);
    limited.plan = Some(plan(41));
    feed(
        &desk.shell,
        desk.cx,
        vec![BusEvent::Session(Arc::new(limited.clone()))],
    );
    open_session(&desk.shell, desk.cx, limited.id);
    pass(UNTIL_IT_STANDS, desk.cx);
    for (door, told) in [
        (ids::STRIP_HOME, say::commands::home()),
        (ids::STRIP_LIMITS, say::usage::usage()),
    ] {
        rests_on(&mut desk, door);
        waits(&mut desk);
        assert_eq!(hints(&mut desk), [told], "{door}");
    }
}

#[gpui_kit::test]
fn a_door_says_nothing_while_what_it_opens_is_open(cx: &mut TestAppContext) {
    let mut desk = desk(2, cx);
    rests_on(&mut desk, ids::STRIP_PROJECTS);
    desk.cockpit
        .update(desk.cx, |cockpit, cx| cockpit.toggle_projects(cx));
    pass(UNTIL_IT_STANDS, desk.cx);
    waits(&mut desk);
    assert!(hints(&mut desk).is_empty(), "the list is not covered");
}

#[gpui_kit::test]
fn no_hint_comes_over_the_palette(cx: &mut TestAppContext) {
    let mut desk = desk(2, cx);
    rests_on(&mut desk, ids::STRIP_SEARCH);
    let door = desk.of(ids::STRIP_SEARCH).center();
    desk.cx
        .update(|window, cx| window.click(ids::STRIP_SEARCH, cx));
    pass(UNTIL_IT_STANDS, desk.cx);
    assert!(desk.cx.update(|window, cx| window.has_active_dialog(cx)));
    desk.cx.simulate_mouse_move(door, None, Default::default());
    waits(&mut desk);
    assert!(hints(&mut desk).is_empty(), "{door:?}");
}
