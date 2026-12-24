#![cfg(unix)]

use std::path::Path;
use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, GateStatus, PermissionDecision, ProjectId, TaskSession, TraceKind,
    UserReply,
};
use ade_project::{Approvals, Check, Gates};
use serde_json::{Value, json};

use crate::support::{Rig, bash, by, fixture, report, rig, subagent, waiting_card};

const A: &str = "a0000000000000001";
const B: &str = "a0000000000000002";

async fn with_a_failing_check(rig: &mut Rig, folder: &Path) {
    with_a_check(rig, folder, "echo no; exit 1").await;
}

async fn with_a_check(rig: &mut Rig, folder: &Path, command: &str) {
    let project = ProjectId::new();
    Approvals::at(rig.home.path())
        .approve(project, &Gates::of([Check::new("lint", command)]))
        .unwrap();
    let mut session = TaskSession::clone(&rig.session);
    session.project_id = Some(project);
    session.project_root = folder.to_path_buf();
    session.touch();
    session.updated_at += Duration::from_millis(5);
    rig.bus.publish_session(session);
    rig.quiet().await;
}

fn checked(rig: &Rig) -> bool {
    rig.rows()
        .iter()
        .any(|row| row.kind == TraceKind::GateCheck)
}

fn statuses(rig: &Rig) -> Vec<AgentStatus> {
    let mut found: Vec<AgentStatus> = rig
        .seen
        .iter()
        .filter_map(|event| match event {
            BusEvent::Session(session) => Some(session.agent_status),
            _ => None,
        })
        .collect();
    found.dedup();
    found
}

