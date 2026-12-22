#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use ade_core::{Effort, TaskSession, ToolStatus, TracePayload};
use serde_json::{Value, json};

use support::{Rig, rig};

async fn with_session(change: impl FnOnce(&mut TaskSession)) -> Rig {
    let mut rig = rig().await;
    tokio::time::sleep(Duration::from_millis(5)).await;
    change(&mut rig.session);
    rig.session.touch();
    rig.bus.publish_session(rig.session.clone());
    rig
}

async fn orchestrating() -> Rig {
    with_session(|session| session.orchestrates = true).await
}

fn body(event: &str, extra: &Value) -> String {
    let mut body = json!({
        "hook_event_name": event,
        "session_id": "6020c294-1a2b-4c3d-8e9f-001122334455",
        "permission_mode": "auto",
    });
    let fields = body.as_object_mut().unwrap();
    for (key, value) in extra.as_object().unwrap() {
        fields.insert(key.clone(), value.clone());
    }
    body.to_string()
}

fn call(tool: &str, input: Value) -> Value {
    json!({ "tool_name": tool, "tool_input": input, "tool_use_id": "toolu_1" })
}

async fn ask(rig: &Rig, extra: &Value) -> (u16, String) {
    rig.send("/ask/PreToolUse", &body("PreToolUse", extra))
        .await
}

async fn told(rig: &mut Rig, event: &str, extra: Value) -> TaskSession {
    let (status, _) = rig
        .send(&format!("/notify/{event}"), &body(event, &extra))
        .await;
    assert_eq!(status, 204);
    rig.quiet().await;
    rig.latest_session()
}

