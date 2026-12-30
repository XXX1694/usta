use std::slice::from_ref;
use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, Project, TaskSession};
use ade_ui::cockpit::{CenterView, Cockpit};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, Entity, TestAppContext, VisualTestContext, px, size};

use crate::support::keys::{bind, press};
use crate::support::wakeups::{UNTIL_IT_STANDS, pass};
use crate::support::{feed, frame, open, project, session};

fn window_with<'a>(
    projects: &[Project],
    sessions: &[TaskSession],
    cx: &'a mut TestAppContext,
) -> (Entity<Cockpit>, &'a mut VisualTestContext) {
    let (shell, cx) = open(cx, None);
    let cockpit = bind(&shell, cx);
    let projects = projects.iter().cloned().map(Arc::new);
    let sessions = sessions.iter().cloned().map(Arc::new);
    let events = projects.map(BusEvent::Project);
    let events = events.chain(sessions.map(BusEvent::Session)).collect();
    feed(&shell, cx, events);
    frame(cx);
    (cockpit, cx)
}

fn label(id: impl Into<ElementId>, cx: &mut VisualTestContext) -> Option<String> {
    let id = id.into();
    cx.update(|window, _| {
        let found = window.try_find(id)?;
        found.label().map(str::to_owned)
    })
}

fn view(cockpit: &Entity<Cockpit>, cx: &mut VisualTestContext) -> CenterView {
    cockpit.read_with(cx, |cockpit, _| cockpit.view())
}

#[gpui_kit::test]
fn a_folded_project_says_how_many_sessions_it_holds(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let sessions =
        ["Biometric unlock", "Trip totals"].map(|title| session(&harbor, title, AgentStatus::Idle));
    let (_, cx) = window_with(from_ref(&harbor), &sessions, cx);
    crate::support::kept::projects(cx);
    let count = ids::sidebar_folded(harbor.id);
    assert_eq!(label(count.clone(), cx), None, "they are all in sight");
    cx.update(|window, cx| window.click(ids::sidebar_project(harbor.id), cx));
    pass(UNTIL_IT_STANDS, cx);
    assert_eq!(label(count.clone(), cx).as_deref(), Some("2 sessions"));
    cx.update(|window, cx| window.click(ids::sidebar_project(harbor.id), cx));
    pass(UNTIL_IT_STANDS, cx);
    assert_eq!(label(count, cx), None);
}

#[gpui_kit::test]
fn escape_leads_out_of_the_settings_to_where_one_was(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let unlock = session(&harbor, "Biometric unlock", AgentStatus::Idle);
    let (cockpit, cx) = window_with(from_ref(&harbor), from_ref(&unlock), cx);
    let opens: [fn(&mut Cockpit, &TaskSession, &mut gpui_kit::Context<Cockpit>); 3] = [
        |cockpit, _, cx| cockpit.show_home(cx),
        |cockpit, session, cx| cockpit.open_session(session.id, cx),
        |cockpit, session, cx| cockpit.open_project(session.project_id.unwrap(), cx),
    ];
    for opens in opens {
        cockpit.update(cx, |cockpit, cx| opens(cockpit, &unlock, cx));
        frame(cx);
        let before = view(&cockpit, cx);
        press(cx, "cmd-,");
        assert_eq!(view(&cockpit, cx), CenterView::Settings);
        press(cx, "escape");
        assert_eq!(view(&cockpit, cx), before);
    }
}

#[gpui_kit::test]
fn escape_in_a_field_of_the_settings_leaves_the_field_first(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let (cockpit, cx) = window_with(&[harbor], &[], cx);
    cx.simulate_resize(size(px(1440.), px(6000.)));
    press(cx, "cmd-,");
    cx.update(|window, cx| window.click(ids::KEYS_SEARCH, cx));
    frame(cx);
    press(cx, "escape");
    assert_eq!(view(&cockpit, cx), CenterView::Settings);
    press(cx, "escape");
    assert_ne!(view(&cockpit, cx), CenterView::Settings);
}

#[gpui_kit::test]
fn before_any_session_home_asks_what_to_do(cx: &mut TestAppContext) {
    let (harbor, mut atlas) = (project("harbor_app"), project("atlas"));
    atlas.created_at = harbor.created_at + chrono::TimeDelta::seconds(1);
    let (_, cx) = window_with(&[harbor, atlas], &[], cx);
    assert_eq!(
        label(ids::HOME_HEADLINE, cx).as_deref(),
        Some("What should Claude do in atlas?"),
        "the project that was added last"
    );
}

#[gpui_kit::test]
fn an_example_on_the_first_home_opens_a_new_session(cx: &mut TestAppContext) {
    let harbor = project("harbor_app");
    let (_, cx) = window_with(from_ref(&harbor), &[], cx);
    let is_there = |id: ElementId, cx: &mut VisualTestContext| {
        cx.update(|window, _| window.try_find(id).is_some())
    };
    assert!(!is_there(ids::home_project(harbor.id), cx), "asked above");
    cx.update(|window, cx| window.click(ids::first_task(0), cx));
    frame(cx);
    assert!(is_there(ids::NEW_SESSION_FORM.into(), cx));
}