#[tokio::test(flavor = "multi_thread")]
async fn while_subagents_work_nothing_is_checked_and_the_session_stays_working() {
    let mut rig = rig().await;
    let folder = tempfile::tempdir().unwrap();
    with_a_failing_check(&mut rig, folder.path()).await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Split the work" }))
        .await;
    rig.seen.clear();

    let (status, stopped) = rig
        .stops("Both are on it.", &[subagent(A), subagent(B)])
        .await;
    assert_eq!(status, 204);
    assert!(!checked(&rig));
    assert_eq!(stopped.gate_status, GateStatus::NotRun);
    assert_eq!(stopped.agent_status, AgentStatus::Working);
    assert!(!stopped.main_agent_works());
    assert_eq!(stopped.activity.as_deref(), Some("2 subagents working"));

    let moved = rig
        .told("PreToolUse", by(A, bash("toolu_a", "make all")))
        .await;
    assert_eq!(moved.activity.as_deref(), Some("2 subagents working"));

    let left = rig.told("SubagentStop", by(A, json!({}))).await;
    assert_eq!(left.activity.as_deref(), Some("1 subagent working"));
    let reading = rig.told("UserPromptSubmit", report(A)).await;
    assert!(reading.main_agent_works());
    let (status, _) = rig.stops("One is back.", &[subagent(B)]).await;
    assert_eq!(status, 204);
    assert!(!checked(&rig));

    rig.told("SubagentStop", by(B, json!({}))).await;
    rig.told("UserPromptSubmit", report(B)).await;
    assert_eq!(statuses(&rig), [AgentStatus::Working]);

    let (status, _) = rig.stops("All done.", &[]).await;
    assert_eq!(status, 200);
    assert!(checked(&rig));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_shell_or_a_monitor_left_running_does_not_hold_the_session() {
    let mut rig = rig().await;
    let folder = tempfile::tempdir().unwrap();
    with_a_failing_check(&mut rig, folder.path()).await;
    let left = [
        json!({ "id": "b1", "type": "shell", "status": "running", "command": "npm run dev" }),
        json!({ "id": "m1", "type": "monitor", "status": "running" }),
        json!({ "id": "t1", "type": "subagent", "status": "completed" }),
        json!("a shape of a later version"),
    ];
    let (status, rests) = rig.stops("The server is up.", &left).await;
    assert_eq!(status, 200);
    assert_eq!(rests.commands_left_running, 2, "it is told all the same");
    assert!(checked(&rig));

    let ended = json!({ "id": "b1", "type": "shell", "status": "killed" });
    let (_, rests) = rig.stops("The server is down.", &[ended]).await;
    assert_eq!(rests.commands_left_running, 0);
    let (_, rests) = rig.stops("It is up again.", &left).await;
    assert_eq!(rests.commands_left_running, 2);
    rig.told("SessionStart", json!({ "source": "resume" }))
        .await;
    let (_, rests) = rig.stops("Hello again.", &[]).await;
    assert_eq!(rests.commands_left_running, 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_command_left_running_is_known_without_a_stop() {
    let ends = [
        ("Interrupt", json!({ "source": "user" })),
        ("StopFailure", json!({ "error": "rate_limit" })),
    ];
    for (event, extra) in ends {
        let mut rig = rig().await;
        rig.told("UserPromptSubmit", json!({ "prompt": "Start the server" }))
            .await;
        for (id, task) in [("toolu_1", json!("b1")), ("toolu_2", json!(null))] {
            let mut call = bash(id, "npm run dev");
            rig.told("PreToolUse", call.clone()).await;
            call["tool_response"] = json!({ "stdout": "", "backgroundTaskId": task });
            rig.told("PostToolUse", call).await;
        }
        let rests = rig.told(event, extra).await;
        assert_ne!(rests.agent_status, AgentStatus::Working, "{event}");
        assert_eq!(rests.commands_left_running, 1, "{event}");
        let gone = rig.told("SessionEnd", json!({ "reason": "other" })).await;
        assert_eq!(
            gone.commands_left_running, 0,
            "{event}: it went with Claude"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_subagent_that_vanished_is_forgotten_at_the_next_stop() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Split the work" }))
        .await;
    rig.told("SubagentStart", by(A, json!({}))).await;
    rig.told("PreToolUse", by(A, bash("toolu_a", "make all")))
        .await;
    let (_, waiting) = rig.stops("It is on it.", &[subagent(A)]).await;
    assert_eq!(waiting.agent_status, AgentStatus::Working);

    rig.told("UserPromptSubmit", json!({ "prompt": "Is it alive?" }))
        .await;
    let (_, rested) = rig.stops("No, it is gone.", &[]).await;
    assert_eq!(rested.agent_status, AgentStatus::Idle);
    assert_eq!(rested.activity.as_deref(), Some("No, it is gone."));
    assert!(rig.rows().iter().all(|row| !row.is_running()));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_recorded_background_subagent_leaves_a_calm_timeline() {
    let mut rig = rig().await;
    let mut held = Vec::new();
    let steps = fixture("background_subagent.jsonl");
    let last = steps.len() - 1;
    for (at, step) in steps.into_iter().enumerate() {
        let path = rig.path(&step);
        let body: Value = step.body;
        if step.event == "PermissionRequest" {
            held.push(rig.open(&path, &body.to_string()).await);
            let card = rig.until("the card", waiting_card).await;
            assert_eq!(card.agent, "general-purpose");
            let ade_core::TracePayload::Permission { request_id, .. } = card.payload else {
                panic!("not a permission card");
            };
            rig.bus.publish_reply(UserReply::Permission {
                session_id: rig.session.id,
                request_id,
                decision: PermissionDecision::Deny,
                reason: None,
            });
        } else {
            assert_eq!(rig.send(&path, &body.to_string()).await.0, 204);
        }
        rig.quiet().await;
        if at < last && at > 0 {
            let session = rig.latest_session();
            let resting = session.agent_status == AgentStatus::Idle;
            assert_eq!(resting, at + 1 == last, "{} {at}", step.event);
        }
    }

    let rows: Vec<(TraceKind, String, String)> = rig
        .rows()
        .into_iter()
        .map(|row| (row.kind, row.agent, row.summary))
        .collect();
    let kinds: Vec<(TraceKind, &str)> = rows
        .iter()
        .map(|(kind, agent, _)| (*kind, agent.as_str()))
        .collect();
    assert_eq!(
        kinds,
        [
            (TraceKind::Prompt, "claude"),
            (TraceKind::Subagent, "claude"),
            (TraceKind::Command, "claude"),
            (TraceKind::Message, "claude"),
            (TraceKind::Command, "general-purpose"),
            (TraceKind::Permission, "general-purpose"),
            (TraceKind::ToolCall, "general-purpose"),
            (TraceKind::Permission, "general-purpose"),
            (TraceKind::Subagent, "general-purpose"),
            (TraceKind::Message, "claude"),
        ]
    );
    assert_eq!(
        rows[8].2,
        "Agent \"Sleep, write done file, add sub()\" finished"
    );
    assert!(rig.rows().iter().all(|row| !row.is_running()));
    assert!(
        rig.latest_session()
            .title
            .starts_with("Do exactly this and nothing else.")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_conversation_closed_over_working_subagents_rests() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Split the work" }))
        .await;
    rig.stops("It is on it.", &[subagent(A)]).await;
    let closed = rig.told("SessionEnd", json!({ "reason": "clear" })).await;
    assert_eq!(closed.agent_status, AgentStatus::Idle);
    assert!(!closed.waits_for_subagents);
    let fresh = rig.told("SessionStart", json!({ "source": "clear" })).await;
    assert_eq!(fresh.activity.as_deref(), Some("Conversation cleared"));
}

fn of_kind(kind: &str, status: &str) -> Value {
    let mut task = subagent(A);
    task["type"] = kind.into();
    task["status"] = status.into();
    task
}

#[tokio::test(flavor = "multi_thread")]
async fn nothing_is_checked_while_a_task_is_not_known_to_be_finished() {
    let folder = tempfile::tempdir().unwrap();
    for (kind, status) in [
        ("subagent", "pending"),
        ("subagent", "queued"),
        ("subagent", "in_progress"),
        ("subagent", "idle"),
        ("subagent", "a word of a later version"),
        ("workflow", "paused"),
        ("teammate", "running"),
        ("remote agent", "running"),
    ] {
        let mut rig = rig().await;
        with_a_failing_check(&mut rig, folder.path()).await;
        let (answered, session) = rig.stops("On it.", &[of_kind(kind, status)]).await;
        assert_eq!(answered, 204, "{kind} {status}");
        assert!(!checked(&rig), "{kind} {status}");
        assert_eq!(
            session.agent_status,
            AgentStatus::Working,
            "{kind} {status}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn what_is_finished_or_idle_does_not_hold_the_session() {
    let folder = tempfile::tempdir().unwrap();
    for (kind, status) in [
        ("subagent", "failed"),
        ("subagent", "Killed"),
        ("workflow", "timed_out"),
        ("teammate", "idle"),
        ("teammate", "stopped"),
    ] {
        let mut rig = rig().await;
        with_a_failing_check(&mut rig, folder.path()).await;
        let (answered, _) = rig.stops("Done.", &[of_kind(kind, status)]).await;
        assert_eq!(answered, 200, "{kind} {status}");
        assert!(checked(&rig), "{kind} {status}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_pass_of_an_earlier_turn_is_not_shown_for_one_that_was_not_checked() {
    let mut rig = rig().await;
    let folder = tempfile::tempdir().unwrap();
    with_a_check(&mut rig, folder.path(), "true").await;
    let (_, passed) = rig.stops("Done.", &[]).await;
    assert_eq!(passed.gate_status, GateStatus::Passed);

    let next = rig
        .told("UserPromptSubmit", json!({ "prompt": "Split the work" }))
        .await;
    assert_eq!(next.gate_status, GateStatus::Passed);
    let (_, unchecked) = rig.stops("They are on it.", &[subagent(A)]).await;
    assert_eq!(unchecked.gate_status, GateStatus::NotRun);
}
