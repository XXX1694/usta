#![cfg(unix)]

use std::io::{ErrorKind, Write};
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use ade_core::{BusEvent, PermissionDecision, TraceKind, TracePayload, UserReply};
use serde_json::{Value, json};

use crate::support::{bash, fixture, hook, macos_has_looked_at, rig, waiting_card};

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
    let given = child.stdin.take().unwrap().write_all(payload.as_bytes());
    let was_not_read = |error: &std::io::Error| error.kind() == ErrorKind::BrokenPipe;
    assert!(
        given.as_ref().map_or_else(was_not_read, |()| true),
        "{given:?}"
    );
    child.wait_with_output().unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn the_hook_script_carries_events_and_answers_between_claude_code_and_usta() {
    let mut rig = rig().await;
    let script = rig.bridge.forwarder().script.clone();
    macos_has_looked_at(&script);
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
        reason: None,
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
    assert!(!forwarder.pass.exists());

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

#[tokio::test(flavor = "multi_thread")]
async fn a_question_that_waits_is_let_go_when_the_person_quits_usta() {
    let mut rig = rig().await;
    let script = rig.bridge.forwarder().script.clone();
    macos_has_looked_at(&script);
    let session = rig.session.id.to_string();
    let body = hook("PermissionRequest", bash("toolu_1", "make"));
    let waiting = tokio::task::spawn_blocking(move || {
        run(
            &script,
            &["ask", "PermissionRequest"],
            Some(&session),
            &body,
        )
    });
    rig.until("the card", waiting_card).await;
    drop(rig.bridge);
    let quit = Instant::now();
    let let_go = waiting.await.unwrap();
    assert!(let_go.status.success() && let_go.stdout.is_empty());
    assert!(quit.elapsed() < Duration::from_secs(1));
}

#[tokio::test(flavor = "multi_thread")]
async fn an_endpoint_left_by_a_dead_usta_is_never_called() {
    use std::os::unix::fs::PermissionsExt;

    let home = tempfile::tempdir().unwrap();
    let forwarder = ade_bridge::Forwarder::at(home.path());
    forwarder.write_script().unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    forwarder
        .publish(port, "a-token-nobody-should-get")
        .unwrap();
    let folder = std::fs::metadata(home.path().join("bridge")).unwrap();
    assert_eq!(folder.permissions().mode() & 0o777, 0o700);
    let pass = std::fs::metadata(&forwarder.pass).unwrap();
    assert_eq!(pass.permissions().mode() & 0o777, 0o600);
    let script_text = std::fs::read_to_string(&forwarder.script).unwrap();
    assert!(!script_text.contains("a-token-nobody-should-get"));
    assert!(!script_text.contains("Bearer"));
    std::fs::write(&forwarder.endpoint, format!("{port}\n999999\n")).unwrap();

    let script = forwarder.script.clone();
    let stale = tokio::task::spawn_blocking(move || {
        run(&script, &["notify", "Stop"], Some("any-session"), "{}")
    })
    .await
    .unwrap();
    assert!(stale.status.success());
    assert!(stale.stdout.is_empty() && stale.stderr.is_empty());
    let called = tokio::time::timeout(Duration::from_millis(300), listener.accept()).await;
    assert!(called.is_err(), "the script called a port its owner left");
}

#[tokio::test(flavor = "multi_thread")]
async fn quitting_one_usta_leaves_the_address_another_published() {
    let home = tempfile::tempdir().unwrap();
    let older = ade_bridge::Bridge::start_with(home.path(), ade_core::EventBus::new(16), "/bin/sh")
        .await
        .unwrap();
    let newer = ade_bridge::Bridge::start_with(home.path(), ade_core::EventBus::new(16), "/bin/sh")
        .await
        .unwrap();
    let forwarder = newer.forwarder().clone();

    drop(older);

    let published = std::fs::read_to_string(&forwarder.endpoint).unwrap();
    assert_eq!(
        published.lines().next(),
        Some(newer.port().unwrap().to_string().as_str())
    );
    assert!(forwarder.pass.exists());
    drop(newer);
    assert!(!forwarder.endpoint.exists());
    assert!(!forwarder.pass.exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn the_hook_script_says_whether_the_phone_is_there_and_nothing_odd() {
    let mut rig = rig().await;
    let script = rig.bridge.forwarder().script.clone();
    macos_has_looked_at(&script);
    let session = rig.session.id.to_string();
    let prompt = hook("UserPromptSubmit", json!({ "prompt": "Go" }));
    for (told, is_on) in [
        ("cse_1\r\nX-Usta-Session: 0", false),
        ("a \"b\"", false),
        ("", false),
        ("cse_01AbC-9", true),
    ] {
        let (script, session, prompt) = (script.clone(), session.clone(), prompt.clone());
        let sent = tokio::task::spawn_blocking(move || {
            let mut child = Command::new(&script)
                .args(["notify", "UserPromptSubmit"])
                .env("USTA_SESSION", session)
                .env("CLAUDE_CODE_BRIDGE_SESSION_ID", told)
                .stdin(Stdio::piped())
                .spawn()
                .unwrap();
            let mut input = child.stdin.take().unwrap();
            input.write_all(prompt.as_bytes()).unwrap();
            drop(input);
            child.wait().unwrap()
        });
        assert!(sent.await.unwrap().success());
        rig.quiet().await;
        let link = rig.latest_session().phone.link;
        assert_eq!(link.is_on(), is_on, "{told:?}: {link:?}");
    }
}
