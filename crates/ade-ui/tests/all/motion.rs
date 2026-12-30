use std::sync::Arc;

use crate::support::kept::call_the_projects;
use crate::support::wakeups::{pass, watch};
use crate::support::{feed, frame, open, open_session, project, session};
use ade_core::{AgentStatus, BusEvent, Project, TaskSession};
use ade_ui::cockpit::GroupKey;
use ade_ui::{Shell, ids, prefs};
use gpui_kit::component::ActiveTheme;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Background, ElementId, Entity, TestAppContext, VisualTestContext, Window, px};

const SETTLE: usize = 30;
const WATCHED: usize = 60;
const FOLDED: usize = 20;
const LAST_TAB: usize = 4;

fn harbor_with(status: AgentStatus) -> (Project, TaskSession, Vec<BusEvent>) {
    let harbor = project("harbor_app");
    let busy = session(&harbor, "Biometric unlock", status);
    let events = vec![
        BusEvent::Project(Arc::new(harbor.clone())),
        BusEvent::Session(Arc::new(busy.clone())),
    ];
    (harbor, busy, events)
}

fn wakeups_over(ticks: usize, shell: &Entity<Shell>, cx: &mut VisualTestContext) -> usize {
    pass(SETTLE, cx);
    let wakeups = watch(shell, cx);
    pass(ticks, cx);
    wakeups.count()
}

fn shows(window: &Window, id: impl Into<ElementId>) -> bool {
    window.try_find(id).is_some_and(|found| found.visible())
}

fn reduce_motion(on: bool, cx: &mut VisualTestContext) {
    cx.update(|_, cx| prefs::change(cx, |prefs| prefs.reduce_motion = Some(on)));
    frame(cx);
}

#[gpui_kit::test]
fn a_working_agent_breathes_in_its_session_until_motion_is_reduced(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, busy, events) = harbor_with(AgentStatus::Working);
    feed(&shell, cx, events);
    assert_eq!(
        wakeups_over(WATCHED, &shell, cx),
        0,
        "its island on Home stands still"
    );

    open_session(&shell, cx, busy.id);
    assert!(
        wakeups_over(WATCHED, &shell, cx) > 0,
        "the working agent breathes in its session"
    );
    reduce_motion(true, cx);
    assert!(cx.update(|_, cx| cx.reduce_motion()));
    cx.update(|window, _| assert!(shows(window, ids::SESSION_THINKING)));
    assert_eq!(
        wakeups_over(WATCHED * 3, &shell, cx),
        0,
        "for three seconds the session stands still, its clock too"
    );

    reduce_motion(false, cx);
    assert!(
        wakeups_over(WATCHED, &shell, cx) > 0,
        "allowing motion again brings the breathing back"
    );
}

#[gpui_kit::test]
fn an_idle_window_asks_for_nothing(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, resting, events) = harbor_with(AgentStatus::Idle);
    feed(&shell, cx, events);
    assert_eq!(wakeups_over(WATCHED, &shell, cx), 0);
    open_session(&shell, cx, resting.id);
    cx.update(|window, _| assert!(!shows(window, ids::SESSION_THINKING)));
    assert_eq!(wakeups_over(WATCHED, &shell, cx), 0);
}

#[gpui_kit::test]
fn a_project_group_folds_its_sessions_away(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (harbor, resting, events) = harbor_with(AgentStatus::Idle);
    feed(&shell, cx, events);
    call_the_projects(&shell, cx);
    let header = ids::sidebar_group(GroupKey::Project(harbor.id));
    let row = ids::sidebar_session(resting.id);
    cx.update(|window, _| assert!(shows(window, row.clone())));

    cx.update(|window, cx| window.click(header.clone(), cx));
    frame(cx);
    cx.update(|window, _| {
        assert!(
            shows(window, row.clone()),
            "the rows stay while the group folds"
        )
    });
    pass(FOLDED, cx);
    cx.update(|window, _| assert!(!shows(window, row.clone()), "folded away"));

    cx.update(|window, cx| window.click(header.clone(), cx));
    pass(FOLDED, cx);
    cx.update(|window, _| assert!(shows(window, row.clone()), "unfolded again"));
}

