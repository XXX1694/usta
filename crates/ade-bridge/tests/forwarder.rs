#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(unix)]

mod support;

use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

use ade_core::{BusEvent, PermissionDecision, TraceKind, TracePayload, UserReply};
use serde_json::{Value, json};

use support::{fixture, rig};

fn run(script: &Path, arguments: &[&str], session: Option<&str>, payload: &str) -> Output {
    let mut command = Command::new(script);
    command
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env_remove("USTA_SESSION");
    if let Some(session) = session {
        command.env("USTA_SESSION", session);
    }
    let mut child = command.spawn().unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(payload.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn the_hook_script_carries_events_and_answers_between_claude_code_and_usta() {
    let mut rig = rig().await;
    let script = rig.bridge.forwarder().script.clone();
    let session = rig.session.id.to_string();
    let steps = fixture("edits.jsonl");
    let prompt = steps
        .iter()
        .find(|step| step.event == "UserPromptSubmit")
        .unwrap()
        .body
        .to_string();
    let ask = steps.iter().find(|step| step.route == "ask").unwrap();

    let outside = run(&script, &["notify", "UserPromptSubmit"], None, &prompt);
    assert!(outside.status.success());
    assert!(outside.stdout.is_empty());
    rig.quiet().await;
    assert!(rig.rows().is_empty());

    let inside = {
        let (script, session, prompt) = (script.clone(), session.clone(), prompt.clone());
        tokio::task::spawn_blocking(move || {
            run(
                &script,
                &["notify", "UserPromptSubmit"],
                Some(&session),
                &prompt,
            )
        })
        .await
        .unwrap()
    };
    assert!(inside.status.success());
    assert!(inside.stdout.is_empty());
    let kind = rig
        .until("the prompt row", |event| match event {
            BusEvent::Trace(trace) => Some(trace.kind),
            _ => None,
        })
        .await;
    assert_eq!(kind, TraceKind::Prompt);

    let mut large = ask.body.clone();
    large["tool_input"]["content"] = Value::String("line of text\n".repeat(20_000));
    let waiting = {
        let (script, session, body) = (script.clone(), session.clone(), large.to_string());
        tokio::task::spawn_blocking(move || {
            run(
                &script,
                &["ask", "PermissionRequest"],
                Some(&session),
                &body,
            )
        })
    };
    let card = rig
        .until("the permission card", |event| match event {
            BusEvent::Trace(trace) => match &trace.payload {
                TracePayload::Permission { request_id, .. } => Some(request_id.clone()),
                _ => None,
            },
            _ => None,
        })
        .await;
    rig.bus.publish_reply(UserReply::Permission {
        session_id: rig.session.id,
        request_id: card,
        decision: PermissionDecision::Deny,
    });
    let answered = waiting.await.unwrap();
    assert!(answered.status.success());
    let decision: Value = serde_json::from_slice(&answered.stdout).unwrap();
    assert_eq!(
        decision["hookSpecificOutput"]["decision"],
        json!({ "behavior": "deny", "message": "Denied in Usta" })
    );

    let status = steps
        .iter()
        .find(|step| {
            step.route == "status" && step.body["context_window"]["current_usage"].is_object()
        })
        .unwrap()
        .body
        .to_string();
    let line = {
        let (script, session) = (script.clone(), session.clone());
        tokio::task::spawn_blocking(move || run(&script, &["status"], Some(&session), &status))
            .await
            .unwrap()
    };
    let line = String::from_utf8_lossy(&line.stdout).into_owned();
    assert!(
        line.starts_with("Opus 5.5 · ") && line.ends_with("% context"),
        "{line}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn the_hook_script_is_silent_when_usta_is_not_running() {
    let rig = rig().await;
    let forwarder = rig.bridge.forwarder().clone();
    let script = forwarder.script.clone();
    let endpoint = forwarder.endpoint.clone();
    let session = rig.session.id.to_string();
    assert!(endpoint.exists());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&endpoint).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }
    drop(rig.bridge);
    assert!(!endpoint.exists());

    let quiet = tokio::task::spawn_blocking(move || {
        run(&script, &["ask", "PermissionRequest"], Some(&session), "{}")
    })
    .await
    .unwrap();
    assert!(quiet.status.success());
    assert!(quiet.stdout.is_empty());
    assert!(quiet.stderr.is_empty());

    std::fs::remove_file(&forwarder.script).unwrap();
    let orphaned = Command::new("/bin/sh")
        .arg("-c")
        .arg(forwarder.command("notify", "Stop"))
        .env("USTA_SESSION", "anything")
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(orphaned.status.success());
    assert!(orphaned.stdout.is_empty() && orphaned.stderr.is_empty());
}
