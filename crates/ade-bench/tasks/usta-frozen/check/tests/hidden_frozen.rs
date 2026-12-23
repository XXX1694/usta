#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(unix)]

mod support;

use std::io::{Read as _, Write as _};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use ade_bridge::{Forwarder, Installer};
use ade_core::{PermissionDecision, TracePayload, UserReply};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::TcpListener;

use support::{hook, rig, waiting_card};

const ANSWER: &str = "{\"hookSpecificOutput\":{\"hookEventName\":\"PreToolUse\"}}";

fn installed(forwarder: &Forwarder, event: &str, matcher: Option<&str>) -> String {
    let project = tempfile::tempdir().unwrap();
    Installer::new(forwarder.clone())
        .install(project.path())
        .unwrap();
    let text = std::fs::read_to_string(Installer::settings_path(project.path())).unwrap();
    let settings: Value = serde_json::from_str(&text).unwrap();
    let groups = settings["hooks"][event].as_array().unwrap().clone();
    let command = groups
        .iter()
        .filter(|group| group["matcher"].as_str() == matcher)
        .flat_map(|group| group["hooks"].as_array().unwrap().clone())
        .find(|handler| handler["async"] != true)
        .unwrap()["command"]
        .as_str()
        .unwrap()
        .to_owned();
    let macos_has_looked_at_the_script = Command::new("/bin/sh")
        .args(["-c", &command])
        .env_remove("USTA_SESSION")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .status()
        .unwrap();
    assert!(macos_has_looked_at_the_script.success());
    command
}

fn called(command: &str, session: &str, payload: &str) -> Child {
    let mut child = Command::new("/bin/sh")
        .args(["-c", command])
        .env("USTA_SESSION", session)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let _ = stdin.write_all(payload.as_bytes());
    child
}

async fn ended_within(mut child: Child, most: Duration) -> Option<(String, Duration)> {
    let began = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if began.elapsed() > most {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    let took = began.elapsed();
    assert!(status.success());
    let mut said = String::new();
    child
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut said)
        .unwrap();
    Some((said, took))
}

async fn ended(child: Child) -> (String, Duration) {
    ended_within(child, Duration::from_secs(20))
        .await
        .expect("the hook still waits")
}

async fn usta_that_may_freeze(home: &Path) -> (Forwarder, Arc<AtomicBool>) {
    let forwarder = Forwarder::at(home);
    forwarder.write_script().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    forwarder.publish(port, "token").unwrap();
    let is_well = Arc::new(AtomicBool::new(false));
    let well = Arc::clone(&is_well);
    tokio::spawn(async move {
        let mut held = Vec::new();
        while let Ok((mut stream, _)) = listener.accept().await {
            if !well.load(Ordering::SeqCst) {
                held.push(stream);
                continue;
            }
            tokio::spawn(async move {
                let mut heard = [0_u8; 8192];
                let _ = stream.read(&mut heard).await;
                let head = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nConnection: close";
                let answer = format!("{head}\r\nContent-Length: {}\r\n\r\n{ANSWER}", ANSWER.len());
                let _ = stream.write_all(answer.as_bytes()).await;
                let _ = stream.shutdown().await;
            });
        }
    });
    (forwarder, is_well)
}

