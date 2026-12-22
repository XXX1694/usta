#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_core::{
    EventId, PermissionDecision, ToolStatus, TraceEvent, TraceKind, TracePayload, UserReply,
};
use serde_json::{Value, json};

use support::{Rig, bash, by, rig, subagent};

const A: &str = "a0000000000000001";

fn commands(rig: &Rig) -> Vec<TraceEvent> {
    rig.rows()
        .into_iter()
        .filter(|row| row.kind == TraceKind::Command)
        .collect()
}

fn outcome(row: &TraceEvent) -> (Option<i32>, &str) {
    match &row.payload {
        TracePayload::Command {
            exit_code, output, ..
        } => (*exit_code, output.as_str()),
        _ => panic!("not a command"),
    }
}

fn running(rig: &Rig) -> Vec<String> {
    commands(rig)
        .into_iter()
        .filter(TraceEvent::is_running)
        .map(|row| row.summary)
        .collect()
}

async fn runs(rig: &mut Rig, call: Value) -> EventId {
    rig.told("PreToolUse", call).await;
    commands(rig).last().unwrap().id
}

fn answered(call: &Value, said: &str) -> Value {
    let mut done = call.clone();
    done["tool_response"] = json!({ "stdout": said, "stderr": "" });
    done
}

#[tokio::test(flavor = "multi_thread")]
async fn a_command_denied_on_its_card_does_not_run_on() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Clean up" }))
        .await;
    let own = runs(&mut rig, bash("toolu_own", "rm -r build")).await;
    let theirs = runs(&mut rig, by(A, bash("toolu_sub", "rm -r build"))).await;

    let mut request = by(A, bash("", "rm -r build"));
    request.as_object_mut().unwrap().remove("tool_use_id");
    let (held, card) = rig.asks(request).await;
    let TracePayload::Permission { request_id, .. } = card.payload else {
        panic!("not a permission card");
    };
    rig.bus.publish_reply(UserReply::Permission {
        session_id: rig.session.id,
        request_id,
        decision: PermissionDecision::Deny,
        reason: None,
    });
    assert!(held.await.unwrap().1.contains("\"deny\""));
    rig.quiet().await;

    let denied = rig.row(theirs);
    assert!(!denied.is_running());
    assert_eq!(outcome(&denied), (Some(1), "Not allowed"));
    assert!(rig.row(own).is_running());
}

#[tokio::test(flavor = "multi_thread")]
async fn an_interrupt_ends_the_commands_of_the_main_agent_only() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Build it" }))
        .await;
    rig.stops("It is on it.", &[subagent(A)]).await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Test it too" }))
        .await;
    let own = runs(&mut rig, bash("toolu_own", "sleep 100")).await;
    let theirs = runs(&mut rig, by(A, bash("toolu_sub", "make all"))).await;

    let after = rig.told("Interrupt", json!({ "source": "user" })).await;
    let stopped = rig.row(own);
    assert_eq!(outcome(&stopped), (Some(1), "Interrupted"));
    assert!(!stopped.is_running());
    assert!(rig.row(theirs).is_running());
    assert_eq!(after.activity.as_deref(), Some("1 subagent is working"));

    rig.told("SubagentStop", by(A, json!({}))).await;
    assert_eq!(running(&rig), Vec::<String>::new());
}

#[tokio::test(flavor = "multi_thread")]
async fn nothing_runs_on_after_a_turn_or_a_session_is_over() {
    for (event, extra) in [
        ("Stop", support::stop("Done.", &[])),
        ("UserPromptSubmit", json!({ "prompt": "Never mind" })),
        ("StopFailure", json!({ "error": "rate_limit" })),
        ("SessionEnd", json!({ "reason": "other" })),
    ] {
        let mut rig = rig().await;
        rig.told("UserPromptSubmit", json!({ "prompt": "Build it" }))
            .await;
        runs(&mut rig, bash("toolu_own", "sleep 100")).await;
        rig.told(event, extra).await;
        assert_eq!(running(&rig), Vec::<String>::new(), "{event}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_result_that_comes_late_still_lands_on_its_row() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Build it" }))
        .await;
    let call = bash("toolu_own", "make all");
    let row = runs(&mut rig, call.clone()).await;
    rig.told("Stop", support::stop("Done.", &[])).await;
    rig.told("PostToolUse", answered(&call, "built")).await;
    assert_eq!(commands(&rig).len(), 1);
    assert_eq!(outcome(&rig.row(row)), (Some(0), "built"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_start_heard_after_its_end_opens_no_second_row() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Look around" }))
        .await;
    let call = json!({
        "tool_name": "Read",
        "tool_use_id": "toolu_fast",
        "tool_input": { "file_path": "/work/harbor_app/lib/a.dart" },
    });
    rig.told("PostToolUse", answered(&call, "text")).await;
    rig.told("PreToolUse", call).await;
    let reads: Vec<TraceEvent> = rig
        .rows()
        .into_iter()
        .filter(|row| row.kind == TraceKind::ToolCall)
        .collect();
    assert_eq!(reads.len(), 1);
    assert!(!reads[0].is_running());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_result_nobody_told_is_not_shown_as_a_failure() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Build it" }))
        .await;
    let recall = json!({
        "tool_name": "mcp__memory__memory_list",
        "tool_use_id": "toolu_quiet",
        "tool_input": {},
    });
    rig.told("PreToolUse", recall).await;
    let own = runs(&mut rig, bash("toolu_own", "ls")).await;
    rig.told("Stop", support::stop("Done.", &[])).await;

    assert_eq!(outcome(&rig.row(own)), (None, ""));
    let quiet = rig
        .rows()
        .into_iter()
        .find(|row| row.kind == TraceKind::ToolCall)
        .unwrap();
    assert!(!quiet.is_running());
    assert!(matches!(
        quiet.payload,
        TracePayload::Tool {
            status: ToolStatus::Completed,
            output: None,
            ..
        }
    ));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_plan_leaves_its_card_and_no_row_of_a_tool() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Plan it" }))
        .await;
    let mut call = json!({
        "tool_name": "ExitPlanMode",
        "tool_use_id": "toolu_plan",
        "tool_input": { "plan": "Say hello" },
    });
    let session = rig.told("PreToolUse", call.clone()).await;
    assert_eq!(session.activity.as_deref(), Some("Plan ready for review"));
    let (_request, card) = rig.asks(call.clone()).await;
    call["tool_response"] = json!({ "plan": "Say hello" });
    rig.told("PostToolUse", call).await;

    let kinds: Vec<TraceKind> = rig.rows().iter().map(|row| row.kind).collect();
    assert_eq!(kinds, [TraceKind::Prompt, TraceKind::Permission]);
    assert!(rig.row(card.id).is_settled());
}
