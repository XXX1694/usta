use std::sync::Arc;

use crate::support::agent::settle;
use crate::support::kept::call_the_projects;
use crate::support::keys::{bind, has_focus, press};
use crate::support::pointer::bounds;
use crate::support::{cockpit, feed, open, project, session};
use ade_core::{AgentStatus, BusEvent, Project};
use ade_ui::{Shell, ids};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext, px, size};

fn five(cx: &mut TestAppContext) -> (Entity<Shell>, Vec<Project>, &mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    bind(&shell, cx);
    cx.simulate_resize(size(px(1440.), px(900.)));
    let names = ["harbor", "atlas", "ledger", "pulse", "tide"];
    let projects: Vec<Project> = names.into_iter().map(project).collect();
    let known = projects.iter().cloned();
    let known = known.map(|project| BusEvent::Project(Arc::new(project)));
    feed(&shell, cx, known.collect());
    call_the_projects(&shell, cx);
    settle(cx);
    (shell, projects, cx)
}

fn rows(projects: &[Project], cx: &mut VisualTestContext) -> usize {
    let rows = projects
        .iter()
        .map(|project| ids::sidebar_project(project.id));
    rows.filter(|row| bounds(cx, row.clone()).is_some()).count()
}

#[gpui_kit::test]
fn projects_without_sessions_are_one_line_beside_somebody(cx: &mut TestAppContext) {
    let (shell, projects, cx) = five(cx);
    assert_eq!(rows(&projects, cx), 5, "alone they are all there is");
    let works = session(&projects[0], "Uneven splits", AgentStatus::Working);
    let rests = session(&projects[2], "Rate limits", AgentStatus::Idle);
    let told = [&works, &rests].map(|it| BusEvent::Session(Arc::new(it.clone())));
    feed(&shell, cx, told.into());
    settle(cx);
    assert_eq!(
        rows(&projects, cx),
        2,
        "only where a session is, is a row of its own"
    );
    assert!(bounds(cx, ids::sidebar_project(projects[0].id)).is_some());
    assert!(bounds(cx, ids::sidebar_project(projects[2].id)).is_some());
    cx.update(|window, cx| window.click(ids::QUIET_PROJECTS, cx));
    settle(cx);
    assert_eq!(rows(&projects, cx), 5);
    let sidebar = shell.read_with(cx, |shell, _| shell.sidebar().clone());
    let folded = sidebar.read_with(cx, |sidebar, _| sidebar.folded());
    sidebar.update(cx, |sidebar, cx| sidebar.restore_folded(&[], cx));
    settle(cx);
    assert_eq!(rows(&projects, cx), 2);
    sidebar.update(cx, |sidebar, cx| sidebar.restore_folded(&folded, cx));
    settle(cx);
    assert_eq!(rows(&projects, cx), 5, "it is remembered");
}

#[gpui_kit::test]
fn an_open_project_stands_out_of_the_folded_ones(cx: &mut TestAppContext) {
    let (shell, projects, cx) = five(cx);
    let works = session(&projects[0], "Uneven splits", AgentStatus::Working);
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(works))]);
    settle(cx);
    assert_eq!(rows(&projects, cx), 1, "the one a session works in");
    cockpit(&shell, cx).update(cx, |cockpit, cx| cockpit.open_project(projects[3].id, cx));
    settle(cx);
    assert!(
        bounds(cx, ids::PROJECTS_POPOVER).is_none(),
        "the page turned: the projects went"
    );
    call_the_projects(&shell, cx);
    settle(cx);
    assert_eq!(rows(&projects, cx), 2);
    assert!(bounds(cx, ids::sidebar_project(projects[3].id)).is_some());
}

#[gpui_kit::test]
fn the_keyboard_unfolds_the_quiet_projects_and_folds_them(cx: &mut TestAppContext) {
    let (shell, projects, cx) = five(cx);
    let works = session(&projects[0], "Uneven splits", AgentStatus::Working);
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(works))]);
    settle(cx);
    press(cx, "cmd-b");
    press(cx, "cmd-b");
    press(cx, "end");
    assert!(has_focus(cx, ids::QUIET_PROJECTS));
    press(cx, "right");
    settle(cx);
    assert_eq!(rows(&projects, cx), 5);
    press(cx, "left");
    settle(cx);
    assert_eq!(rows(&projects, cx), 1);
}
