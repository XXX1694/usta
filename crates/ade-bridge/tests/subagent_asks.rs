#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_core::{
    AgentStatus, BusEvent, PermissionDecision, TraceEvent, TraceKind, TracePayload, UserReply,
};
use serde_json::{Value, json};

use support::{Rig, bash, by, report, rig, subagent};

const A: &str = "a0000000000000001";
const B: &str = "a0000000000000002";

fn asking(command: &str) -> Value {
    json!({ "tool_name": "Bash", "tool_input": { "command": command } })
}

fn decision(row: &TraceEvent) -> Option<PermissionDecision> {
    match &row.payload {
        TracePayload::Permission { decision, .. } => *decision,
        _ => panic!("not a permission card"),
    }
}

fn answer(rig: &Rig, card: &TraceEvent, decision: PermissionDecision) {
    let TracePayload::Permission { request_id, .. } = &card.payload else {
        panic!("not a permission card");
    };
    rig.bus.publish_reply(UserReply::Permission {
        session_id: rig.session.id,
        request_id: request_id.clone(),
        decision,
        reason: None,
    });
}

#[tokio::test(flavor = "multi_thread")]
async fn a_subagents_card_outlives_whatever_the_main_agent_does() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Split the work" }))
        .await;
    let (request, card) = rig.asks(by(A, asking("rm -r build"))).await;

    let (status, stopped) = rig
        .stops("Both are on it.", &[subagent(A), subagent(B)])
        .await;
    assert_eq!(status, 204);
    assert_eq!(decision(&rig.row(card.id)), None);
    assert_eq!(stopped.agent_status, AgentStatus::NeedsYou);
    assert_eq!(
        stopped.attention.as_deref(),
        Some("Allow Bash: rm -r build")
    );

    let reported = rig.told("UserPromptSubmit", report(B)).await;
    assert_eq!(decision(&rig.row(card.id)), None);
    assert_eq!(reported.agent_status, AgentStatus::NeedsYou);

    let asked = rig
        .told("UserPromptSubmit", json!({ "prompt": "And the docs?" }))
        .await;
    assert_eq!(decision(&rig.row(card.id)), None);
    assert_eq!(asked.agent_status, AgentStatus::NeedsYou);

    let interrupted = rig.told("Interrupt", json!({ "source": "user" })).await;
    assert_eq!(decision(&rig.row(card.id)), None);
    assert_eq!(interrupted.agent_status, AgentStatus::NeedsYou);

    answer(&rig, &card, PermissionDecision::AllowOnce);
    let (status, body) = request.await.unwrap();
    assert_eq!(status, 200);
    assert!(body.contains("\"allow\""), "{body}");
    rig.quiet().await;
    assert_eq!(rig.latest_session().agent_status, AgentStatus::Working);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_card_goes_with_the_agent_that_opened_it() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Split the work" }))
        .await;
    let (_main, own) = rig.asks(asking("ls")).await;
    let (_a, of_a) = rig.asks(by(A, asking("rm -r build"))).await;
    let (_b, of_b) = rig.asks(by(B, asking("rm -r dist"))).await;

    rig.told("SubagentStop", by(A, json!({}))).await;
    assert_eq!(
        decision(&rig.row(of_a.id)),
        Some(PermissionDecision::Cancelled)
    );
    assert_eq!(decision(&rig.row(of_b.id)), None);
    assert_eq!(decision(&rig.row(own.id)), None);

    rig.stops("Done.", &[subagent(B)]).await;
    assert_eq!(
        decision(&rig.row(own.id)),
        Some(PermissionDecision::Cancelled)
    );
    assert_eq!(decision(&rig.row(of_b.id)), None);

    rig.told("SessionEnd", json!({ "reason": "other" })).await;
    assert_eq!(
        decision(&rig.row(of_b.id)),
        Some(PermissionDecision::Cancelled)
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn the_same_command_of_another_agent_does_not_answer_a_card() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Split the work" }))
        .await;
    let (_request, card) = rig.asks(by(A, asking("cargo test"))).await;

    let mut ran = bash("toolu_main", "cargo test");
    ran["tool_response"] = json!({ "stdout": "ok", "stderr": "" });
    let after = rig.told("PostToolUse", ran.clone()).await;
    assert_eq!(decision(&rig.row(card.id)), None);
    assert_eq!(after.agent_status, AgentStatus::NeedsYou);

    ran["tool_use_id"] = "toolu_sub".into();
    let after = rig.told("PostToolUse", by(A, ran)).await;
    assert_eq!(
        decision(&rig.row(card.id)),
        Some(PermissionDecision::AllowOnce)
    );
    assert_eq!(after.agent_status, AgentStatus::Working);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_card_and_the_rows_of_a_subagent_point_at_its_launch() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Split the work" }))
        .await;
    let launch = |id: &str, what: &str| {
        json!({
            "tool_name": "Agent",
            "tool_use_id": id,
            "tool_input": {
                "description": what,
                "subagent_type": "general-purpose",
                "run_in_background": true,
            },
        })
    };
    for (tool, agent, what) in [
        ("toolu_a", A, "Add the sub function"),
        ("toolu_b", B, "Write the docs"),
    ] {
        rig.told("PreToolUse", launch(tool, what)).await;
        let mut launched = launch(tool, what);
        launched["tool_response"] =
            json!({ "isAsync": true, "status": "async_launched", "agentId": agent });
        rig.told("PostToolUse", launched).await;
        rig.told("SubagentStart", by(agent, json!({}))).await;
    }
    let launches: Vec<TraceEvent> = rig
        .rows()
        .into_iter()
        .filter(|row| row.kind == TraceKind::Subagent)
        .collect();
    assert_eq!(launches.len(), 2);
    assert!(launches.iter().all(|row| row.agent == "claude"));

    rig.told("PreToolUse", by(B, bash("toolu_ls", "ls"))).await;
    let (_request, card) = rig.asks(by(B, asking("ls"))).await;
    rig.told("PreToolUse", bash("toolu_own", "pwd")).await;

    assert_eq!(card.agent, "general-purpose");
    assert_eq!(card.parent_id, Some(launches[1].id));
    let commands: Vec<TraceEvent> = rig
        .rows()
        .into_iter()
        .filter(|row| row.kind == TraceKind::Command)
        .collect();
    assert_eq!(commands[0].agent, "general-purpose");
    assert_eq!(commands[0].parent_id, Some(launches[1].id));
    assert_eq!(commands[1].agent, "claude");
    assert_eq!(commands[1].parent_id, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_card_of_a_subagent_the_turn_waited_for_goes_with_its_hook() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Look around" }))
        .await;
    rig.told("SubagentStart", by(A, json!({}))).await;
    let (request, card) = rig.asks(by(A, asking("ls"))).await;
    rig.told("Interrupt", json!({ "source": "user" })).await;
    assert_eq!(decision(&rig.row(card.id)), None);

    request.abort();
    rig.until("the card to close", |event| match event {
        BusEvent::Trace(trace) if trace.id == card.id && !trace.is_running() => Some(()),
        _ => None,
    })
    .await;
    rig.quiet().await;
    let after = rig.latest_session();
    assert_eq!(after.agent_status, AgentStatus::Idle);
    assert_eq!(after.activity.as_deref(), Some("Interrupted"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_failed_turn_keeps_asking_for_the_user_while_subagents_come_and_go() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Split the work" }))
        .await;
    rig.told("SubagentStart", by(A, json!({}))).await;
    let failed = rig
        .told("StopFailure", json!({ "error": "rate_limit" }))
        .await;
    let asked = Some("The turn stopped: rate_limit");
    assert_eq!(failed.attention.as_deref(), asked);

    rig.told("PreToolUse", by(A, bash("toolu_a", "ls"))).await;
    let unnamed = json!({ "agent_id": "a9", "agent_type": "" });
    rig.told("SubagentStop", unnamed).await;
    rig.told("SubagentStop", by(A, json!({}))).await;
    let after = rig.latest_session();
    assert_eq!(after.agent_status, AgentStatus::NeedsYou);
    assert_eq!(after.attention.as_deref(), asked);

    rig.told("StopFailure", by(B, json!({ "error": "server_error" })))
        .await;
    assert_eq!(rig.latest_session().attention.as_deref(), asked);
    let errors: Vec<String> = rig
        .rows()
        .into_iter()
        .filter(|row| row.kind == TraceKind::Error)
        .map(|row| row.agent)
        .collect();
    assert_eq!(errors, ["claude", "general-purpose"]);
}