#[gpui_kit::test]
fn with_reduced_motion_a_group_folds_at_once(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    reduce_motion(true, cx);
    let (harbor, resting, events) = harbor_with(AgentStatus::Idle);
    feed(&shell, cx, events);
    call_the_projects(&shell, cx);
    let row = ids::sidebar_session(resting.id);

    cx.update(|window, cx| window.click(ids::sidebar_group(GroupKey::Project(harbor.id)), cx));
    frame(cx);
    frame(cx);
    cx.update(|window, _| assert!(!shows(window, row)));
}

#[gpui_kit::test]
fn a_session_that_stops_working_shows_up_under_its_project(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let (_, busy, events) = harbor_with(AgentStatus::Working);
    feed(&shell, cx, events);
    call_the_projects(&shell, cx);
    pass(SETTLE, cx);
    let row = ids::sidebar_session(busy.id);
    cx.update(|window, _| assert!(shows(window, row.clone())));

    let mut waiting = busy.clone();
    waiting.agent_status = AgentStatus::NeedsYou;
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(waiting))]);
    pass(3, cx);
    let bounds = cx.update(|window, _| window.find(row.clone()).bounds());
    assert!(
        bounds.size.height > px(0.),
        "the row is laid out with its height"
    );
}

fn plate_of_the_tabs(cx: &mut VisualTestContext) -> (f32, f32) {
    cx.update(|window, cx| {
        let tabs = window.within(ids::PANEL_TABS);
        let (first, last) = (tabs.find(0usize).bounds(), tabs.find(LAST_TAB).bounds());
        let scale = window.scale_factor();
        let ground = Background::from(cx.theme().list_hover);
        let painted = window.painted_quads().into_iter();
        let plates = painted.filter(|quad| {
            let at = quad.bounds.center();
            let across = first.left()..last.right();
            let along = first.top()..first.bottom();
            quad.background == ground
                && across.contains(&px(at.x.0 / scale))
                && along.contains(&px(at.y.0 / scale))
        });
        let mut plates: Vec<(f32, f32)> = plates
            .map(|quad| (quad.bounds.left().0, quad.bounds.size.width.0))
            .map(|(left, width)| (left / scale, width / scale))
            .collect();
        plates.dedup();
        assert_eq!(plates.len(), 1, "one plate: {plates:?}");
        plates[0]
    })
}

fn tab_at(at: usize, cx: &mut VisualTestContext) -> (f32, f32) {
    cx.update(|window, _| {
        let tab = window.within(ids::PANEL_TABS).find(at).bounds();
        (tab.left().into(), tab.size.width.into())
    })
}

fn is_under(plate: (f32, f32), tab: (f32, f32)) {
    let is_near = |one: f32, other: f32| (one - other).abs() < 1.;
    assert!(
        is_near(plate.0, tab.0) && is_near(plate.1, tab.1),
        "{plate:?} under {tab:?}"
    );
}

fn beside_an_idle_session(cx: &mut TestAppContext) -> (Entity<Shell>, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let (_, resting, events) = harbor_with(AgentStatus::Idle);
    feed(&shell, cx, events);
    open_session(&shell, cx, resting.id);
    pass(SETTLE, cx);
    (shell, cx)
}

#[gpui_kit::test]
fn a_plate_lies_under_the_open_tab_and_glides_to_the_next(cx: &mut TestAppContext) {
    let (shell, cx) = beside_an_idle_session(cx);
    let first = tab_at(0, cx);
    is_under(plate_of_the_tabs(cx), first);

    cx.update(|window, cx| window.within(ids::PANEL_TABS).click(2usize, cx));
    pass(6, cx);
    let (on_its_way, there) = (plate_of_the_tabs(cx), tab_at(2, cx));
    let is_between = on_its_way.0 > first.0 && on_its_way.0 < there.0;
    assert!(is_between, "{first:?} {on_its_way:?} {there:?}");
    pass(SETTLE, cx);
    is_under(plate_of_the_tabs(cx), there);
    assert_eq!(wakeups_over(WATCHED, &shell, cx), 0, "at rest no frames");
}

#[gpui_kit::test]
fn with_reduced_motion_the_plate_is_under_the_next_tab_at_once(cx: &mut TestAppContext) {
    let (shell, cx) = beside_an_idle_session(cx);
    reduce_motion(true, cx);
    cx.update(|window, cx| window.within(ids::PANEL_TABS).click(2usize, cx));
    cx.update(|window, cx| window.render_frame(cx));
    is_under(plate_of_the_tabs(cx), tab_at(2, cx));
    assert_eq!(wakeups_over(WATCHED, &shell, cx), 0);
}