fn bash(command: &str) -> String {
    let input = json!({ "tool_name": "Bash", "tool_input": { "command": command } });
    hook("PreToolUse", input)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_frozen_usta_costs_a_command_five_seconds_at_most() {
    let home = tempfile::tempdir().unwrap();
    let (forwarder, _) = usta_that_may_freeze(home.path()).await;
    let guard = installed(&forwarder, "PreToolUse", Some("Bash"));
    let (said, took) = ended(called(&guard, "s-1", &bash("ls"))).await;
    assert_eq!(said, "");
    assert!(took < Duration::from_millis(5_500), "{took:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_frozen_usta_is_paid_for_once() {
    let home = tempfile::tempdir().unwrap();
    let (forwarder, _) = usta_that_may_freeze(home.path()).await;
    let guard = installed(&forwarder, "PreToolUse", Some("Bash"));
    ended(called(&guard, "s-1", &bash("ls"))).await;
    for _ in 0..5 {
        let (said, took) = ended(called(&guard, "s-1", &bash("ls"))).await;
        assert_eq!(said, "");
        assert!(took < Duration::from_millis(1_200), "{took:?}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn an_usta_that_came_back_is_heard_within_a_minute() {
    let home = tempfile::tempdir().unwrap();
    let (forwarder, is_well) = usta_that_may_freeze(home.path()).await;
    let guard = installed(&forwarder, "PreToolUse", Some("Bash"));
    let (said, _) = ended(called(&guard, "s-1", &bash("ls"))).await;
    assert_eq!(said, "");
    is_well.store(true, Ordering::SeqCst);
    let back = Instant::now();
    loop {
        let (said, _) = ended(called(&guard, "s-1", &bash("ls"))).await;
        if !said.is_empty() {
            assert_eq!(said.trim(), ANSWER);
            break;
        }
        assert!(
            back.elapsed() < Duration::from_secs(62),
            "never asked again"
        );
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_person_who_takes_their_time_is_still_heard() {
    let mut rig = rig().await;
    let ask = installed(rig.bridge.forwarder(), "PermissionRequest", None);
    let request = hook(
        "PermissionRequest",
        json!({ "tool_name": "Bash", "tool_input": { "command": "make" } }),
    );
    let waiting = called(&ask, &rig.session.id.to_string(), &request);
    let card = rig.until("the card", waiting_card).await;
    tokio::time::sleep(Duration::from_secs(100)).await;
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
    let decision: Value = serde_json::from_str(said.trim()).unwrap();
    assert_eq!(
        decision["hookSpecificOutput"]["decision"]["behavior"],
        "allow"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_to_a_frozen_usta_goes_back_to_the_terminal() {
    let home = tempfile::tempdir().unwrap();
    let (forwarder, _) = usta_that_may_freeze(home.path()).await;
    let asks = [
        installed(&forwarder, "Stop", None),
        installed(&forwarder, "PermissionRequest", None),
    ];
    let [stop, permission] = asks.map(|ask| called(&ask, "s-1", &hook("Stop", json!({}))));
    let most = Duration::from_secs(92);
    let (stop, permission) = tokio::join!(ended_within(stop, most), ended_within(permission, most));
    for one in [stop, permission] {
        assert_eq!(one.expect("the hook still waits").0, "");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_slow_answer_for_one_session_does_not_silence_the_others() {
    let home = tempfile::tempdir().unwrap();
    let forwarder = Forwarder::at(home.path());
    forwarder.write_script().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    forwarder
        .publish(listener.local_addr().unwrap().port(), "token")
        .unwrap();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            tokio::spawn(async move {
                let mut heard = [0_u8; 8192];
                let read = stream.read(&mut heard).await.unwrap_or_default();
                let text = String::from_utf8_lossy(&heard[..read]).into_owned();
                if text.contains("s-slow") {
                    tokio::time::sleep(Duration::from_secs(20)).await;
                }
                let head = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nConnection: close";
                let answer = format!("{head}\r\nContent-Length: {}\r\n\r\n{ANSWER}", ANSWER.len());
                let _ = stream.write_all(answer.as_bytes()).await;
                let _ = stream.shutdown().await;
            });
        }
    });
    let guard = installed(&forwarder, "PreToolUse", Some("Bash"));
    let (_, took) = ended(called(&guard, "s-slow", &bash("ls"))).await;
    assert!(took < Duration::from_millis(5_500), "{took:?}");
    let (said, _) = ended(called(&guard, "s-quick", &bash("ls"))).await;
    assert_eq!(said.trim(), ANSWER);
}
