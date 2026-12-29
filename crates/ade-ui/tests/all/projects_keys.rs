use std::sync::Arc;

use crate::support::agent::settle;
use crate::support::kept::{MENU, click, kept};
use crate::support::keys::{bind, has_focus, press};
use crate::support::pointer::bounds;
use crate::support::{self, cockpit, feed, frame, open, open_session, project, session};
use ade_core::{AgentStatus, BusEvent, SessionId, TaskSession};
use ade_ui::cockpit::{CenterView, GroupKey, PanelTab};
use ade_ui::{Shell, ids};
use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, Focusable as _, TestAppContext, VisualTestContext, point, px, size};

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
    press(cx, "cmd-b");
    assert!(
        bounds(cx, ids::PROJECTS_POPOVER).is_some(),
        "cmd-b calls them"
    );
}

fn project_of(crowd: &Crowd, cx: &mut VisualTestContext) -> ade_core::ProjectId {
    let cockpit = cockpit(&crowd.shell, cx);
    cockpit.read_with(cx, |view, _| view.state().projects()[0].id)
}

#[gpui_kit::test]
fn cmd_b_calls_the_projects_with_the_keyboard_in_them_and_escape_gives_it_back(
    cx: &mut TestAppContext,
) {
    let (crowd, cx) = crowd(3, cx);
    let order = listed(&crowd.shell, cx);
    open_session(&crowd.shell, cx, order[0]);
    press(cx, "cmd-l");
    let composer = crowd
        .shell
        .read_with(cx, |shell, cx| shell.session().read(cx).composer().clone());
    let writes = |cx: &mut VisualTestContext| {
        cx.update(|window, cx| composer.read(cx).focus_handle(cx).is_focused(window))
    };
    assert!(writes(cx));
    into_the_list(cx);
    let over = bounds(cx, ids::PROJECTS_POPOVER).unwrap();
    assert_eq!(over.size.width, px(300.));
    assert_eq!((over.left(), over.top()), (px(8.), px(52.)));
    assert!(
        has_focus(cx, ids::sidebar_session(order[0])),
        "the keyboard begins at the open session"
    );
    press(cx, "escape");
    assert!(bounds(cx, ids::PROJECTS_POPOVER).is_none());
    assert!(writes(cx), "the keyboard is back in the message box");
    into_the_list(cx);
    press(cx, "cmd-b");
    assert!(
        bounds(cx, ids::PROJECTS_POPOVER).is_none(),
        "the same key sends them away"
    );
    assert!(writes(cx));
}

