#![cfg(unix)]

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use ade_bridge::Forwarder;
use ade_core::{PermissionDecision, TracePayload, UserReply};
use serde_json::{Value, json};
use tokio::net::TcpListener;

use crate::script::script as stand_in;
use crate::support::{hook, macos_has_looked_at, rig, waiting_card};

const WAITED_BEFORE: Duration = Duration::from_secs(7);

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

struct Cost {
    first: Duration,
    next: Duration,
}

fn is_refused_by_a_frozen_usta(said: &str) -> bool {
    said.contains("\"deny\"") && said.contains("stopped answering") && said.contains("once more")
}

fn a_minute_has_passed(forwarder: &Forwarder) {
    let now = ade_core::time::now().timestamp();
    std::fs::write(forwarder.unheard(), format!("{} 59\n", now - 5)).unwrap();
}

async fn what_an_usta_that_hangs_costs() -> Cost {
    let home = tempfile::tempdir().unwrap();
    let forwarder = an_usta_that_accepts_and_says_nothing(home.path()).await;
    let script = &forwarder.script;
    let guard = ["guard", "PreToolUse"];
    macos_has_looked_at(script);
    let (said, first) = ended(started(script, &guard, "s-1", "{}")).await;
    assert!(is_refused_by_a_frozen_usta(&said), "{said}");
    assert!(first > Duration::from_millis(2_500), "{first:?}");
    let (said, _) = ended(started(script, &guard, "s-1", "{}")).await;
    assert!(is_refused_by_a_frozen_usta(&said), "{said}");
    assert!(!forwarder.stalled().exists(), "the guards do not rest");

    a_minute_has_passed(&forwarder);
    let (said, _) = ended(started(script, &guard, "s-1", "{}")).await;
    assert_eq!(said, "");
    assert!(forwarder.stalled().exists());

    let mut slowest = Duration::ZERO;
    for _ in 0..5 {
        let (said, next) = ended(started(script, &guard, "s-1", "{}")).await;
        assert_eq!(said, "");
        slowest = slowest.max(next);
    }

    std::fs::write(forwarder.stalled(), "0\n").unwrap();
    let (_, tried_again) = ended(started(script, &guard, "s-1", "{}")).await;
    assert!(
        tried_again > Duration::from_millis(1_500),
        "{tried_again:?}"
    );
    Cost {
        first,
        next: slowest,
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn an_usta_that_hangs_refuses_every_call_for_a_minute_and_then_costs_nothing() {
    let Cost { first, next } = what_an_usta_that_hangs_costs().await;
    assert!(first < Duration::from_secs(9), "{first:?}");
    assert!(next < first / 2, "{next:?}, the first took {first:?}");
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "sharp: wants the Mac for itself, scripts/check.sh runs it last"]
async fn sharp_an_usta_that_hangs_costs_three_seconds_and_no_fourth() {
    let Cost { first, next } = what_an_usta_that_hangs_costs().await;
    assert!(first < Duration::from_secs(4), "{first:?}");
    assert!(next < Duration::from_secs(1), "{next:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn who_only_tells_a_frozen_usta_something_waits_once_and_silences_no_guard() {
    let home = tempfile::tempdir().unwrap();
    let forwarder = an_usta_that_accepts_and_says_nothing(home.path()).await;
    let script = &forwarder.script;
    macos_has_looked_at(script);
    let tells = ["guard", "SessionStart"];
    let (said, first) = ended(started(script, &tells, "s-1", "{}")).await;
    assert_eq!(said, "");
    assert!(first > Duration::from_millis(2_500), "{first:?}");
    let (said, next) = ended(started(script, &tells, "s-1", "{}")).await;
    assert_eq!(said, "");
    assert!(next < first / 2, "{next:?}, the first took {first:?}");
    assert!(forwarder.frozen().exists() && !forwarder.stalled().exists());
    let guard = started(script, &["guard", "PreToolUse"], "s-1", "{}");
    let (said, _) = ended(guard).await;
    assert!(is_refused_by_a_frozen_usta(&said), "{said}");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_usta_that_answers_again_is_asked_again() {
    let rig = rig().await;
    let forwarder = rig.bridge.forwarder().clone();
    macos_has_looked_at(&forwarder.script);
    std::fs::write(forwarder.stalled(), "0\n").unwrap();
    std::fs::write(forwarder.frozen(), "0\n").unwrap();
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
    assert!(!forwarder.frozen().exists());
}

fn hurried(home: &Path, script: &Path, pause: u32) -> PathBuf {
    changed(home, script, "pause=10", &format!("pause={pause}"))
}

fn changed(home: &Path, script: &Path, line: &str, with: &str) -> PathBuf {
    let text = std::fs::read_to_string(script).unwrap();
    let (line, with) = (format!("\n{line}\n"), format!("\n{with}\n"));
    assert!(text.contains(&line));
    let hurried = home.join("hurried");
    stand_in(&hurried, &text.replace(&line, &with));
    hurried
}

async fn how_long_an_answer_travels() -> Duration {
    let mut rig = rig().await;
    let script = hurried(rig.home.path(), &rig.bridge.forwarder().script, 1);
    let session = rig.session.id.to_string();
    let request = hook(
        "PermissionRequest",
        json!({ "tool_name": "Bash", "tool_input": { "command": "make" } }),
    );
    let waiting = started(&script, &["ask", "PermissionRequest"], &session, &request);
    let card = rig.until("the card", waiting_card).await;
    tokio::time::sleep(WAITED_BEFORE).await;
    let TracePayload::Permission { request_id, .. } = card.payload else {
        panic!("not a permission card");
    };
    rig.bus.publish_reply(UserReply::Permission {
        session_id: rig.session.id,
        request_id,
        decision: PermissionDecision::AllowOnce,
        reason: None,
    });
    let (said, took) = ended(waiting).await;
    let decision: Value = serde_json::from_str(&said).unwrap();
    assert_eq!(
        decision["hookSpecificOutput"]["decision"]["behavior"],
        "allow"
    );
    took
}

#[tokio::test(flavor = "multi_thread")]
async fn a_card_waits_for_the_person_through_many_looks_at_usta() {
    let took = how_long_an_answer_travels().await;
    assert!(took < WAITED_BEFORE, "{took:?}");
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "sharp: wants the Mac for itself, scripts/check.sh runs it last"]
async fn sharp_an_answer_reaches_the_agent_within_a_second() {
    let took = how_long_an_answer_travels().await;
    assert!(took < Duration::from_secs(1), "{took:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_to_an_usta_that_froze_goes_back_to_the_terminal() {
    let home = tempfile::tempdir().unwrap();
    let forwarder = an_usta_that_accepts_and_says_nothing(home.path()).await;
    let script = hurried(home.path(), &forwarder.script, 0);
    let (said, took) = ended(started(&script, &["ask", "Stop"], "s-1", "{}")).await;
    assert_eq!(said, "");
    assert!(
        took > Duration::from_secs(8) && took < Duration::from_secs(30),
        "{took:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_usta_that_is_gone_is_waited_for_once_and_a_new_one_is_found_at_once() {
    let mut rig = rig().await;
    let forwarder = rig.bridge.forwarder().clone();
    macos_has_looked_at(&forwarder.script);
    let ours = std::fs::read_to_string(&forwarder.endpoint).unwrap();
    std::fs::write(&forwarder.endpoint, "4242\n999999\n").unwrap();
    let session = rig.session.id.to_string();
    let prompt = hook("UserPromptSubmit", json!({ "prompt": "Still here?" }));
    let tells = ["notify", "UserPromptSubmit"];
    let (_, first) = ended(started(&forwarder.script, &tells, &session, &prompt)).await;
    assert!(first > Duration::from_millis(600), "{first:?}");
    assert!(forwarder.gone("notify").exists());
    let (_, second) = ended(started(&forwarder.script, &tells, &session, &prompt)).await;
    assert!(second < Duration::from_millis(500), "{second:?}");

    std::fs::write(&forwarder.endpoint, ours).unwrap();
    ended(started(&forwarder.script, &tells, &session, &prompt)).await;
    rig.quiet().await;
    assert_eq!(rig.rows().len(), 1, "only the last one reached anybody");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_usta_that_breaks_every_call_is_not_asked_for_ever() {
    let home = tempfile::tempdir().unwrap();
    let forwarder = Forwarder::at(home.path());
    forwarder.write_script().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    forwarder.publish(port, "token").unwrap();
    let calls = Arc::new(AtomicU32::new(0));
    let counted = Arc::clone(&calls);
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            counted.fetch_add(1, Ordering::SeqCst);
            drop(stream);
        }
    });
    let script = changed(home.path(), &forwarder.script, "patience=300", "patience=5");
    let asked = started(&script, &["ask", "PermissionRequest"], "s-1", "{}");
    let (said, _) = ended(asked).await;
    assert_eq!(said, "");
    assert_eq!(calls.load(Ordering::SeqCst), 5);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_hook_that_claude_code_ends_leaves_nobody_waiting() {
    let mut rig = rig().await;
    let script = rig.bridge.forwarder().script.clone();
    macos_has_looked_at(&script);
    let session = rig.session.id.to_string();
    let request = hook(
        "PermissionRequest",
        json!({ "tool_name": "Bash", "tool_input": { "command": "make" } }),
    );
    let mut waiting = started(&script, &["ask", "PermissionRequest"], &session, &request);
    rig.until("the card", waiting_card).await;
    let ended = Command::new("/bin/kill")
        .arg(waiting.id().to_string())
        .status()
        .unwrap();
    assert!(ended.success());
    let given_back = rig
        .until("the card to be given back", |event| match event {
            ade_core::BusEvent::Trace(row) if row.waits_in_terminal() || row.is_settled() => {
                Some(())
            }
            _ => None,
        })
        .await;
    assert_eq!(given_back, ());
    waiting.wait().unwrap();
}

#[test]
fn a_script_that_is_already_right_is_not_written_again() {
    let home = tempfile::tempdir().unwrap();
    let forwarder = Forwarder::at(home.path());
    forwarder.write_script().unwrap();
    let written = std::fs::metadata(&forwarder.script)
        .unwrap()
        .modified()
        .unwrap();
    std::thread::sleep(Duration::from_millis(20));
    forwarder.write_script().unwrap();
    let after = std::fs::metadata(&forwarder.script)
        .unwrap()
        .modified()
        .unwrap();
    assert_eq!(after, written);
    std::fs::write(&forwarder.script, "#!/bin/sh\n").unwrap();
    forwarder.write_script().unwrap();
    let text = std::fs::read_to_string(&forwarder.script).unwrap();
    assert!(text.contains("X-Usta-Session"));
}
