#![cfg(unix)]

use std::time::Duration;

use ade_core::{AgentStatus, BusEvent, Cause, Effort, GateStatus, ProjectId, TaskSession, Trouble};
use ade_project::{Approvals, Check, Gates};
use serde_json::{Value, json};
use tokio::net::TcpStream;

use crate::support::{self, Rig, rig};

fn payload(event: &str, extra: Value) -> String {
    let mut body = json!({
        "hook_event_name": event,
        "session_id": "6020c294-1a2b-4c3d-8e9f-001122334455",
        "cwd": "/work/harbor_app",
        "permission_mode": "default",
    });
    let fields = body.as_object_mut().unwrap();
    for (key, value) in extra.as_object().unwrap() {
        fields.insert(key.clone(), value.clone());
    }
    body.to_string()
}

async fn told(rig: &mut Rig, event: &str, extra: Value) -> TaskSession {
    let (status, _) = rig
        .send(&format!("/notify/{event}"), &payload(event, extra))
        .await;
    assert_eq!(status, 204);
    rig.quiet().await;
    rig.latest_session()
}

async fn heard(rig: &mut Rig, change: impl FnOnce(&mut TaskSession)) -> TaskSession {
    let mut session = match rig.seen.is_empty() {
        true => rig.session.clone(),
        false => rig.latest_session(),
    };
    change(&mut session);
    session.touch();
    session.updated_at += Duration::from_millis(5);
    rig.bus.publish_session(session);
    rig.quiet().await;
    rig.latest_session()
}

async fn checking(rig: &mut Rig, folder: &std::path::Path) -> TcpStream {
    let project = ProjectId::new();
    Approvals::at(rig.home.path())
        .approve(project, &Gates::of([Check::new("slow", "sleep 30")]))
        .unwrap();
    heard(rig, |session| {
        session.project_id = Some(project);
        session.project_root = folder.to_path_buf();
    })
    .await;
    let waiting = rig
        .open(
            "/ask/Stop",
            &payload("Stop", json!({ "last_assistant_message": "Done." })),
        )
        .await;
    rig.until("the check to start", |event| match event {
        BusEvent::Session(session) if session.gate_status == GateStatus::Running => Some(()),
        _ => None,
    })
    .await;
    waiting
}

