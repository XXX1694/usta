#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;

use ade_core::{AgentKind, PermissionMode, Project, SessionId};
use ade_ui::cockpit::Cockpit;
use ade_ui::{ids, shortcuts};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};

use support::{agent_says, agent_screen, cockpit, frame, later, open, use_fake_agent, wait_until};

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
        agent_screen(&shell, id, cx).contains("/model fable")
    });

    press(cx, "cmd-shift-m");
    wait_until(cx, "the mode to change", |cx| {
        cockpit.read_with(cx, |cockpit, _| {
            cockpit.state().session(id).unwrap().permission_mode != PermissionMode::Default
        })
    });
}
