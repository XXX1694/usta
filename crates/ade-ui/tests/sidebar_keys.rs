#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, SessionId, TaskSession};
use ade_ui::cockpit::{CenterView, GroupKey};
use ade_ui::{Shell, ids};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, Focusable as _, TestAppContext, VisualTestContext, px, size};
use support::agent::settle;
use support::kept::{MENU, click, kept};
use support::keys::{bind, has_focus, press};
use support::pointer::bounds;
use support::{cockpit, feed, frame, open, open_session, project, session};

struct Crowd {
    shell: Entity<Shell>,
    sessions: Vec<TaskSession>,
}

fn crowd(count: usize, cx: &mut TestAppContext) -> (Crowd, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    let harbor = project("harbor_app");
    let sessions: Vec<TaskSession> = (0..count)
        .map(|at| session(&harbor, &format!("Task {at}"), AgentStatus::Working))
        .collect();
    let mut events = vec![BusEvent::Project(Arc::new(harbor))];
    events.extend(
        sessions
            .iter()
            .map(|session| BusEvent::Session(Arc::new(session.clone()))),
    );
    feed(&shell, cx, events);
    cx.simulate_resize(size(px(1440.), px(900.)));
    frame(cx);
    let crowd = Crowd { shell, sessions };
    (crowd, cx)
}

