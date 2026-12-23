#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::Arc;

use ade_core::{AgentKind, AgentStatus, BusEvent, Layout, SessionId, TaskSession, time};
use ade_ui::{ids, layout_memory};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{ElementId, TestAppContext, VisualTestContext};

use support::kept::{listed, open as open_store};
use support::{cockpit, feed, frame, open, project, session};

fn ended(title: &str, hours: i64) -> TaskSession {
    let mut ended = session(&project("harbor_app"), title, AgentStatus::Done);
    ended.updated_at = time::now() - chrono::Duration::hours(hours);
    ended
}

fn shows(cx: &mut VisualTestContext, id: impl Into<ElementId>) -> bool {
    let id = id.into();
    cx.update(|window, _| window.try_find(id).is_some_and(|found| found.visible()))
}

fn kept(cx: &mut VisualTestContext) -> Vec<SessionId> {
    cx.update(|_, cx| layout_memory::current(cx).left_open)
}

#[gpui_kit::test]
fn sessions_that_were_open_yesterday_stand_in_their_place(cx: &mut TestAppContext) {
    let kept = support::kept::kept(0);
    let (yesterday, closed, long_ago) = (
        ended("Totals", 14),
        ended("Tax", 15),
        ended("Old idea", 24 * 4),
    );
    let sessions = [&yesterday, &closed, &long_ago].map(|session| {
        let mut session = session.clone();
        session.project_id = Some(kept.project.id);
        session
    });
    let layout = Layout {
        left_open: vec![yesterday.id, long_ago.id],
        ..Layout::default()
    };
    cx.update(|cx| layout_memory::install(None, layout, cx));
    let (shell, cx) = open_store(cx, &kept, &sessions.each_ref());

    assert!(
        listed(cx, yesterday.id),
        "one click away, not under Earlier"
    );
    assert!(!listed(cx, closed.id) && !listed(cx, long_ago.id));
    assert!(shows(cx, ids::home_card(yesterday.id)), "and on Home");
    let view = cockpit(&shell, cx);
    let earlier = view.read_with(cx, |view, _| view.earlier_count(kept.project.id, false));
    assert_eq!(earlier, 2);
}

#[gpui_kit::test]
fn what_is_open_is_remembered_until_it_ends(cx: &mut TestAppContext) {
    let (shell, cx) = open(cx, None);
    let harbor = project("harbor_app");
    let busy = session(&harbor, "Totals", AgentStatus::Idle);
    let shell_session = session(&harbor, "Notes", AgentStatus::Idle).with_agent(AgentKind::Shell);
    let unsaid = TaskSession::new("New session", "", harbor.root.clone())
        .with_project(harbor.id)
        .with_agent_status(AgentStatus::Idle);
    let said = |session: &TaskSession| BusEvent::Session(Arc::new(session.clone()));
    feed(
        &shell,
        cx,
        vec![
            BusEvent::Project(Arc::new(harbor.clone())),
            said(&busy),
            said(&shell_session),
            said(&unsaid),
        ],
    );
    assert_eq!(kept(cx), [busy.id]);

    let mut over = busy.clone().with_agent_status(AgentStatus::Done);
    over.touch();
    feed(&shell, cx, vec![said(&over)]);
    frame(cx);
    assert!(kept(cx).is_empty(), "who ended it does not want it back");
}