#[gpui_kit::test]
fn arrows_walk_the_sessions_and_enter_opens_one(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(4, cx);
    let order = listed(&crowd.shell, cx);
    let project = project_of(&crowd, cx);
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
    assert!(
        bounds(cx, ids::PROJECTS_POPOVER).is_none(),
        "what was chosen is open and the projects went"
    );
    into_the_list(cx);
    press(cx, "home");
    assert!(has_focus(cx, ids::sidebar_project(project)));
    press(cx, "enter");
    settle(cx);
    assert!(
        bounds(cx, ids::sidebar_session(order[0])).is_none(),
        "the first line is the project and folds its sessions"
    );
    assert!(
        bounds(cx, ids::PROJECTS_POPOVER).is_some(),
        "folding sends nothing away"
    );
    press(cx, "right");
    settle(cx);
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
    let over = bounds(cx, ids::PROJECTS_POPOVER).unwrap();
    assert!(
        over.bottom() <= px(900. - 8.),
        "forty sessions do not make it taller than the window: {over:?}"
    );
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
    assert!(list.bottom() <= over.bottom());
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
    settle(cx);
    assert_eq!(shown(&shell, cx), Some(kept.ended[11].id));
    assert!(bounds(cx, ids::PROJECTS_POPOVER).is_none());
    into_the_list(cx);
    assert!(
        has_focus(cx, ids::sidebar_session(kept.ended[11].id)),
        "called again, they begin at the session that was opened"
    );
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
fn a_click_on_a_pill_or_on_a_row_leaves_the_keyboard_where_it_was(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(3, cx);
    let order = listed(&crowd.shell, cx);
    let project = project_of(&crowd, cx);
    open_session(&crowd.shell, cx, order[0]);
    press(cx, "cmd-l");
    click(cx, ids::pill(order[1]));
    crate::support::kept::call_the_projects(&crowd.shell, cx);
    click(cx, ids::sidebar_group(GroupKey::Project(project)));
    click(cx, ids::sidebar_group(GroupKey::Project(project)));
    crate::support::kept::send_the_projects_away(&crowd.shell, cx);
    let composer = crowd
        .shell
        .read_with(cx, |shell, cx| shell.session().read(cx).composer().clone());
    cx.update(|window, cx| {
        assert!(composer.read(cx).focus_handle(cx).is_focused(window));
    });
}

#[gpui_kit::test]
fn the_foot_of_the_projects_leads_to_the_settings_and_a_click_beside_sends_them_away(
    cx: &mut TestAppContext,
) {
    let (crowd, cx) = crowd(2, cx);
    let order = listed(&crowd.shell, cx);
    open_session(&crowd.shell, cx, order[0]);
    into_the_list(cx);
    let (over, settings) = (
        bounds(cx, ids::PROJECTS_POPOVER).unwrap(),
        bounds(cx, ids::SIDEBAR_SETTINGS).unwrap(),
    );
    assert!(settings.bottom() <= over.bottom() && settings.left() >= over.left());
    let panel = |cx: &mut VisualTestContext| {
        cockpit(&crowd.shell, cx).read_with(cx, |view, _| view.panel_shown())
    };
    let was = panel(cx);
    let beneath = bounds(cx, ids::SESSION_PANEL_TOGGLE).unwrap().center();
    assert!(beneath.x > over.right(), "a button of the page beside the list");
    cx.simulate_click(beneath, gpui_kit::Modifiers::none());
    frame(cx);
    assert!(bounds(cx, ids::PROJECTS_POPOVER).is_none());
    assert_eq!(
        (shown(&crowd.shell, cx), panel(cx)),
        (Some(order[0]), was),
        "the click that sends them away does not press the button beneath"
    );
    into_the_list(cx);
    let caption = bounds(cx, ids::SIDEBAR_PROJECTS).unwrap();
    let inside = point(caption.left() + px(20.), caption.center().y);
    cx.simulate_click(inside, gpui_kit::Modifiers::none());
    frame(cx);
    assert!(
        bounds(cx, ids::PROJECTS_POPOVER).is_some(),
        "a click on the sheet itself stays in it"
    );
    click(cx, ids::SIDEBAR_SETTINGS.into());
    let view = cockpit(&crowd.shell, cx).read_with(cx, |view, _| view.view());
    assert_eq!(view, CenterView::Settings);
    assert!(bounds(cx, ids::PROJECTS_POPOVER).is_none());
}

#[gpui_kit::test]
fn the_foot_of_the_projects_opens_the_commits_and_the_files_beside(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let (crowd, cx) = crowd(2, cx);
    let order = listed(&crowd.shell, cx);
    open_session(&crowd.shell, cx, order[0]);
    let beside = |cx: &mut VisualTestContext| {
        cockpit(&crowd.shell, cx).read_with(cx, |view, _| (view.fit().panel, view.panel_tab()))
    };
    for (row, tab) in [
        (ids::PROJECTS_COMMITS, PanelTab::Commits),
        (ids::PROJECTS_FILES, PanelTab::Files),
    ] {
        into_the_list(cx);
        let (over, door) = (
            bounds(cx, ids::PROJECTS_POPOVER).unwrap(),
            bounds(cx, row).unwrap(),
        );
        assert!(door.top() >= over.top() && door.bottom() <= over.bottom());
        click(cx, row.into());
        assert_eq!(beside(cx), (true, tab), "{row}");
        assert!(bounds(cx, ids::PROJECTS_POPOVER).is_none(), "{row}");
        assert_eq!(shown(&crowd.shell, cx), Some(order[0]), "the chat stays");
    }
}

#[gpui_kit::test]
fn tab_stays_in_the_open_list_and_escape_closes_it_from_anywhere_in_it(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(3, cx);
    let order = listed(&crowd.shell, cx);
    open_session(&crowd.shell, cx, order[0]);
    press(cx, "cmd-l");
    let composer = crowd
        .shell
        .read_with(cx, |shell, cx| shell.session().read(cx).composer().clone());
    into_the_list(cx);
    for pressed in 1..=9 {
        press(cx, "tab");
        frame(cx);
        frame(cx);
        let under = [ids::STRIP_HOME, ids::STRIP_PROJECTS, ids::STRIP_SEARCH];
        let left = under.into_iter().find(|door| has_focus(cx, *door));
        assert_eq!(left, None, "after {pressed} tabs the keyboard is under the list");
        assert!(bounds(cx, ids::PROJECTS_POPOVER).is_some());
    }
    press(cx, "escape");
    frame(cx);
    assert!(bounds(cx, ids::PROJECTS_POPOVER).is_none(), "escape closes it");
    cx.update(|window, cx| {
        assert!(
            composer.read(cx).focus_handle(cx).is_focused(window),
            "and the keyboard is where it came from"
        );
    });
}

#[gpui_kit::test]
fn a_row_carried_out_of_the_list_closes_it_and_lands_on_the_chat(cx: &mut TestAppContext) {
    let (crowd, cx) = crowd(3, cx);
    let order = listed(&crowd.shell, cx);
    open_session(&crowd.shell, cx, order[0]);
    into_the_list(cx);
    let row = bounds(cx, ids::sidebar_session(order[2])).unwrap().center();
    let head = bounds(cx, ids::SESSION_HEAD).unwrap();
    let right = point(head.right() - head.size.width * 0.2, head.bottom() + px(260.));
    crate::support::pointer::carry(cx, row, right);
    frame(cx);
    frame(cx);
    assert!(bounds(cx, ids::PROJECTS_POPOVER).is_none(), "the list gives way");
    let beside = cockpit(&crowd.shell, cx).read_with(cx, |view, _| view.beside_shown());
    assert_eq!(beside, Some(order[2]), "and the row lands as a pill does");
}
