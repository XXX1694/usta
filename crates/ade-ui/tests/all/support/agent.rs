use std::path::Path;
use std::sync::Arc;

use ade_core::{
    AgentStatus, BusEvent, PermissionMode, Project, SessionId, TaskSession, TraceKind, TracePayload,
};
use ade_ui::Shell;
use ade_ui::cockpit::{Choices, Cockpit};
use ade_ui::terminals::CliVersion;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, VisualTestContext};

use super::{agent_says, agent_screen, cockpit, feed, frame, later, trace, wait_until};

pub const SENDS_NOW: &str = "2.1.358 (Claude Code)";

pub fn speaks(cockpit: &Entity<Cockpit>, version: &str, cx: &mut VisualTestContext) {
    cockpit.update(cx, |cockpit, cx| {
        cockpit.terminals().update(cx, |terminals, _| {
            terminals.use_claude_version(CliVersion::parse(version));
        });
    });
}

pub fn at_once(cx: &mut VisualTestContext) -> &'static str {
    match cx.update(|_, cx| cx.platform_info().is_mac()) {
        true => "cmd-enter",
        false => "ctrl-enter",
    }
}

pub fn start(cockpit: &Entity<Cockpit>, folder: &Path, cx: &mut VisualTestContext) -> SessionId {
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

pub fn ready(
    shell: &Entity<Shell>,
    folder: &Path,
    cx: &mut VisualTestContext,
) -> (Entity<Cockpit>, SessionId) {
    let cockpit = cockpit(shell, cx);
    let id = start(&cockpit, folder, cx);
    wait_until(cx, "the agent to start", |cx| {
        agent_screen(shell, id, cx).contains("ready")
    });
    agent_says(shell, cx, id, PermissionMode::Default);
    (cockpit, id)
}

pub fn status(
    shell: &Entity<Shell>,
    id: SessionId,
    status: AgentStatus,
    cx: &mut VisualTestContext,
) {
    let cockpit = cockpit(shell, cx);
    let mut now = cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(id).unwrap())
    });
    now.agent_status = status;
    now.touch();
    now.updated_at += chrono::Duration::milliseconds(5);
    feed(shell, cx, vec![BusEvent::Session(Arc::new(now))]);
}

pub fn permission(shell: &Entity<Shell>, id: SessionId, cx: &mut VisualTestContext) {
    let cockpit = cockpit(shell, cx);
    let session = cockpit.read_with(cx, |cockpit, _| {
        TaskSession::clone(cockpit.state().session(id).unwrap())
    });
    let card = trace(&session, TraceKind::Permission, "Bash asks to use rm").with_payload(
        TracePayload::Permission {
            request_id: "permission-1".to_owned(),
            tool: "Bash".to_owned(),
            detail: "rm -r build".to_owned(),
            asked: None,
            decision: None,
            settled: None,
        },
    );
    feed(shell, cx, vec![BusEvent::Trace(Arc::new(card))]);
}

pub fn write(cx: &mut VisualTestContext, text: &str, keys: &str) {
    cx.update(|window, cx| {
        window.click(ade_ui::ids::COMPOSER, cx);
        window.input(text, cx);
        if !keys.is_empty() {
            window.press(keys, cx);
        }
    });
    settle(cx);
}

pub fn settle(cx: &mut VisualTestContext) {
    later(cx);
    frame(cx);
}

pub fn written(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> String {
    shell.read_with(cx, |shell, cx| {
        shell
            .session()
            .read(cx)
            .composer()
            .read(cx)
            .value()
            .to_string()
    })
}