#[tokio::test(flavor = "multi_thread")]
async fn checks_that_are_dropped_do_not_look_like_running_ones() {
    let folder = tempfile::tempdir().unwrap();
    for (event, extra, status) in [
        ("Interrupt", json!({}), AgentStatus::Idle),
        (
            "UserPromptSubmit",
            json!({ "prompt": "do this instead" }),
            AgentStatus::Working,
        ),
        (
            "SessionEnd",
            json!({ "reason": "other" }),
            AgentStatus::Idle,
        ),
    ] {
        let mut rig = rig().await;
        let _waiting = checking(&mut rig, folder.path()).await;
        let after = told(&mut rig, event, extra).await;
        assert_eq!(after.gate_status, GateStatus::NotRun, "{event}");
        assert_eq!(after.agent_status, status, "{event}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_session_that_ends_takes_its_checks_with_it() {
    let folder = tempfile::tempdir().unwrap();
    let mut rig = rig().await;
    let _waiting = checking(&mut rig, folder.path()).await;

    let ended = heard(&mut rig, |session| session.agent_status = AgentStatus::Done).await;

    assert_eq!(ended.agent_status, AgentStatus::Done);
    assert_eq!(ended.gate_status, GateStatus::NotRun);
    assert!(rig.rows().iter().all(|row| !row.is_running()));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_late_hook_does_not_wake_a_session_that_ended() {
    let mut rig = rig().await;
    told(&mut rig, "UserPromptSubmit", json!({ "prompt": "tidy up" })).await;
    heard(&mut rig, |session| {
        session.agent_status = AgentStatus::Failed
    })
    .await;

    let bash = json!({
        "tool_name": "Bash", "tool_use_id": "toolu_late",
        "tool_input": { "command": "ls" }, "tool_response": { "stdout": "" },
    });
    for (event, extra) in [
        ("PreToolUse", bash.clone()),
        ("PostToolUse", bash),
        ("PreCompact", json!({ "trigger": "auto" })),
        (
            "Notification",
            json!({ "message": "Which store?", "notification_type": "agent_needs_input" }),
        ),
        (
            "StopFailure",
            json!({ "error": "overloaded", "error_details": null }),
        ),
    ] {
        let after = told(&mut rig, event, extra).await;
        assert_eq!(after.agent_status, AgentStatus::Failed, "{event}");
        assert_eq!(after.attention, None, "{event}");
    }

    let again = told(&mut rig, "UserPromptSubmit", json!({ "prompt": "go on" })).await;
    assert_eq!(
        again.agent_status,
        AgentStatus::Working,
        "a prompt is proof that an agent runs in this session again"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_agent_that_exits_beside_its_last_hook_stays_ended() {
    let mut rig = rig().await;
    told(&mut rig, "UserPromptSubmit", json!({ "prompt": "tidy up" })).await;
    let last = told(&mut rig, "SessionEnd", json!({ "reason": "other" })).await;
    assert_eq!(last.agent_status, AgentStatus::Idle);

    let mut exited = last.clone();
    exited.agent_status = AgentStatus::Done;
    exited.activity = Some("The agent exited".to_owned());
    exited.updated_at -= Duration::from_millis(1);
    rig.bus.publish_session(exited);
    rig.quiet().await;

    let ended = rig.latest_session();
    assert_eq!(ended.agent_status, AgentStatus::Done);
    assert_eq!(ended.activity.as_deref(), Some("The agent exited"));
    assert!(ended.updated_at > last.updated_at);

    let late = told(&mut rig, "PostCompact", json!({})).await;
    assert_eq!(late.agent_status, AgentStatus::Done);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_old_copy_of_a_running_session_changes_nothing() {
    let mut rig = rig().await;
    let now = told(&mut rig, "UserPromptSubmit", json!({ "prompt": "tidy up" })).await;
    let mut old = now.clone();
    old.agent_status = AgentStatus::Idle;
    old.title = "Something else".to_owned();
    old.updated_at -= Duration::from_millis(1);
    rig.bus.publish_session(old);
    let after = told(&mut rig, "PreToolUse", support::bash("toolu_ls", "ls")).await;
    assert_eq!(after.agent_status, AgentStatus::Working);
    assert_eq!(after.title, now.title);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_session_begun_anew_lives_though_its_end_was_learned_late() {
    let mut rig = rig().await;
    let last = told(&mut rig, "SessionEnd", json!({ "reason": "other" })).await;

    let mut ended = last.clone();
    ended.agent_status = AgentStatus::Failed;
    ended.trouble = Some(Trouble::new(Cause::ConversationGone));
    ended.updated_at -= Duration::from_millis(2);
    let mut anew = ended.clone();
    anew.agent_status = AgentStatus::Idle;
    anew.trouble = None;
    anew.updated_at += Duration::from_millis(1);
    rig.bus.publish_session(ended);
    rig.bus.publish_session(anew);

    let begun = told(&mut rig, "SessionStart", json!({ "source": "startup" })).await;
    assert_eq!(begun.agent_status, AgentStatus::Idle);
    assert_eq!(begun.trouble, None);
    assert!(begun.heard_at > last.heard_at);
}

#[tokio::test(flavor = "multi_thread")]
async fn what_the_bridge_said_of_an_end_does_not_end_the_session_begun_anew() {
    let mut rig = rig().await;
    let last = told(&mut rig, "SessionEnd", json!({ "reason": "other" })).await;

    let mut ended = last.clone();
    ended.agent_status = AgentStatus::Failed;
    ended.trouble = Some(Trouble::new(Cause::ConversationGone));
    ended.updated_at -= Duration::from_millis(1);
    let mut anew = ended.clone();
    anew.agent_status = AgentStatus::Idle;
    anew.trouble = None;
    anew.updated_at += Duration::from_secs(5);
    rig.bus.publish_session(ended);
    rig.bus.publish_session(anew);
    rig.quiet().await;

    let begun = told(&mut rig, "SessionStart", json!({ "source": "startup" })).await;
    assert_eq!(begun.agent_status, AgentStatus::Idle);
    assert_eq!(begun.trouble, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_change_of_the_window_in_the_same_millisecond_keeps_what_the_bridge_heard() {
    let mut rig = rig().await;
    let begun = told(&mut rig, "SessionStart", json!({ "source": "startup" })).await;
    assert!(begun.heard_at.is_some());

    let mut changed = begun.clone();
    changed.heard_at = None;
    changed.effort = Some(Effort::Max);
    rig.bus.publish_session(changed);
    rig.quiet().await;

    let after = rig.latest_session();
    assert_eq!(after.heard_at, begun.heard_at);
    assert_eq!(after.effort, Some(Effort::Max));
}

#[tokio::test(flavor = "multi_thread")]
async fn an_older_copy_of_the_window_is_answered_with_how_the_session_stands() {
    let mut rig = rig().await;
    let begun = told(&mut rig, "SessionStart", json!({ "source": "startup" })).await;

    let mut old = begun.clone();
    old.heard_at = None;
    old.updated_at -= Duration::from_millis(1);
    rig.bus.publish_session(old);
    rig.quiet().await;

    let after = rig.latest_session();
    assert_eq!(after.heard_at, begun.heard_at);
    assert!(after.updated_at > begun.updated_at);
}
