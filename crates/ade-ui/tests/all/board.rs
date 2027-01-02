use crate::support::agent::written;
use crate::support::board::{
    WHY, click, failed, going, label, over, passed, says, sees, show, steps, tell, waits,
};
use crate::support::keys::{bind, has_focus, press};
use crate::support::pointer::bounds;
use crate::support::{self, cockpit, feed, frame, open, open_session, world};
use ade_core::BusEvent;
use ade_ui::board::Place;
use ade_ui::cockpit::CenterView;
use ade_ui::{Shell, ids};
use gpui_kit::base::test_support::{registered_paths, snapshots};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{Entity, Role, ScrollDelta, TestAppContext, VisualTestContext, point, px, size};
use std::sync::Arc;

fn nameless(cx: &mut VisualTestContext) -> Vec<String> {
    cx.update(|window, _| {
        snapshots(window)
            .into_iter()
            .filter(|found| found.role() == Some(Role::Button))
            .filter(|found| found.label().is_none_or(|label| label.trim().is_empty()))
            .filter_map(|found| found.path().last().map(|id| format!("{id:?}")))
            .collect()
    })
}

fn walk_to(cx: &mut VisualTestContext, id: gpui_kit::ElementId) {
    for _ in 0..60 {
        if has_focus(cx, id.clone()) {
            return;
        }
        press(cx, "tab");
    }
    panic!("the keyboard does not reach {id:?}");
}

#[gpui_kit::test]
fn a_going_run_says_who_is_where_and_who_waits(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    show(&shell, going(None), cx);
    assert!(says(cx, "Buy a ticket, 1\u{a0}of\u{a0}4\u{a0}lanes passed"));
    assert!(says(cx, "1 runs, 1 waits"));
    let lane = |cx: &mut VisualTestContext, at| label(cx, ids::board_lane(at)).unwrap();
    assert_eq!(lane(cx, 0), "Web page: Passed in 5 s");
    assert_eq!(lane(cx, 1), "Pixel 9 Pro, dark: Failed at step 3");
    assert_eq!(lane(cx, 2), "iPhone 17 Pro: Check: One can pay");
    assert_eq!(
        lane(cx, 3),
        "iPhone 17 Pro, dark: Its device runs another lane"
    );
    assert!(sees(cx, ids::BOARD_STOP));
    assert!(sees(cx, ids::board_lane_tool(2, "stop")));
    assert!(!sees(cx, ids::board_lane_tool(0, "stop")), "it is over");
    assert!(!sees(cx, ids::BOARD_GIVE), "nothing to give yet");
    assert_eq!(nameless(cx), Vec::<String>::new());
}

#[gpui_kit::test]
fn every_mark_has_words_and_the_row_where_lanes_part_says_why(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    show(&shell, going(None), cx);
    let cell =
        |cx: &mut VisualTestContext, step, lane| label(cx, ids::board_cell(step, lane)).unwrap();
    assert_eq!(cell(cx, 0, 0), "Web page: passed in 1 s");
    assert_eq!(cell(cx, 2, 1), "Pixel 9 Pro, dark: failed, ");
    assert_eq!(cell(cx, 2, 2), "iPhone 17 Pro: at it now");
    assert_eq!(cell(cx, 3, 1), "Pixel 9 Pro, dark: not reached");
    assert_eq!(cell(cx, 3, 3), "iPhone 17 Pro, dark: still ahead");
    let loud = label(cx, ids::board_step(2)).unwrap();
    assert_eq!(
        loud,
        format!("Step 3, Check: One can pay. The{}", &WHY[3..])
    );
    let quiet = label(cx, ids::board_step(0)).unwrap();
    assert_eq!(quiet, "Step 1, Tap the button \"Add a ticket\"");
}

#[gpui_kit::test]
fn the_steps_are_walked_and_opened_with_the_keyboard(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    show(&shell, over(None), cx);
    let page = shell.read_with(cx, |shell, _| shell.board().clone());
    click(cx, ids::board_step(0));
    assert_eq!(page.read_with(cx, |page, _| page.chosen()), Some(0));
    assert!(sees(cx, ids::board_step_detail(0)));
    click(cx, ids::board_step(0));
    assert!(!sees(cx, ids::board_step_detail(0)), "a second click folds");
    walk_to(cx, ids::board_step(0));
    press(cx, "down");
    press(cx, "down");
    assert!(has_focus(cx, ids::board_step(2)));
    press(cx, "enter");
    assert!(sees(cx, ids::board_step_detail(2)));
    press(cx, "end");
    assert!(has_focus(cx, ids::board_step(3)));
}

