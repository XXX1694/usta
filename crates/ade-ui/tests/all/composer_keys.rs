use std::path::Path;
use std::sync::Arc;

use ade_core::{AgentStatus, BusEvent, PermissionMode, Project, SessionId, TaskSession};
use ade_ui::cockpit::{Choices, Cockpit};
use ade_ui::{ids, shortcuts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use crate::support::agent::{SENDS_NOW, speaks};
use crate::support::{
    agent_says, agent_screen, cockpit, feed, frame, later, open, use_fake_agent, wait_until,
};

fn start(cockpit: &Entity<Cockpit>, folder: &Path, cx: &mut VisualTestContext) -> SessionId {
    let session = cx.update(|window, cx| {
        cockpit.update(cx, |cockpit, cx| {
            let project = cockpit.register_project(Project::new("harbor_app", folder), cx);
            cockpit.start_session(
                project,
                Choices::default().with_mode(PermissionMode::Default),
                window,
                cx,
            )
        })
    });
    session.expect("the project exists, so the session starts")
}

fn press(cx: &mut VisualTestContext, keys: &str) {
    cx.update(|window, cx| window.press(keys, cx));
    later(cx);
    frame(cx);
}

#[gpui_kit::test]
fn keys_open_the_effort_switch_the_model_and_the_mode(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    {
        let shell = shell.clone();
        cx.update(|window, cx| {
            shortcuts::bind_keys(cx);
            shortcuts::bind(&shell, window, cx);
        });
    }
    let id = start(&cockpit, folder.path(), cx);
    wait_until(cx, "the agent to start", |cx| {
        agent_screen(&shell, id, cx).contains("ready")
    });
    agent_says(&shell, cx, id, PermissionMode::Default);

    press(cx, "cmd-shift-e");
    cx.update(|window, _| assert!(window.try_find(ids::EFFORT_PANEL).is_some()));
    press(cx, "escape");

    press(cx, "cmd-shift-i");
    wait_until(cx, "the model to reach the agent", |cx| {
        agent_screen(&shell, id, cx).contains("/model sonnet")
    });

    press(cx, "cmd-shift-m");
    wait_until(cx, "the mode to change", |cx| {
        cockpit.read_with(cx, |cockpit, _| {
            cockpit.state().session(id).unwrap().permission_mode != PermissionMode::Default
        })
    });
}

fn status(
    shell: &Entity<ade_ui::Shell>,
    cockpit: &Entity<Cockpit>,
    id: SessionId,
    status: AgentStatus,
    cx: &mut VisualTestContext,
) {
    let mut now = cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(id).unwrap())
    });
    now.agent_status = status;
    now.touch();
    now.updated_at += chrono::Duration::milliseconds(5);
    feed(shell, cx, vec![BusEvent::Session(Arc::new(now))]);
}

#[gpui_kit::test]
fn a_message_written_while_the_agent_works_waits_in_the_queue(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let id = start(&cockpit, folder.path(), cx);
    wait_until(cx, "the agent to start", |cx| {
        agent_screen(&shell, id, cx).contains("ready")
    });
    agent_says(&shell, cx, id, PermissionMode::Default);
    speaks(&cockpit, SENDS_NOW, cx);
    status(&shell, &cockpit, id, AgentStatus::Working, cx);

    cx.update(|window, cx| {
        window.click(ids::COMPOSER, cx);
        window.input("then add tests", cx);
        window.press("enter", cx);
    });
    later(cx);
    frame(cx);
    cx.update(|window, _| assert!(window.try_find(ids::QUEUE).is_some()));
    assert!(!agent_screen(&shell, id, cx).contains("then add tests"));

    cx.update(|window, cx| {
        let now = if cx.platform_info().is_mac() {
            "cmd-enter"
        } else {
            "ctrl-enter"
        };
        window.input("stop now", cx);
        window.press(now, cx);
    });
    later(cx);
    frame(cx);
    wait_until(cx, "the urgent message to reach the agent", |cx| {
        agent_screen(&shell, id, cx).contains("stop now")
    });
    assert!(!agent_screen(&shell, id, cx).contains("then add tests"));

    status(&shell, &cockpit, id, AgentStatus::Idle, cx);
    later(cx);
    frame(cx);
    wait_until(cx, "the queued message to reach the agent", |cx| {
        agent_screen(&shell, id, cx).contains("then add tests")
    });
    cx.update(|window, _| assert!(window.try_find(ids::QUEUE).is_none()));
}

#[gpui_kit::test]
fn a_message_written_while_only_subagents_work_goes_out_at_once(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let (shell, cx) = open(cx, None);
    use_fake_agent(&shell, folder.path(), cx);
    let cockpit = cockpit(&shell, cx);
    let id = start(&cockpit, folder.path(), cx);
    wait_until(cx, "the agent to start", |cx| {
        agent_screen(&shell, id, cx).contains("ready")
    });
    agent_says(&shell, cx, id, PermissionMode::Default);
    let mut waiting = cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(id).unwrap())
    });
    waiting.agent_status = AgentStatus::Working;
    waiting.waits_for_subagents = true;
    waiting.touch();
    waiting.updated_at += chrono::Duration::milliseconds(5);
    feed(&shell, cx, vec![BusEvent::Session(Arc::new(waiting))]);

    cx.update(|window, cx| {
        window.click(ids::COMPOSER, cx);
        window.input("and the docs", cx);
        window.press("enter", cx);
    });
    later(cx);
    frame(cx);
    cx.update(|window, _| assert!(window.try_find(ids::QUEUE).is_none()));
    wait_until(cx, "the message to reach the agent", |cx| {
        agent_screen(&shell, id, cx).contains("and the docs")
    });
}
