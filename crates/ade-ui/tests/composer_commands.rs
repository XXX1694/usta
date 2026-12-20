#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;
use std::sync::Arc;

use ade_core::{
    AgentKind, BusEvent, PermissionMode, Project, SessionId, TaskSession, TraceKind, TracePayload,
};
use ade_ui::cockpit::Cockpit;
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use support::{
    agent_says, agent_screen, cockpit, feed, frame, later, open, trace, use_fake_agent, wait_until,
};

const CONTROLS: [&str; 4] = [
    ids::COMPOSER_MODEL,
    ids::COMPOSER_EFFORT,
    ids::COMPOSER_COMMANDS,
    ids::COMPOSER_GOAL,
];

fn start(cockpit: &Entity<Cockpit>, folder: &Path, cx: &mut VisualTestContext) -> SessionId {
    let session = cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| {
            let project = cockpit.register_project(Project::new("harbor_app", folder), cx);
            cockpit.start_session(
                project,
                AgentKind::Claude,
                PermissionMode::Default,
                window,
                cx,
            )
        })
    });
    session.expect("the project exists, so the session starts")
}

fn known(cockpit: &Entity<Cockpit>, id: SessionId, cx: &mut VisualTestContext) -> TaskSession {
    cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(id).unwrap())
    })
}

#[gpui_kit::test]
fn until_done_sends_the_written_text_as_a_goal(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let id = start(&cockpit, folder.path(), cx);
    wait_until(cx, "the agent to start", |cx| {
        agent_screen(&shell, id, cx).contains("ready")
    });
    agent_says(&shell, cx, id, PermissionMode::Default);
    cx.update(|window, _| {
        assert_eq!(window.find(ids::COMPOSER_GOAL).disabled(), Some(true));
        assert_ne!(window.find(ids::COMPOSER_MODEL).disabled(), Some(true));
    });

    cx.update(|window, cx| {
        window.click(ids::COMPOSER, cx);
        window.input("the tests pass", cx);
    });
    frame(cx);
    cx.update(|window, cx| {
        assert_ne!(window.find(ids::COMPOSER_GOAL).disabled(), Some(true));
        window.click(ids::COMPOSER_GOAL, cx);
    });
    later(cx);
    frame(cx);
    wait_until(cx, "the goal to reach the agent", |cx| {
        agent_screen(&shell, id, cx).contains("/goal the tests pass")
    });
    cx.update(|window, _| {
        assert_eq!(window.find(ids::COMPOSER_GOAL).disabled(), Some(true));
    });
}

#[gpui_kit::test]
fn the_command_buttons_wait_while_a_card_is_open(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let id = start(&cockpit, folder.path(), cx);
    wait_until(cx, "the agent to start", |cx| {
        agent_screen(&shell, id, cx).contains("ready")
    });
    agent_says(&shell, cx, id, PermissionMode::Default);
    let session = known(&cockpit, id, cx);
    let card = trace(&session, TraceKind::Permission, "Bash asks to use rm").with_payload(
        TracePayload::Permission {
            request_id: "permission-1".to_owned(),
            tool: "Bash".to_owned(),
            detail: "rm -r build".to_owned(),
            decision: None,
        },
    );
    feed(&shell, cx, vec![BusEvent::Trace(Arc::new(card))]);
    cx.update(|window, _| {
        for control in CONTROLS {
            assert_eq!(window.find(control).disabled(), Some(true), "{control}");
        }
    });
}