#[gpui_kit::test]
fn more_lanes_than_fit_go_sideways_and_the_steps_stay(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut run = going(None);
    run.differences.clear();
    run.lanes = (1..=8)
        .map(|at| passed(&format!("Phone {at}"), "ios"))
        .collect();
    show(&shell, run, cx);
    cx.simulate_resize(size(px(880.), px(640.)));
    frame(cx);
    let left = |cx: &mut VisualTestContext, id: gpui_kit::ElementId| bounds(cx, id).unwrap().left();
    let (row, last) = (ids::board_step(0), ids::board_cell(0, 7));
    let (before, stays) = (left(cx, last.clone()), left(cx, row.clone()));
    let head = left(cx, ids::board_lane(7));
    assert_eq!(before, head, "a mark stands under its lane");
    walk_to(cx, row.clone());
    for _ in 0..12 {
        press(cx, "right");
    }
    let after = left(cx, last);
    assert!(after < before - px(300.), "{before:?} to {after:?}");
    assert_eq!(after, left(cx, ids::board_lane(7)), "all rows go together");
    assert_eq!(left(cx, row), stays);
    assert!(after < px(880.), "the last lane is in sight now");
}

#[gpui_kit::test]
fn opening_a_step_brings_the_lane_that_failed_into_sight(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut run = over(None);
    run.differences.clear();
    let mut lanes: Vec<_> = (1..=7)
        .map(|at| passed(&format!("Phone {at}"), "ios"))
        .collect();
    lanes.insert(5, failed("Pixel 9 Pro", "android"));
    run.lanes = lanes;
    show(&shell, run, cx);
    cx.simulate_resize(size(px(880.), px(1600.)));
    frame(cx);
    let window = px(880.);
    let cell = |cx: &mut VisualTestContext| bounds(cx, ids::board_cell(2, 5)).unwrap();
    assert!(cell(cx).left() > window, "it is far to the right");
    click(cx, ids::board_step(2));
    let now = cell(cx);
    assert!(now.right() < window, "{now:?}");
    click(cx, ids::board_step(2));
    assert_eq!(cell(cx), now, "closing it moves nothing");
}

#[gpui_kit::test]
fn a_run_that_is_over_begins_with_the_conclusion(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let mut before = over(None);
    before.id = "20261221-0900-sign-in-000000".to_owned();
    before.scenario = "Sign in".to_owned();
    before.begun = "2026-12-21 09:00".to_owned();
    show(&shell, over(None), cx);
    tell(&shell, vec![before, over(None)], cx);
    assert!(says(cx, "Buy a ticket, 3\u{a0}of\u{a0}4\u{a0}lanes passed"));
    assert_eq!(
        label(cx, ids::BOARD_CONCLUSION).as_deref(),
        Some("Took 1 min 6 s."),
        "the failure is told once, under what failed"
    );
    assert!(sees(cx, ids::board_evidence(1)), "the failed lane's still");
    assert!(sees(cx, ids::board_difference(1)));
    assert!(
        !sees(cx, ids::board_difference(0)),
        "the failure is told above"
    );
    assert!(!sees(cx, ids::BOARD_STOP));
    let top = |cx: &mut VisualTestContext, id: gpui_kit::ElementId| bounds(cx, id).unwrap().top();
    let order = [
        top(cx, ids::BOARD_CONCLUSION.into()),
        top(cx, ids::board_evidence(1)),
        top(cx, ids::board_difference(1)),
        top(cx, ids::board_step(0)),
        top(cx, ids::board_earlier("20261221-0900-sign-in-000000")),
    ];
    assert!(order.is_sorted(), "{order:?}");
    assert_eq!(nameless(cx), Vec::<String>::new());
    cx.simulate_resize(size(px(1440.), px(1800.)));
    frame(cx);
    let row = bounds(cx, ids::board_earlier("20261221-0900-sign-in-000000")).unwrap();
    let entry = bounds(cx, ids::board_earlier_entry("20261221-0900-sign-in-000000"));
    assert!(row.bottom() <= entry.unwrap().bottom(), "the ring is whole");
    click(cx, ids::board_earlier("20261221-0900-sign-in-000000"));
    assert!(says(cx, "Sign in, 3\u{a0}of\u{a0}4\u{a0}lanes passed"));
}

#[gpui_kit::test]
fn the_names_of_the_lanes_stay_on_top_once_their_heads_are_scrolled_away(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    show(&shell, over(None), cx);
    cx.simulate_resize(size(px(880.), px(300.)));
    frame(cx);
    assert!(!sees(cx, ids::BOARD_NAMES), "the heads are in sight below");
    let page = bounds(cx, ids::BOARD_SCROLL).unwrap();
    let head = bounds(cx, ids::board_lane(0)).unwrap();
    let by = head.top() - page.top() + px(48.);
    cx.update(|window, cx| {
        let down = ScrollDelta::Pixels(point(px(0.), -by));
        window.scroll(ids::BOARD_SCROLL, down, cx);
    });
    frame(cx);
    frame(cx);
    assert!(sees(cx, ids::BOARD_NAMES));
}

