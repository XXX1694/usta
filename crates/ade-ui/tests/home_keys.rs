#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, SessionId, TaskSession};
use ade_ui::cockpit::CenterView;
use ade_ui::{Shell, ids};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, TestAppContext, VisualTestContext, px, size};
use support::kept::MENU;
use support::keys::{bind, has_focus, press};
use support::pointer::bounds;
use support::wakeups::pass;
use support::{cockpit, feed, frame, open, project, session};

const UNFOLDED: usize = 30;

fn home(count: usize, cx: &mut TestAppContext) -> (Entity<Shell>, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    let (harbor, quiet) = (project("harbor_app"), project("quiet_app"));
    let mut events = vec![
        BusEvent::Project(Arc::new(harbor.clone())),
        BusEvent::Project(Arc::new(quiet)),
    ];
    let mut waiting = session(&harbor, "Asks", AgentStatus::NeedsYou);
    waiting.attention = Some("Allow Bash".to_owned());
    let working =
        (0..count).map(|at| session(&harbor, &format!("Task {at}"), AgentStatus::Working));
    let all: Vec<TaskSession> = std::iter::once(waiting).chain(working).collect();
    events.extend(
        all.into_iter()
            .map(|session| BusEvent::Session(Arc::new(session))),
    );
    feed(&shell, cx, events);
    cx.simulate_resize(size(px(1440.), px(900.)));
    frame(cx);
    (shell, cx)
}

fn row(id: SessionId) -> ElementId {
    ids::session_menu("home", id)
}

fn on_a_row(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Option<SessionId> {
    let all: Vec<SessionId> = cockpit(shell, cx).read_with(cx, |view, _| {
        view.state()
            .sessions()
            .iter()
            .map(|session| session.id)
            .collect()
    });
    all.into_iter().find(|id| has_focus(cx, row(*id)))
}

fn into_the_rows(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> SessionId {
    for _ in 0..20 {
        if let Some(id) = on_a_row(shell, cx) {
            return id;
        }
        press(cx, "tab");
    }
    panic!("Tab never reached a row of Home");
}

fn tab_to(stop: ElementId, cx: &mut VisualTestContext) {
    for _ in 0..4 {
        if has_focus(cx, stop.clone()) {
            return;
        }
        press(cx, "tab");
    }
    assert!(has_focus(cx, stop));
}

#[gpui_kit::test]
fn arrows_walk_the_rows_of_home_and_enter_opens_one(cx: &mut TestAppContext) {
    let (shell, cx) = home(3, cx);
    let first = into_the_rows(&shell, cx);
    press(cx, "down");
    let second = on_a_row(&shell, cx).expect("the next row");
    assert_ne!(first, second);
    press(cx, "enter");
    cockpit(&shell, cx).read_with(cx, |view, _| {
        assert_eq!(view.view(), CenterView::Session);
        assert_eq!(view.shown_session(), Some(second));
    });
}

#[gpui_kit::test]
fn the_menu_of_a_row_opens_from_the_keyboard(cx: &mut TestAppContext) {
    let (shell, cx) = home(3, cx);
    into_the_rows(&shell, cx);
    press(cx, "down");
    let id = on_a_row(&shell, cx).unwrap();
    press(cx, "shift-f10");
    frame(cx);
    assert!(bounds(cx, MENU).is_some());
    press(cx, "escape");
    assert_eq!(on_a_row(&shell, cx), Some(id));
    tab_to(ids::session_more("home", id), cx);
    press(cx, "enter");
    assert!(bounds(cx, MENU).is_some());
}

#[gpui_kit::test]
fn the_steps_of_a_row_unfold_from_the_keyboard(cx: &mut TestAppContext) {
    let (shell, cx) = home(2, cx);
    let id = into_the_rows(&shell, cx);
    press(cx, "tab");
    press(cx, "enter");
    assert!(bounds(cx, ids::home_steps_list(id)).is_some());
    cockpit(&shell, cx).read_with(cx, |view, _| assert_eq!(view.view(), CenterView::Home));
}

#[gpui_kit::test]
fn a_project_without_sessions_begins_one_from_its_row(cx: &mut TestAppContext) {
    let (shell, cx) = home(2, cx);
    into_the_rows(&shell, cx);
    press(cx, "end");
    assert_eq!(on_a_row(&shell, cx), None);
    assert!(has_focus(cx, ids::HOME_QUIET), "one line for all of them");
    press(cx, "enter");
    pass(UNFOLDED, cx);
    press(cx, "end");
    press(cx, "enter");
    cx.update(|window, cx| assert!(window.has_active_dialog(cx)));
    press(cx, "escape");
    let quiet = cockpit(&shell, cx).read_with(cx, |view, _| view.state().projects()[1].id);
    cx.update(|window, cx| window.click(ids::home_begin(quiet), cx));
    frame(cx);
    press(cx, "escape");
    cx.update(|window, cx| assert!(!window.has_active_dialog(cx), "one form, not two"));
}

#[gpui_kit::test]
fn a_row_below_the_fold_scrolls_into_view(cx: &mut TestAppContext) {
    let (shell, cx) = home(30, cx);
    into_the_rows(&shell, cx);
    for _ in 0..25 {
        press(cx, "down");
    }
    frame(cx);
    let id = on_a_row(&shell, cx).unwrap();
    let (row, page) = (
        bounds(cx, row(id)).unwrap(),
        bounds(cx, ids::HOME_SCROLL).unwrap(),
    );
    assert!(row.top() >= page.top() && row.bottom() <= page.bottom());
}

#[gpui_kit::test]
fn a_screen_reader_finds_the_rows_below_the_window(cx: &mut TestAppContext) {
    let (shell, cx) = home(48, cx);
    let all: Vec<SessionId> = cockpit(&shell, cx).read_with(cx, |view, _| {
        let sessions = view.state().sessions();
        sessions.iter().map(|session| session.id).collect()
    });
    let missing = |cx: &mut VisualTestContext| {
        let rows = all.iter().map(|id| row(*id));
        rows.filter(|row| bounds(cx, row.clone()).is_none()).count()
    };
    assert!(missing(cx) > 0, "rows out of sight are not built");
    cx.simulate_accessibility_activation();
    frame(cx);
    assert_eq!(missing(cx), 0);
}
