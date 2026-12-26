use std::io::Write as _;
use std::path::Path;
use std::process::{Child, Command, Stdio};

use ade_bridge::Forwarder;
use ade_core::{AgentKind, AgentStatus, Project, SessionId, Store, TraceKind, TracePayload};
use ade_ui::cockpit::{Choices, Link};
use ade_ui::ids;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use crate::support::stored::{Stand, stand_at_a_host, the_next_window};
use crate::support::wakeups::let_cards_rest;
use crate::support::{agent_screen, open_session, use_fake_agent, wait_until};

const CONVERSATION: &str = "6020c294-1a2b-4c3d-8e9f-001122334455";

fn asks(data: &Path, session: SessionId, mode: &str, event: &str, mut extra: Value) -> Child {
    extra["hook_event_name"] = event.into();
    extra["session_id"] = CONVERSATION.into();
    extra["cwd"] = "/work/shop".into();
    extra["permission_mode"] = "default".into();
    let mut child = Command::new(Forwarder::at(data).script)
        .args([mode, event])
        .env("USTA_SESSION", session.to_string())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(extra.to_string().as_bytes()).unwrap();
    child
}

fn hook(data: &Path, session: SessionId, event: &str, extra: Value) {
    let mut child = asks(data, session, "notify", event, extra);
    assert!(child.wait().unwrap().success());
}

fn runs(number: usize) -> Value {
    json!({
        "tool_name": "Bash",
        "tool_use_id": format!("toolu_{number}"),
        "tool_input": { "command": format!("make ship-{number}") },
    })
}

fn sails(stand: &Stand, id: SessionId, number: usize) {
    hook(&stand.data(), id, "PreToolUse", runs(number));
    let mut done = runs(number);
    done["tool_response"] = json!({ "stdout": "sailed", "stderr": "" });
    hook(&stand.data(), id, "PostToolUse", done);
}

fn status(stand: &Stand, id: SessionId, cx: &mut VisualTestContext) -> Option<AgentStatus> {
    stand.cockpit.read_with(cx, |cockpit, _| {
        let known = cockpit.state().session(id)?;
        Some(known.agent_status)
    })
}

pub fn starts_an_agent(stand: &Stand, cx: &mut VisualTestContext) -> SessionId {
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
    id
}

pub fn begins_a_turn(stand: &Stand, cx: &mut VisualTestContext) -> SessionId {
    let id = starts_an_agent(stand, cx);
    let prompt = json!({ "prompt": "Count the ships" });
    hook(&stand.data(), id, "UserPromptSubmit", prompt);
    wait_until(cx, "the turn to begin", |cx| {
        status(stand, id, cx) == Some(AgentStatus::Working)
    });
    id
}

pub fn ends_its_turn(stand: &Stand, id: SessionId, cx: &mut VisualTestContext) {
    let last = json!({ "last_assistant_message": "Twelve ships" });
    hook(&stand.data(), id, "Stop", last);
    wait_until(cx, "the turn to end", |cx| {
        status(stand, id, cx) == Some(AgentStatus::Idle)
    });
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
    for number in 0..20 {
        sails(&stand, id, number);
    }

    stand.opens(cx);
    sails(&stand, id, 20);
    wait_until(cx, "the newest step to come", |cx| {
        !said(&stand, id, cx).is_empty()
    });
    open_session(&stand.shell, cx, id);
    wait_until(cx, "the whole turn to be shown", |cx| {
        said(&stand, id, cx).len() == 21
    });
    let expected: Vec<String> = (0..21)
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

#[gpui_kit::test]
fn a_card_asked_without_a_window_waits_and_is_answered_in_the_next_one(cx: &mut TestAppContext) {
    let (stand, cx) = stand_at_a_host(cx);
    let agent = stand.folder.path().join("agent");
    std::fs::create_dir(&agent).unwrap();
    use_fake_agent(&stand.shell, &agent, cx);
    stand.opens(cx);
    let id = begins_a_turn(&stand, cx);
    let (stand, cx) = the_next_window(stand, cx);
    sails(&stand, id, 0);
    let secret = json!({
        "tool_name": "Bash",
        "tool_input": { "command": "make harbour" },
    });
    let asked = asks(&stand.data(), id, "ask", "PermissionRequest", secret);
    let reads = Store::open(&stand.file()).unwrap();
    wait_until(cx, "the host to know the question", |_| {
        let known = reads.session(id).unwrap().unwrap();
        known.agent_status == AgentStatus::NeedsYou
    });

    stand.opens(cx);
    let waiting = |cx: &mut VisualTestContext| {
        stand.cockpit.read_with(cx, |cockpit, _| {
            let timeline = cockpit.state().timeline(id)?;
            let card = timeline.told_events().find(|row| row.awaits_user())?;
            Some((card.id, card.payload.clone()))
        })
    };
    wait_until(
        cx,
        "the card to be told before the session is opened",
        |cx| waiting(cx).is_some(),
    );
    open_session(&stand.shell, cx, id);
    wait_until(cx, "what was before to be read as well", |cx| {
        said(&stand, id, cx).len() == 1
    });
    let (card, payload) = waiting(cx).unwrap();
    assert!(
        matches!(&payload, TracePayload::Permission { detail, .. } if detail == "make harbour"),
        "{payload:?}"
    );
    let_cards_rest(cx);
    cx.update(|window, cx| window.click(ids::permission_action(card, "allow"), cx));
    let answer = String::from_utf8(asked.wait_with_output().unwrap().stdout).unwrap();
    assert!(answer.contains("\"allow\""), "{answer}");
    wait_until(cx, "the card to be settled", |cx| waiting(cx).is_none());
}
