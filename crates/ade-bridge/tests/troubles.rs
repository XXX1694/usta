#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(unix)]

mod support;

use std::time::Duration;

use ade_core::{AgentStatus, Cause, Limit, TaskSession, TraceKind, TracePayload, Trouble};
use serde_json::{Value, json};

use support::{Rig, bash, rig, stop};

const SESSION_LIMIT: &str = "You've hit your session limit · resets 3:45pm";

fn limit() -> Value {
    json!({ "error": "rate_limit", "last_assistant_message": SESSION_LIMIT })
}

async fn failed(rig: &mut Rig, extra: Value) -> TaskSession {
    rig.told("UserPromptSubmit", json!({ "prompt": "Build it" }))
        .await;
    rig.told("StopFailure", extra).await
}

async fn status_line(rig: &mut Rig, line: Value) -> TaskSession {
    assert_eq!(rig.send("/status/", &line.to_string()).await.0, 200);
    rig.quiet().await;
    rig.latest_session()
}

async fn from_the_window(rig: &mut Rig, change: impl FnOnce(&mut TaskSession)) -> TaskSession {
    let mut session = rig.latest_session();
    change(&mut session);
    session.touch();
    session.updated_at += Duration::from_millis(5);
    rig.bus.publish_session(session);
    rig.quiet().await;
    rig.latest_session()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_used_up_limit_is_told_in_words_with_its_time() {
    let mut rig = rig().await;
    let resets = ade_core::time::now().timestamp() + 130 * 60;
    status_line(
        &mut rig,
        json!({ "rate_limits": {
            "five_hour": { "used_percentage": 100, "resets_at": resets },
            "seven_day": { "used_percentage": 41, "resets_at": resets + 86_400 },
        } }),
    )
    .await;

    let session = failed(&mut rig, limit()).await;

    let trouble = session.trouble.unwrap();
    assert_eq!(trouble.cause, Cause::Limit(Limit::FiveHour));
    assert_eq!(trouble.resets_at.unwrap().timestamp(), resets);
    assert_eq!(trouble.said.as_deref(), Some(SESSION_LIMIT));
    assert_eq!(trouble.code.as_deref(), Some("rate_limit"));
    assert_eq!(session.agent_status, AgentStatus::NeedsYou);
    assert_eq!(session.attention.as_deref(), Some("Plan limit used up"));
    let plan = session.plan.unwrap();
    assert_eq!(plan.five_hour_resets_at.unwrap().timestamp(), resets);
    assert_eq!(plan.weekly_resets_at.unwrap().timestamp(), resets + 86_400);

    let row = rig
        .rows()
        .into_iter()
        .find(|row| row.kind == TraceKind::Error)
        .unwrap();
    assert_eq!(row.summary, "Plan limit used up");
    assert_eq!(
        row.payload,
        TracePayload::Text {
            text: SESSION_LIMIT.to_owned()
        }
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_status_line_with_a_strange_reset_keeps_its_figures() {
    let mut rig = rig().await;
    let session = status_line(
        &mut rig,
        json!({ "rate_limits": { "five_hour": { "used_percentage": 12, "resets_at": "soon" } } }),
    )
    .await;
    let plan = session.plan.unwrap();
    assert_eq!(
        (plan.five_hour_percent, plan.five_hour_resets_at),
        (12, None)
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_trouble_goes_when_the_agent_works_again() {
    for (event, extra) in [
        ("UserPromptSubmit", json!({ "prompt": "continue" })),
        ("PreToolUse", bash("toolu_next", "ls")),
        ("Stop", stop("Done.", &[])),
        ("SessionStart", json!({ "source": "clear" })),
    ] {
        let mut rig = rig().await;
        let session = failed(&mut rig, limit()).await;
        assert!(session.trouble.is_some(), "{event}");
        let after = rig.told(event, extra).await;
        assert_eq!(after.trouble, None, "{event}");
        assert_eq!(after.attention, None, "{event}");
        assert_ne!(after.agent_status, AgentStatus::NeedsYou, "{event}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_trouble_stays_while_nothing_changed() {
    let mut rig = rig().await;
    failed(&mut rig, limit()).await;
    for (event, extra) in [
        ("SessionStart", json!({ "source": "resume" })),
        (
            "Notification",
            json!({ "message": "Claude is waiting", "notification_type": "idle_prompt" }),
        ),
        ("Interrupt", json!({ "reason": "stop", "source": "user" })),
        ("CwdChanged", json!({})),
    ] {
        let after = rig.told(event, extra).await;
        assert!(after.trouble.is_some(), "{event}");
        assert_eq!(after.agent_status, AgentStatus::NeedsYou, "{event}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_compacted_conversation_has_room_again() {
    let mut rig = rig().await;
    let full =
        json!({ "error": "invalid_request", "last_assistant_message": "Prompt is too long" });
    let session = failed(&mut rig, full).await;
    let trouble = session.trouble.unwrap();
    assert_eq!(
        (trouble.cause, trouble.is_over),
        (Cause::ContextFull, false)
    );

    rig.told("PreCompact", json!({ "trigger": "manual" })).await;
    let after = rig.told("PostCompact", json!({})).await;

    let trouble = after.trouble.unwrap();
    assert_eq!((trouble.cause, trouble.is_over), (Cause::ContextFull, true));
    assert_eq!(after.agent_status, AgentStatus::NeedsYou);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_mac_that_slept_through_the_reset_hears_that_the_limit_is_over() {
    let mut rig = rig().await;
    failed(&mut rig, limit()).await;
    let stale = json!({ "message": "Your usage limit has reset",
        "notification_type": "quota_auto_resume_stale" });
    let after = rig.told("Notification", stale).await;
    assert!(after.trouble.unwrap().is_over);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_error_line_of_the_transcript_is_not_an_answer() {
    let mut rig = rig().await;
    let transcript = rig.home.path().join("chat.jsonl");
    let start = json!({ "source": "startup", "transcript_path": transcript });
    rig.told("SessionStart", start).await;
    failed(&mut rig, limit()).await;
    let line = json!({ "type": "assistant", "isApiErrorMessage": true, "error": "rate_limit",
        "message": { "model": "<synthetic>", "usage": { "input_tokens": 0, "output_tokens": 0 },
            "content": [{ "type": "text", "text": SESSION_LIMIT }] } });
    std::fs::write(&transcript, format!("{line}\n")).unwrap();

    rig.told("UserPromptSubmit", json!({ "prompt": "continue" }))
        .await;
    rig.told("PreToolUse", bash("toolu_next", "ls")).await;

    let said: Vec<String> = rig
        .rows()
        .into_iter()
        .filter(|row| row.kind == TraceKind::Message)
        .map(|row| row.summary)
        .collect();
    assert_eq!(said, Vec::<String>::new());
}

#[tokio::test(flavor = "multi_thread")]
async fn the_window_tells_how_the_process_ended_and_when_it_runs_again() {
    let mut rig = rig().await;
    failed(&mut rig, limit()).await;
    let crash = Trouble::new(Cause::Crashed { code: 3 });
    let ended = from_the_window(&mut rig, |session| {
        session.agent_status = AgentStatus::Failed;
        session.trouble = Some(crash.clone());
    })
    .await;
    assert_eq!(ended.trouble, Some(crash));

    let again = from_the_window(&mut rig, |session| {
        session.agent_status = AgentStatus::Idle;
        session.trouble = None;
    })
    .await;
    assert_eq!(again.trouble, None);
    let heard = rig
        .told("SessionStart", json!({ "source": "resume" }))
        .await;
    assert_eq!(heard.trouble, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_older_copy_from_the_window_does_not_take_the_trouble_away() {
    let mut rig = rig().await;
    let before = rig
        .told("UserPromptSubmit", json!({ "prompt": "Build it" }))
        .await;
    rig.told("StopFailure", limit()).await;
    let after = from_the_window(&mut rig, |session| {
        session.trouble = None;
        session.agent_status = before.agent_status;
        session.title = "Renamed".to_owned();
    })
    .await;
    assert!(after.trouble.is_some());
    assert_eq!(after.agent_status, AgentStatus::NeedsYou);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_message_of_a_signed_out_person_is_kept_beside_the_reason() {
    let mut rig = rig().await;
    for step in support::fixture("signed_out.jsonl") {
        assert_eq!(
            rig.send(&rig.path(&step), &step.body.to_string()).await.0,
            204
        );
    }
    rig.quiet().await;
    let session = rig.latest_session();
    assert_eq!(session.prompt, "hello there");
    assert_eq!(session.attention.as_deref(), Some("Not signed in"));
    let trouble = session.trouble.unwrap();
    assert_eq!(trouble.cause, Cause::SignedOut);
    assert_eq!(
        trouble.said.as_deref(),
        Some("Not logged in · Please run /login")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_permission_only_the_terminal_asks_for_needs_the_person() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Build it" }))
        .await;
    let notice = json!({ "message": "Claude needs your permission to use Bash",
        "notification_type": "permission_prompt" });
    let asked = rig.told("Notification", notice.clone()).await;
    assert_eq!(asked.agent_status, AgentStatus::NeedsYou);
    let words = asked.attention.unwrap();
    assert!(words.contains("permission to use Bash"), "{words}");
    let after = rig.told("PreToolUse", bash("toolu_next", "ls")).await;
    assert_eq!(after.agent_status, AgentStatus::Working);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_late_notice_about_an_answered_card_asks_nothing() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Build it" }))
        .await;
    let request = support::hook("PermissionRequest", bash("toolu_own", "make all"));
    let waiting = rig.open("/ask/PermissionRequest", &request).await;
    rig.until("the card", support::waiting_card).await;
    drop(waiting);
    rig.quiet().await;
    let notice = json!({ "message": "Claude needs your permission to use Bash",
        "notification_type": "permission_prompt" });
    let after = rig.told("Notification", notice).await;
    assert_eq!(after.agent_status, AgentStatus::Working);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_sign_in_in_the_terminal_ends_the_trouble_with_the_account() {
    let mut rig = rig().await;
    let expired = json!({
        "error": "authentication_failed",
        "last_assistant_message": "Login expired · Please run /login",
    });
    let session = failed(&mut rig, expired).await;
    assert_eq!(session.trouble.unwrap().cause, Cause::SignInExpired);
    let session = rig
        .told(
            "Notification",
            json!({ "message": "Signed in", "notification_type": "auth_success" }),
        )
        .await;
    assert!(session.trouble.unwrap().is_over);

    let session = failed(&mut rig, limit()).await;
    assert!(!session.trouble.unwrap().is_over);
    let session = rig
        .told(
            "Notification",
            json!({ "message": "Signed in", "notification_type": "auth_success" }),
        )
        .await;
    assert!(!session.trouble.unwrap().is_over, "a limit stays a limit");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_agent_that_goes_on_by_itself_after_the_reset_is_at_work() {
    let mut rig = rig().await;
    failed(&mut rig, limit()).await;
    let session = rig
        .told(
            "Notification",
            json!({ "message": "Continuing", "notification_type": "quota_auto_resume_fired" }),
        )
        .await;
    assert_eq!(session.trouble, None);
    assert_eq!(session.agent_status, AgentStatus::Working);
    assert!(session.main_agent_works());
}

#[tokio::test(flavor = "multi_thread")]
async fn the_end_of_a_conversation_is_no_sign_of_life() {
    let mut rig = rig().await;
    let before = rig.latest_session().heard_at;
    let session = rig.told("SessionEnd", json!({ "reason": "other" })).await;
    assert_eq!(session.heard_at, before);
    let session = rig
        .told("SessionStart", json!({ "source": "startup" }))
        .await;
    assert!(session.heard_at > before);
}