fn denial(answer: &str) -> String {
    let answer: Value = serde_json::from_str(answer).unwrap();
    assert_eq!(answer["hookSpecificOutput"]["permissionDecision"], "deny");
    answer["hookSpecificOutput"]["permissionDecisionReason"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[tokio::test(flavor = "multi_thread")]
async fn the_main_agent_of_an_orchestrating_session_may_not_write_code() {
    let rig = orchestrating().await;
    let edit = call("Edit", json!({ "file_path": "/work/src/lib.rs" }));
    let shell = call("Bash", json!({ "command": "sed -i '' s/a/b/ src/lib.rs" }));

    for asked in [&edit, &shell] {
        let (status, answer) = ask(&rig, asked).await;
        assert_eq!(status, 200);
        assert!(denial(&answer).contains("Give this edit to a subagent"));
    }

    for mut asked in [edit, shell] {
        asked["agent_id"] = json!("agent-7");
        asked["agent_type"] = json!("general-purpose");
        assert_eq!(ask(&rig, &asked).await, (204, String::new()));
    }
    let plan = call("Write", json!({ "file_path": "/work/docs/PLAN.md" }));
    assert_eq!(ask(&rig, &plan).await, (204, String::new()));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_session_that_does_not_orchestrate_gets_no_verdict() {
    let rig = rig().await;
    for asked in [
        call("Edit", json!({ "file_path": "/work/src/lib.rs" })),
        call("Bash", json!({ "command": "echo x > src/lib.rs" })),
    ] {
        assert_eq!(ask(&rig, &asked).await, (204, String::new()));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn device_windows_stay_closed_in_every_session_and_for_every_agent() {
    let mut open = call("Bash", json!({ "command": "open -a Simulator" }));
    for rig in [rig().await, orchestrating().await] {
        let (_, answer) = ask(&rig, &open).await;
        assert!(denial(&answer).contains("Preview panel"));
    }
    open["agent_id"] = json!("agent-7");
    let (_, answer) = ask(&orchestrating().await, &open).await;
    assert!(denial(&answer).contains("Preview panel"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_refused_command_does_not_stay_running_in_the_activity() {
    for told_first in [true, false] {
        let mut rig = orchestrating().await;
        let refused = call("Bash", json!({ "command": "echo x > src/lib.rs" }));
        if told_first {
            told(&mut rig, "PreToolUse", refused.clone()).await;
        }
        ask(&rig, &refused).await;
        if !told_first {
            told(&mut rig, "PreToolUse", refused.clone()).await;
        }
        rig.quiet().await;
        let rows = rig.rows();
        assert_eq!(rows.len(), 1);
        assert!(!rows[0].is_running(), "told first: {told_first}");
        assert!(matches!(
            &rows[0].payload,
            TracePayload::Command { exit_code: Some(1), output, .. } if output == "Not allowed"
        ));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_subagent_keeps_its_own_rows() {
    let mut rig = orchestrating().await;
    let mut asked = call("Read", json!({ "file_path": "/work/src/lib.rs" }));
    asked["agent_id"] = json!("agent-7");
    told(&mut rig, "PreToolUse", asked).await;
    assert!(rig.rows().iter().any(|row| matches!(
        row.payload,
        TracePayload::Tool {
            status: ToolStatus::Running,
            ..
        }
    )));
}

#[tokio::test(flavor = "multi_thread")]
async fn the_effort_of_the_main_agent_reaches_the_session() {
    let mut rig = rig().await;
    let started = told(&mut rig, "SessionStart", json!({ "source": "startup" })).await;
    assert_eq!(started.effort, None);

    let high = json!({ "prompt": "go", "effort": { "level": "high" } });
    let session = told(&mut rig, "UserPromptSubmit", high).await;
    assert_eq!(session.effort, Some(Effort::High));

    let mut nested = call("Read", json!({ "file_path": "/work/a.rs" }));
    nested["agent_id"] = json!("agent-7");
    nested["effort"] = json!({ "level": "low" });
    let session = told(&mut rig, "PreToolUse", nested).await;
    assert_eq!(session.effort, Some(Effort::High));

    for odd in [json!("max"), json!({ "level": 3 }), json!(null), json!([])] {
        let session = told(&mut rig, "PostCompact", json!({ "effort": odd })).await;
        assert_eq!(session.effort, Some(Effort::High));
    }

    let line = json!({ "session_id": "s", "effort": { "level": "xhigh" } }).to_string();
    assert_eq!(rig.send("/status/", &line).await.0, 200);
    rig.quiet().await;
    assert_eq!(rig.latest_session().effort, Some(Effort::Xhigh));
    let bare = json!({ "session_id": "s", "effort": "surprise" }).to_string();
    assert_eq!(rig.send("/status/", &bare).await.0, 200);
    rig.quiet().await;
    assert_eq!(rig.latest_session().effort, Some(Effort::Xhigh));
}

#[tokio::test(flavor = "multi_thread")]
async fn what_the_user_picked_in_usta_is_kept_until_claude_code_says_otherwise() {
    let mut rig = rig().await;
    let high = json!({ "prompt": "go", "effort": { "level": "high" } });
    let mut session = told(&mut rig, "UserPromptSubmit", high).await;

    session.effort = Some(Effort::Max);
    session.touch();
    rig.bus.publish_session(session);
    let kept = told(&mut rig, "PostCompact", json!({})).await;
    assert_eq!(kept.effort, Some(Effort::Max));

    let low = json!({ "effort": { "level": "low" } });
    assert_eq!(
        told(&mut rig, "PostCompact", low).await.effort,
        Some(Effort::Low)
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_conversation_that_starts_on_another_model_replaces_the_expected_one() {
    let mut rig = with_session(|session| session.model = Some("Opus".to_owned())).await;

    let same = json!({ "source": "startup", "model": "claude-opus-5-6" });
    let session = told(&mut rig, "SessionStart", same).await;
    assert_eq!(session.model.as_deref(), Some("Opus"));

    let other = json!({ "source": "resume", "model": "claude-sonnet-5-6" });
    let session = told(&mut rig, "SessionStart", other).await;
    assert_eq!(session.model.as_deref(), Some("claude-sonnet-5-6"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_refused_edit_is_shown_in_the_feed() {
    let mut rig = orchestrating().await;
    let edit = call("Edit", json!({ "file_path": "/work/src/lib.rs" }));
    told(&mut rig, "PreToolUse", edit.clone()).await;
    ask(&rig, &edit).await;
    rig.quiet().await;

    let rows = rig.rows();
    assert_eq!(rows.len(), 1);
    assert!(rows[0].summary.contains("lib.rs"), "{}", rows[0].summary);
    assert!(!rows[0].is_running());
    assert!(matches!(
        &rows[0].payload,
        TracePayload::Tool { status: ToolStatus::Failed, output: Some(said), .. } if said == "Not allowed"
    ));
}
