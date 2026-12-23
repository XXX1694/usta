#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(unix)]

mod support;

use std::io::Write as _;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use ade_bridge::Forwarder;
use ade_core::{PermissionDecision, TracePayload, UserReply};
use serde_json::{Value, json};
use tokio::io::AsyncReadExt as _;
use tokio::net::TcpListener;

use support::{hook, rig, waiting_card};

fn started(script: &Path, arguments: &[&str], session: &str, payload: &str) -> Child {
    let mut child = Command::new(script)
        .args(arguments)
        .env("USTA_SESSION", session)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(payload.as_bytes()).unwrap();
    child
}

async fn ended(child: Child) -> (String, Duration) {
    let began = Instant::now();
    let output = tokio::task::spawn_blocking(move || child.wait_with_output().unwrap())
        .await
        .unwrap();
    assert!(output.status.success());
    let said = String::from_utf8(output.stdout).unwrap();
    (said, began.elapsed())
}

async fn an_usta_that_accepts_and_says_nothing(home: &Path) -> Forwarder {
    let forwarder = Forwarder::at(home);
    forwarder.write_script().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    forwarder.publish(port, "token").unwrap();
    tokio::spawn(async move {
        let mut held = Vec::new();
        while let Ok((stream, _)) = listener.accept().await {
            held.push(stream);
        }
    });
    forwarder
}

#[tokio::test(flavor = "multi_thread")]
async fn an_usta_that_hangs_costs_the_agent_two_seconds_once_and_then_nothing() {
    let home = tempfile::tempdir().unwrap();
    let forwarder = an_usta_that_accepts_and_says_nothing(home.path()).await;
    let script = &forwarder.script;
    let guard = ["guard", "PreToolUse"];
    let (said, first) = ended(started(script, &guard, "s-1", "{}")).await;
    assert_eq!(said, "");
    assert!(first < Duration::from_secs(4), "{first:?}");
    assert!(forwarder.stalled().exists());

    for _ in 0..5 {
        let (said, next) = ended(started(script, &guard, "s-1", "{}")).await;
        assert_eq!(said, "");
        assert!(next < Duration::from_secs(1), "{next:?}");
    }

    std::fs::write(forwarder.stalled(), "0\n").unwrap();
    let (_, tried_again) = ended(started(script, &guard, "s-1", "{}")).await;
    assert!(
        tried_again > Duration::from_millis(1_500),
        "{tried_again:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_usta_that_answers_again_is_asked_again() {
    let rig = rig().await;
    let forwarder = rig.bridge.forwarder().clone();
    std::fs::write(forwarder.stalled(), "0\n").unwrap();
    let session = rig.session.id.to_string();
    let call = hook(
        "PreToolUse",
        json!({ "tool_name": "Bash", "tool_input": { "command": "open -a Simulator" } }),
    );
    let guard = started(&forwarder.script, &["guard", "PreToolUse"], &session, &call);
    let (said, _) = ended(guard).await;
    let decision: Value = serde_json::from_str(&said).unwrap();
    assert_eq!(decision["hookSpecificOutput"]["permissionDecision"], "deny");
    assert!(!forwarder.stalled().exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_long_wait_shows_signs_of_life_and_still_brings_the_answer() {
    let mut rig = rig().await;
    let request = hook(
        "PermissionRequest",
        json!({ "tool_name": "Bash", "tool_input": { "command": "make" } }),
    );
    let mut stream = rig.open("/ask/PermissionRequest", &request).await;
    let card = rig.until("the card", waiting_card).await;
    let mut heard = [0_u8; 1024];
    let read = tokio::time::timeout(Duration::from_secs(8), stream.read(&mut heard))
        .await
        .unwrap()
        .unwrap();
    let head = String::from_utf8_lossy(&heard[..read]).into_owned();
    assert!(head.starts_with("HTTP/1.1 200"), "{head}");
    let TracePayload::Permission { request_id, .. } = card.payload else {
        panic!("not a permission card");
    };
    rig.bus.publish_reply(UserReply::Permission {
        session_id: rig.session.id,
        request_id,
        decision: PermissionDecision::AllowOnce,
        reason: None,
    });
    let mut rest = Vec::new();
    let _ = tokio::time::timeout(Duration::from_secs(5), stream.read_to_end(&mut rest)).await;
    let all = format!("{head}{}", String::from_utf8_lossy(&rest));
    assert!(all.contains("\"behavior\":\"allow\""), "{all}");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_script_waits_for_a_slow_answer_and_prints_it_without_the_signs() {
    let mut rig = rig().await;
    let script = rig.bridge.forwarder().script.clone();
    let session = rig.session.id.to_string();
    let request = hook(
        "PermissionRequest",
        json!({ "tool_name": "Bash", "tool_input": { "command": "make" } }),
    );
    let waiting = started(&script, &["ask", "PermissionRequest"], &session, &request);
    let card = rig.until("the card", waiting_card).await;
    tokio::time::sleep(Duration::from_secs(6)).await;
    let TracePayload::Permission { request_id, .. } = card.payload else {
        panic!("not a permission card");
    };
    rig.bus.publish_reply(UserReply::Permission {
        session_id: rig.session.id,
        request_id,
        decision: PermissionDecision::AllowOnce,
        reason: None,
    });
    let (said, _) = ended(waiting).await;
    assert!(said.starts_with('{'), "{said:?}");
    let decision: Value = serde_json::from_str(&said).unwrap();
    assert_eq!(
        decision["hookSpecificOutput"]["decision"]["behavior"],
        "allow"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_to_an_usta_that_froze_goes_back_to_the_terminal() {
    let home = tempfile::tempdir().unwrap();
    let forwarder = an_usta_that_accepts_and_says_nothing(home.path()).await;
    let text = std::fs::read_to_string(&forwarder.script).unwrap();
    assert!(text.contains("quiet=30"));
    let hurried = home.path().join("hurried");
    std::fs::write(&hurried, text.replace("quiet=30", "quiet=2")).unwrap();
    std::fs::set_permissions(
        &hurried,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .unwrap();
    let (said, took) = ended(started(&hurried, &["ask", "Stop"], "s-1", "{}")).await;
    assert_eq!(said, "");
    assert!(took < Duration::from_secs(8), "{took:?}");
}