fn shown(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Option<SessionId> {
    cockpit(shell, cx).read_with(cx, |view, _| view.shown_session())
}

fn listed(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Vec<SessionId> {
    cockpit(shell, cx).read_with(cx, |view, _| view.listed_sessions())
}

fn into_the_list(cx: &mut VisualTestContext) {
    press(cx, "cmd-shift-f");
    press(cx, "tab");
    press(cx, "tab");
}

#[gpui_kit::test]
fn the_places_above_the_list_open_from_the_keyboard(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(2, cx);
    open_session(&crowd.shell, cx, crowd.sessions[0].id);
    press(cx, "cmd-shift-f");
    press(cx, "shift-tab");
    press(cx, "enter");
    let view = cockpit(&crowd.shell, cx).read_with(cx, |view, _| view.view());
    assert_eq!(view, CenterView::Home);
    press(cx, "tab");
    press(cx, "tab");
    press(cx, "enter");
    cx.update(|window, cx| assert!(window.has_active_dialog(cx)));
}

#[gpui_kit::test]
fn arrows_walk_the_sessions_and_enter_opens_one(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(4, cx);
    let order = listed(&crowd.shell, cx);
    open_session(&crowd.shell, cx, order[1]);
    into_the_list(cx);
    assert!(
        has_focus(cx, ids::sidebar_session(order[1])),
        "the list begins at the open session"
    );
    press(cx, "down");
    assert!(has_focus(cx, ids::sidebar_session(order[2])));
    assert_eq!(shown(&crowd.shell, cx), Some(order[1]));
    press(cx, "enter");
    assert_eq!(shown(&crowd.shell, cx), Some(order[2]));
    press(cx, "home");
    press(cx, "enter");
    settle(cx);
    assert!(
        bounds(cx, ids::sidebar_session(order[0])).is_none(),
        "the first line is the name of the group and folds it"
    );
    press(cx, "right");
    assert!(bounds(cx, ids::sidebar_session(order[0])).is_some());
}

#[gpui_kit::test]
fn the_menu_of_a_session_opens_from_the_keyboard(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(3, cx);
    let order = listed(&crowd.shell, cx);
    open_session(&crowd.shell, cx, order[0]);
    into_the_list(cx);
    press(cx, "down");
    press(cx, "tab");
    assert!(has_focus(cx, ids::session_more("sidebar", order[1])));
    press(cx, "enter");
    assert!(bounds(cx, MENU).is_some());
    press(cx, "escape");
    assert!(bounds(cx, MENU).is_none());
    press(cx, "shift-tab");
    assert!(has_focus(cx, ids::sidebar_session(order[1])));

    press(cx, "shift-f10");
    frame(cx);
    assert!(bounds(cx, MENU).is_some());
    press(cx, "down");
    press(cx, "enter");
    frame(cx);
    cx.update(|window, cx| {
        assert!(window.has_active_dialog(cx));
        assert!(window.try_find(ids::QUESTION_NAME).is_some());
    });
}

#[gpui_kit::test]
fn the_list_is_one_stop_however_long_it_is(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(12, cx);
    into_the_list(cx);
    let mut met = Vec::new();
    for _ in 0..6 {
        met.push(
            crowd
                .sessions
                .iter()
                .filter(|session| has_focus(cx, ids::sidebar_session(session.id)))
                .count(),
        );
        press(cx, "tab");
    }
    assert!(met.iter().sum::<usize>() <= 2, "{met:?}");
}

#[gpui_kit::test]
fn a_row_below_the_edge_scrolls_into_view(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(40, cx);
    let order = listed(&crowd.shell, cx);
    into_the_list(cx);
    for _ in 0..30 {
        press(cx, "down");
    }
    frame(cx);
    let list = bounds(cx, ids::SIDEBAR_GROUPS).unwrap();
    let on = order
        .iter()
        .copied()
        .find(|id| has_focus(cx, ids::sidebar_session(*id)))
        .expect("the keyboard is on a session");
    let row = bounds(cx, ids::sidebar_session(on)).unwrap();
    assert!(row.top() >= list.top() && row.bottom() <= list.bottom());
    assert!(order.iter().position(|id| *id == on).unwrap() > 20);
}

#[gpui_kit::test]
fn earlier_sessions_unfold_and_open_from_the_keyboard(cx: &mut TestAppContext) {
    let kept = kept(12);
    let (shell, cx) = support::kept::open(cx, &kept, &[]);
    bind(&shell, cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let id = kept.project.id;
    let project = ids::sidebar_project(id);
    into_the_list(cx);
    press(cx, "tab");
    press(cx, "end");
    assert!(has_focus(cx, project.clone()));
    press(cx, "right");
    settle(cx);
    assert!(bounds(cx, ids::sidebar_session(kept.ended[0].id)).is_some());
    press(cx, "end");
    assert!(has_focus(cx, ids::earlier_more(id, false)));
    press(cx, "enter");
    settle(cx);
    press(cx, "end");
    assert!(has_focus(cx, ids::sidebar_session(kept.ended[11].id)));
    press(cx, "enter");
    assert_eq!(shown(&shell, cx), Some(kept.ended[11].id));
    press(cx, "left");
    assert!(has_focus(cx, project));
    press(cx, "left");
    settle(cx);
    assert!(bounds(cx, ids::sidebar_session(kept.ended[0].id)).is_none());
}

#[gpui_kit::test]
fn right_opens_a_project_with_a_session_further(cx: &mut TestAppContext) {
    let kept = kept(2);
    let resting = session(&kept.project, "Currency picker", AgentStatus::Idle);
    let (shell, cx) = support::kept::open(cx, &kept, &[&resting]);
    bind(&shell, cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let id = kept.project.id;
    into_the_list(cx);
    press(cx, "tab");
    press(cx, "home");
    assert!(has_focus(cx, ids::sidebar_project(id)));
    press(cx, "right");
    settle(cx);
    assert!(bounds(cx, ids::sidebar_session(kept.ended[1].id)).is_some());
    press(cx, "end");
    press(cx, "left");
    assert!(has_focus(cx, ids::earlier(id, false)));
    press(cx, "left");
    settle(cx);
    assert!(bounds(cx, ids::sidebar_session(kept.ended[1].id)).is_none());
    assert!(bounds(cx, ids::sidebar_session(resting.id)).is_some());
}

#[gpui_kit::test]
fn a_click_on_a_row_leaves_the_keyboard_where_it_was(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(3, cx);
    let order = listed(&crowd.shell, cx);
    open_session(&crowd.shell, cx, order[0]);
    press(cx, "cmd-l");
    click(cx, ids::sidebar_session(order[1]));
    click(cx, ids::sidebar_group(GroupKey::Active));
    click(cx, ids::sidebar_group(GroupKey::Active));
    let composer = crowd
        .shell
        .read_with(cx, |shell, cx| shell.session().read(cx).composer().clone());
    cx.update(|window, cx| {
        assert!(composer.read(cx).focus_handle(cx).is_focused(window));
    });
}
