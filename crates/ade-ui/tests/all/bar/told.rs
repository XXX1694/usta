use std::sync::Arc;
use std::time::Duration;

use ade_core::{AgentStatus, BusEvent};
use ade_ui::cockpit::PanelTab;
use ade_ui::ids;
use ade_words::{Tongue, here};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{TestAppContext, px, size};

use super::{BRANCH, desk, plan};
use crate::own_process::ran_in_its_own_process;
use crate::support::wakeups::TICK;
use crate::support::{command, feed, frame};

#[gpui_kit::test]
fn the_bar_says_where_i_am_and_how_the_machine_is(cx: &mut TestAppContext) {
    if ran_in_its_own_process() {
        return;
    }
    let mut desk = desk(cx);
    assert_eq!(desk.says(ids::BAR_BRANCH), format!("{BRANCH} ↑1"));
    assert_eq!(desk.says(ids::BAR_CHANGES), "1 file +61 −9");
    assert_eq!(
        desk.says(ids::BAR_AGENTS),
        "1 session working",
        "who needs the person is said once, in the strip"
    );
    assert!(desk.shows(ids::TITLE_WAITING) && desk.shows(ids::STRIP_LIMITS));
    assert!(!desk.shows(ids::BAR_PLAN), "the strip says the limits");
    desk.cx.simulate_resize(size(px(980.), px(900.)));
    desk.rests();
    assert!(!desk.shows(ids::STRIP_LIMITS));
    assert_eq!(
        desk.says(ids::BAR_PLAN),
        "Limit: 5h 41% · week 12%",
        "where the strip has no room for them the bar says them"
    );
    desk.cx.simulate_resize(size(px(1440.), px(900.)));
    desk.rests();
    assert_eq!(desk.says(ids::BAR_VERSION), env!("CARGO_PKG_VERSION"));
    let branch = desk.spoken(ids::BAR_BRANCH);
    assert_eq!(branch, format!("Branch {BRANCH}, 1 commit not pushed"));
    let (bar, window) = desk.cx.update(|window, _| {
        let bar = window.find(ids::BAR).bounds();
        (bar, window.viewport_size())
    });
    assert_eq!((bar.size.height, bar.size.width), (px(24.), window.width));
    assert_eq!(bar.bottom(), window.height);

    let _in_russian = here(Tongue::Russian);
    desk.cockpit.update(desk.cx, |_, cx| cx.notify());
    desk.rests();
    assert_eq!(desk.says(ids::BAR_AGENTS), "1 сессия работает");
    assert_eq!(
        desk.spoken(ids::BAR_CHANGES),
        "Правки, 1 файл, добавлено 61, удалено 9"
    );
}

#[gpui_kit::test]
fn the_bar_is_drawn_only_when_its_own_fact_changes(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    let steps = desk.drawn_after(|desk| {
        for line in ["flutter analyze", "flutter test", "dart fix"] {
            let step = command(&desk.chat, line);
            feed(&desk.shell, desk.cx, vec![BusEvent::Trace(Arc::new(step))]);
        }
    });
    assert_eq!(steps, 0, "what the agent does is not a fact of the bar");
    let panel = desk.drawn_after(|desk| {
        desk.cockpit
            .update(desk.cx, |cockpit, cx| cockpit.toggle_panel(cx));
    });
    assert_eq!(panel, 0);
    assert!(desk.drawn_after(|desk| desk.edits(75)) > 0);
    let limit = desk.drawn_after(|desk| desk.turns(|chat| chat.plan = Some(plan(93))));
    assert!(limit > 0, "a limit that is nearly spent comes into the bar");
    let rested = desk.drawn_after(|desk| {
        desk.turns(|chat| chat.agent_status = AgentStatus::Idle);
    });
    assert!(rested > 0);
}

#[gpui_kit::test]
fn a_bar_at_rest_asks_for_no_frame(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.turns(|chat| chat.agent_status = AgentStatus::Idle);
    desk.rests();
    let drawn = desk.drawn_after(|desk| {
        for _ in 0..180 {
            desk.cx.executor().advance_clock(TICK);
            desk.cx.update(|window, cx| window.simulate_next_frame(cx));
            desk.cx.run_until_parked();
        }
    });
    assert_eq!(drawn, 0);
}

#[gpui_kit::test]
fn beside_the_editor_the_bar_speaks_of_the_session_whose_files_are_open(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.cx.executor().allow_parking();
    for tab in [PanelTab::Files, PanelTab::Changes, PanelTab::Chat] {
        desk.cockpit.update(desk.cx, |cockpit, cx| {
            cockpit.show_code(cx);
            cockpit.show_panel(tab, cx);
        });
        desk.rests();
        assert_eq!(
            desk.says(ids::BAR_BRANCH),
            format!("{BRANCH} ↑1"),
            "{tab:?}"
        );
    }
}

#[gpui_kit::test]
fn edits_are_counted_once_a_second(cx: &mut TestAppContext) {
    let mut desk = desk(cx);
    desk.edits(70);
    frame(desk.cx);
    desk.edits(75);
    desk.edits(80);
    frame(desk.cx);
    assert!(desk.spoken(ids::BAR_CHANGES).contains("70 added"));
    desk.cx
        .executor()
        .advance_clock(Duration::from_millis(1_050));
    desk.rests();
    assert_eq!(desk.says(ids::BAR_CHANGES), "1 file +80 −9");
}
