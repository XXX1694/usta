use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use ade_bridge::{Bridge, Forwarder};
use ade_core::{
    BusEvent, BusQueue, EventId, SessionId, Stage, Store, TaskSession, ToolStatus, TraceEvent,
    TraceKind, TracePayload,
};
use ade_ui::hearing::{self, Ear, Heard, Hears};
use gpui_kit::{TestAppContext, VisualTestContext};
use serde_json::{Value, json};

use crate::support::stored::{Stand, stand};
use crate::support::wait_until;

fn left_by_the_last_usta(file: &Path) -> (SessionId, EventId) {
    let session = TaskSession::new("Port it", "", "/work/harbor");
    let said = json!({ "isAsync": true, "status": "async_launched", "agentId": "a1" });
    let launch = TraceEvent::new(
        session.id,
        Stage::Direct,
        "claude",
        TraceKind::Subagent,
        "Port one",
    )
    .with_payload(TracePayload::Tool {
        tool: "Agent".to_owned(),
        input: json!({ "description": "Port one", "run_in_background": true }),
        output: Some(said.to_string()),
        status: ToolStatus::Completed,
    });
    let store = Store::open(file).unwrap();
    store.upsert_session(&session).unwrap();
    store.upsert_trace_event(&launch).unwrap();
    (session.id, launch.id)
}

fn hears(home: &Path, session: SessionId, event: &str, mut body: Value) {
    body["hook_event_name"] = event.into();
    body["session_id"] = "6020c294-1a2b-4c3d-8e9f-001122334455".into();
    body["cwd"] = "/work/harbor".into();
    let mut hook = Command::new(Forwarder::at(home).script)
        .args(["notify", event])
        .env("USTA_SESSION", session.to_string())
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = hook.stdin.take().unwrap();
    stdin.write_all(body.to_string().as_bytes()).unwrap();
    drop(stdin);
    assert!(hook.wait().unwrap().success());
}

fn steps_of(stand: &Stand) -> BusQueue {
    stand.bus.queue(|event| match event {
        BusEvent::Trace(row) => row.summary.contains("make build"),
        _ => false,
    })
}

fn listens(stand: &Stand) -> (Bridge, BusQueue) {
    let home = stand.folder.path();
    let started = Bridge::start_with(home, stand.bus.clone(), "/bin/sh");
    let bridge = stand.runtime.block_on(started).unwrap();
    (bridge, steps_of(stand))
}

fn the_woken_one_builds(
    stand: &Stand,
    session: SessionId,
    mut steps: BusQueue,
    cx: &mut VisualTestContext,
) -> Option<EventId> {
    let home = stand.folder.path();
    hears(
        home,
        session,
        "UserPromptSubmit",
        json!({ "prompt": "Now build it" }),
    );
    let builds = json!({
        "tool_name": "Bash", "tool_use_id": "toolu_x",
        "tool_input": { "command": "make build" },
        "agent_id": "a1", "agent_type": "general-purpose",
    });
    hears(home, session, "PreToolUse", builds);
    let mut step = None;
    wait_until(cx, "the step of the woken agent", |_| {
        step = steps.try_recv();
        step.is_some()
    });
    match step {
        Some(BusEvent::Trace(row)) => row.parent_id,
        _ => None,
    }
}

#[gpui_kit::test]
fn the_agents_recall_their_crew_from_the_history_the_window_opens(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    let (session, launch) = left_by_the_last_usta(&stand.file());
    let (bridge, steps) = listens(&stand);
    let recalls = bridge.recalls();
    stand
        .cockpit
        .update(cx, |cockpit, _| cockpit.agents_recall(recalls));

    stand.opens(cx);

    let under = the_woken_one_builds(&stand, session, steps, cx);
    assert_eq!(under, Some(launch));
}

#[gpui_kit::test]
fn agents_that_are_heard_after_the_history_opened_recall_it_too(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    let (session, launch) = left_by_the_last_usta(&stand.file());
    let (bridge, steps) = listens(&stand);
    stand.opens(cx);

    let recalls = bridge.recalls();
    stand
        .cockpit
        .update(cx, |cockpit, _| cockpit.agents_recall(recalls));

    let under = the_woken_one_builds(&stand, session, steps, cx);
    assert_eq!(under, Some(launch));
}

#[gpui_kit::test]
fn the_bridge_the_window_settles_is_given_its_history(cx: &mut TestAppContext) {
    let (stand, cx) = stand(cx);
    let (session, launch) = left_by_the_last_usta(&stand.file());
    let home = stand.folder.path().to_path_buf();
    let ear = Ear::new(stand.runtime.handle(), stand.bus.clone(), home.clone());
    let (steps, heard) = (steps_of(&stand), Heard::default());
    let bridge = stand.runtime.block_on(ear.listen());
    cx.update(|_, cx| hearing::settle(&stand.cockpit, bridge.map(Hears::from), ear, &heard, cx));
    let endpoint = Forwarder::at(&home).endpoint;
    wait_until(cx, "the agents to be let in", |_| endpoint.exists());

    stand.opens(cx);

    let under = the_woken_one_builds(&stand, session, steps, cx);
    assert_eq!(under, Some(launch));
}