#[gpui_kit::test]
fn the_agent_gets_the_conclusion_in_the_field_and_nothing_is_sent(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    show(&shell, over(Some(running.id)), cx);
    click(cx, ids::BOARD_GIVE);
    let shown = cockpit(&shell, cx).read_with(cx, |cockpit, _| cockpit.shown_session());
    assert_eq!(shown, Some(running.id));
    let text = written(&shell, cx);
    assert!(text.contains("failed at step 3"), "{text}");
    assert!(text.contains("Report: /tmp/usta/reports/report.html"));
    let rows = shell.read_with(cx, |shell, cx| shell.session().read(cx).row_count());
    assert_eq!(rows, 0, "nothing was sent");
}

fn view(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> CenterView {
    cockpit(shell, cx).read_with(cx, |cockpit, _| cockpit.view())
}

#[gpui_kit::test]
fn the_session_is_one_step_away_and_so_is_the_board(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    open_session(&shell, cx, running.id);
    tell(&shell, vec![going(Some(running.id))], cx);
    press(cx, "cmd-shift-d");
    assert_eq!(view(&shell, cx), CenterView::Board);
    assert!(
        says(cx, "Buy a ticket, 1\u{a0}of\u{a0}4\u{a0}lanes passed"),
        "its own run"
    );
    click(cx, ids::BOARD_BACK);
    assert_eq!(view(&shell, cx), CenterView::Session);
    tell(&shell, vec![over(Some(running.id))], cx);
    press(cx, "cmd-shift-d");
    let place = support::board::desk(&shell, cx).read_with(cx, |desk, _| desk.place().clone());
    assert_eq!(place, Place::Start, "nothing goes, so a run can be started");
}

#[gpui_kit::test]
fn a_run_an_agent_starts_is_a_line_in_the_chat_that_keeps_up(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, running, _, events) = world();
    feed(&shell, cx, events);
    let told = support::trace(&running, ade_core::TraceKind::DeviceAction, "scenario run")
        .with_payload(ade_core::TracePayload::Device {
            platform: ade_core::board_platform(support::board::RUN),
            action: "scenario_run".to_owned(),
            detail: "Buy a ticket on 4 lanes".to_owned(),
            capture: None,
        })
        .finished();
    let row = ids::timeline_row(told.id);
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(told))]);
    open_session(&shell, cx, running.id);
    tell(&shell, vec![going(Some(running.id))], cx);
    let name = label(cx, row.clone()).unwrap();
    assert_eq!(
        name,
        "Device board, Buy a ticket, 1\u{a0}of\u{a0}4\u{a0}lanes passed"
    );
    tell(&shell, vec![over(Some(running.id))], cx);
    let name = label(cx, row.clone()).unwrap();
    assert!(
        name.ends_with("3\u{a0}of\u{a0}4\u{a0}lanes passed"),
        "{name}"
    );
    click(cx, row);
    assert_eq!(view(&shell, cx), CenterView::Board);
    assert!(says(cx, "Buy a ticket, 3\u{a0}of\u{a0}4\u{a0}lanes passed"));
}

#[gpui_kit::test]
fn a_board_that_changes_is_never_stale(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    show(&shell, going(None), cx);
    let mut later = going(None);
    later.lanes[2] = passed("iPhone 17 Pro", "ios");
    later.lanes[3] = waits(
        "iPhone 17 Pro, dark",
        "ios",
        "Waits for a place: 3 devices run.",
    );
    later.lanes[3].steps = steps(0, ade_board::StepIs::Now);
    let state = ade_board::BoardState {
        limit: support::board::LIMIT,
        runs: vec![Arc::new(later)],
    };
    support::board::desk(&shell, cx).update(cx, |desk, cx| {
        desk.receive(Arc::new(state), cx);
    });
    cx.run_until_parked();
    let kept = cx.update(|window, _| registered_paths(window));
    assert!(
        says(cx, "2\u{a0}of\u{a0}4\u{a0}lanes passed"),
        "without a full redraw"
    );
    frame(cx);
    let drawn = cx.update(|window, _| registered_paths(window));
    assert_eq!(kept, drawn, "a full redraw shows the same");
    let lane = label(cx, ids::board_lane(3)).unwrap();
    assert!(lane.ends_with(": Waits for a place"), "{lane}");
}

#[gpui_kit::test]
fn a_run_that_is_gone_says_so(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    show(&shell, going(None), cx);
    tell(&shell, Vec::new(), cx);
    assert!(says(cx, "This run is no longer kept"));
}
