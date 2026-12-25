use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use ade_bridge::Forwarder;
use ade_core::{AgentKind, AgentStatus, Project, SessionId, Store, TraceKind, TracePayload};
use ade_ui::cockpit::{Choices, Link};
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use crate::support::stored::{Stand, stand_at_a_host, the_next_window};
use crate::support::{agent_screen, open_session, use_fake_agent, wait_until};

const CONVERSATION: &str = "6020c294-1a2b-4c3d-8e9f-001122334455";

fn hook(data: &Path, session: SessionId, event: &str, mut extra: Value) {
    extra["hook_event_name"] = event.into();
    extra["session_id"] = CONVERSATION.into();
    extra["cwd"] = "/work/shop".into();
    extra["permission_mode"] = "default".into();
    let mut child = Command::new(Forwarder::at(data).script)
        .args(["notify", event])
        .env("USTA_SESSION", session.to_string())
        .stdin(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(extra.to_string().as_bytes()).unwrap();
    drop(stdin);
    assert!(child.wait().unwrap().success());
}

fn status(stand: &Stand, id: SessionId, cx: &mut VisualTestContext) -> Option<AgentStatus> {
    stand.cockpit.read_with(cx, |cockpit, _| {
        let known = cockpit.state().session(id)?;
        Some(known.agent_status)
    })
}

fn begins_a_turn(stand: &Stand, cx: &mut VisualTestContext) -> SessionId {
    let folder = stand.folder.path().to_owned();
    let id = cx.update(|window, cx| {
        stand.cockpit.update(cx, |cockpit, cx| {
            let project = cockpit.register_project(Project::new("shop", folder), cx);
            let choices = Choices::default().of(AgentKind::Claude);
            cockpit.start_session(project, choices, window, cx).unwrap()
        })
    });
    let terminals = stand.cockpit.read_with(cx, |it, _| it.terminals().clone());
    wait_until(cx, "the agent to run", |cx| {
        terminals.read_with(cx, |terminals, cx| terminals.running_in(id, cx) == 1)
    });
    let reads = Store::open(&stand.file()).unwrap();
    wait_until(cx, "the host to know the session", |_| {
        reads.session(id).unwrap().is_some()
    });
    let prompt = json!({ "prompt": "Count the ships" });
    hook(&stand.data(), id, "UserPromptSubmit", prompt);
    wait_until(cx, "the turn to begin", |cx| {
        status(stand, id, cx) == Some(AgentStatus::Working)
    });
    id
}

fn said(stand: &Stand, id: SessionId, cx: &mut VisualTestContext) -> Vec<String> {
    stand.cockpit.read_with(cx, |cockpit, _| {
        let Some(timeline) = cockpit.state().timeline(id) else {
            return Vec::new();
        };
        let commands = timeline.told_events();
        let commands = commands.filter(|row| row.kind == TraceKind::Command);
        commands
            .filter_map(|row| match &row.payload {
                TracePayload::Command { command, .. } => Some(command.clone()),
                _ => None,
            })
            .collect()
    })
}

#[gpui_kit::test]
fn a_turn_goes_on_without_a_window_and_the_next_one_shows_all_of_it(cx: &mut TestAppContext) {
    let (stand, cx) = stand_at_a_host(cx);
    let shell: Entity<_> = stand.shell.clone();
    let agent = stand.folder.path().join("agent");
    std::fs::create_dir(&agent).unwrap();
    use_fake_agent(&shell, &agent, cx);
    stand.opens(cx);
    let id = begins_a_turn(&stand, cx);

    let (stand, cx) = the_next_window(stand, cx);
    let runs = |number: usize| {
        let command = format!("make ship-{number}");
        json!({
            "tool_name": "Bash",
            "tool_use_id": format!("toolu_{number}"),
            "tool_input": { "command": command },
        })
    };
    for number in 0..20 {
        hook(&stand.data(), id, "PreToolUse", runs(number));
        let mut done = runs(number);
        done["tool_response"] = json!({ "stdout": "sailed", "stderr": "" });
        hook(&stand.data(), id, "PostToolUse", done);
    }

    stand.opens(cx);
    open_session(&stand.shell, cx, id);
    wait_until(cx, "the whole turn to be shown", |cx| {
        said(&stand, id, cx).len() == 20
    });
    let expected: Vec<String> = (0..20)
        .map(|number| format!("make ship-{number}"))
        .collect();
    assert_eq!(said(&stand, id, cx), expected, "each once and in order");
    assert_eq!(status(&stand, id, cx), Some(AgentStatus::Working));
    wait_until(cx, "the session to be heard of", |cx| {
        stand.cockpit.read_with(cx, |cockpit, _| {
            let known = cockpit.state().session(id).unwrap();
            cockpit.agent_link(known) == Link::Heard
        })
    });
    wait_until(cx, "the agent's terminal to be back", |cx| {
        agent_screen(&stand.shell, id, cx).contains("ready")
    });
    let terminals = stand.cockpit.read_with(cx, |it, _| it.terminals().clone());
    terminals.update(cx, |terminals, cx| {
        let view = terminals.agent(id).unwrap().view.clone();
        view.update(cx, |view, cx| view.type_text("still you", cx));
    });
    wait_until(cx, "the same agent to answer", |cx| {
        agent_screen(&stand.shell, id, cx).contains("still you")
    });
    assert_eq!(status(&stand, id, cx), Some(AgentStatus::Working));

    hook(
        &stand.data(),
        id,
        "Stop",
        json!({ "last_assistant_message": "Twenty" }),
    );
    let reads = Store::open(&stand.file()).unwrap();
    wait_until(cx, "the turn to end", |_| {
        let known = reads.session(id).unwrap().unwrap();
        known.agent_status != AgentStatus::Working
    });
}
