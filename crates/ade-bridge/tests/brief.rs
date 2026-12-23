#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use ade_core::{ProjectId, TaskSession, TraceKind, TracePayload};
use ade_project::{Approvals, Check, Gates};
use serde_json::{Value, json};

use support::{Rig, bash, by, hook, rig};

const A: &str = "a0000000000000001";
const B: &str = "a0000000000000002";

async fn context(rig: &Rig, event: &str, extra: Value) -> Option<String> {
    let (status, body) = rig
        .send(&format!("/ask/{event}"), &hook(event, extra))
        .await;
    if status == 204 {
        return None;
    }
    let answer: Value = serde_json::from_str(&body).unwrap();
    let told = &answer["hookSpecificOutput"];
    assert_eq!(told["hookEventName"], event);
    assert_eq!(told["permissionDecision"], Value::Null);
    Some(told["additionalContext"].as_str().unwrap().to_owned())
}

fn edit(path: &str, before: &str, after: &str) -> Value {
    json!({
        "tool_name": "Edit",
        "tool_use_id": format!("toolu_{before}_{after}"),
        "tool_input": { "file_path": path, "old_string": before, "new_string": after },
        "tool_response": { "filePath": path, "structuredPatch": [] },
    })
}

async fn fails(rig: &mut Rig, command: &str, error: &str) {
    let mut call = bash("toolu_make", command);
    call["error"] = error.into();
    rig.told("PostToolUseFailure", call).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn after_compaction_the_agent_gets_the_facts_and_a_fresh_start_gets_none() {
    let mut rig = rig().await;
    let compact = || json!({ "source": "compact" });
    assert_eq!(context(&rig, "SessionStart", compact()).await, None);

    rig.told(
        "UserPromptSubmit",
        json!({ "prompt": "Add coupons\nto the cart" }),
    )
    .await;
    for (id, title) in [("1", "Read the cart"), ("2", "Add the code field")] {
        rig.told(
            "TaskCreated",
            json!({ "task_id": id, "task_subject": title }),
        )
        .await;
    }
    rig.told(
        "TaskCompleted",
        json!({ "task_id": "1", "task_subject": "Read the cart" }),
    )
    .await;
    rig.told(
        "PostToolUse",
        edit("/Users/dev/work/harbor/src/cart.rs", "a", "b"),
    )
    .await;
    let told = context(&rig, "SessionStart", compact()).await.unwrap();
    for part in [
        "Asked last: Add coupons to the cart",
        "Task list, 1 of 2 done:",
        "open: Add the code field",
        "Files edited so far: src/cart.rs",
    ] {
        assert!(told.contains(part), "{part} is missing in {told}");
    }
    assert!(!told.contains("Read the cart"), "{told}");
    assert!(told.chars().count() <= 1_500);
    let fresh = context(&rig, "SessionStart", json!({ "source": "startup" })).await;
    assert_eq!(fresh, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_new_session_hears_which_checks_run_by_themselves() {
    let mut rig = rig().await;
    let project = ProjectId::new();
    let gates = Gates::of([Check::new("tests", "cargo test --quiet")]);
    Approvals::at(rig.home.path())
        .approve(project, &gates)
        .unwrap();
    let mut session = TaskSession::clone(&rig.session);
    session.project_id = Some(project);
    session.touch();
    session.updated_at += Duration::from_millis(5);
    rig.bus.publish_session(session);
    rig.quiet().await;
    let told = context(&rig, "SessionStart", json!({ "source": "startup" })).await;
    assert_eq!(
        told.as_deref(),
        Some(
            "Facts from Usta about this session:\n\
             - Usta runs these checks itself when you stop: `cargo test --quiet`"
        )
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_long_session_still_fits_into_a_short_brief() {
    let mut rig = rig().await;
    rig.told(
        "UserPromptSubmit",
        json!({ "prompt": "word ".repeat(2_000) }),
    )
    .await;
    for number in 0..40 {
        let title = format!("Step {number} {}", "of a long plan ".repeat(12));
        rig.told(
            "TaskCreated",
            json!({ "task_id": number, "task_subject": title }),
        )
        .await;
        let path = format!("/Users/dev/work/harbor/src/deep/folder/module_{number}.rs");
        rig.told("PostToolUse", edit(&path, "a", "b")).await;
    }
    let told = context(&rig, "SessionStart", json!({ "source": "resume" }))
        .await
        .unwrap();
    assert!(told.chars().count() <= 1_500, "{}", told.chars().count());
    assert!(told.contains("0 of 40 done"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_subagent_hears_who_else_works_and_what_was_edited() {
    let mut rig = rig().await;
    assert_eq!(context(&rig, "SubagentStart", by(A, json!({}))).await, None);
    rig.told("SubagentStart", by(A, json!({}))).await;
    rig.told(
        "PostToolUse",
        by(A, edit("/Users/dev/work/harbor/src/cart.rs", "a", "b")),
    )
    .await;
    let told = context(&rig, "SubagentStart", by(B, json!({})))
        .await
        .unwrap();
    assert!(told.contains("src/cart.rs"), "{told}");
    assert!(
        told.contains("Subagents at work now: general-purpose"),
        "{told}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_command_that_fails_the_same_way_three_times_is_told_once_to_both() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Fix it" }))
        .await;
    for seconds in ["0.41s", "0.52s"] {
        fails(
            &mut rig,
            "make",
            &format!("Exit code 2\nno rule\nin {seconds}"),
        )
        .await;
    }
    let next = || bash("toolu_next", "make");
    assert_eq!(context(&rig, "PreToolUse", next()).await, None);
    fails(&mut rig, "make", "Exit code 2\nno rule\nin 0.63s").await;
    let told = context(&rig, "PreToolUse", next()).await.unwrap();
    assert!(told.contains("`make` has failed three times"), "{told}");
    assert_eq!(context(&rig, "PreToolUse", next()).await, None);

    rig.quiet().await;
    let warnings: Vec<_> = rig
        .rows()
        .into_iter()
        .filter(|row| row.kind == TraceKind::Error)
        .collect();
    assert_eq!(warnings.len(), 1);
    assert_eq!(warnings[0].summary, "The agent goes round in circles");
    assert!(matches!(&warnings[0].payload, TracePayload::Text { text } if text.contains("make")));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_file_changed_there_and_back_is_noticed_and_told_to_the_one_who_did_it() {
    let mut rig = rig().await;
    rig.told("SubagentStart", by(A, json!({}))).await;
    let path = "/Users/dev/work/harbor/src/cart.rs";
    for (before, after) in [("a", "b"), ("b", "a"), ("a", "b")] {
        rig.told("PostToolUse", by(A, edit(path, before, after)))
            .await;
    }
    let main = context(&rig, "PreToolUse", bash("toolu_1", "ls")).await;
    assert_eq!(main, None);
    let told = context(&rig, "PreToolUse", by(A, bash("toolu_2", "ls")))
        .await
        .unwrap();
    assert!(told.contains("cart.rs"), "{told}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_second_subagent_in_the_same_circle_is_told_too_and_a_pass_starts_anew() {
    let mut rig = rig().await;
    let tries = |call: Value, times: usize| vec![call; times];
    let circles = |rig: &Rig| {
        let rows = rig.rows().into_iter();
        rows.filter(|row| row.kind == TraceKind::Error).count()
    };
    for (told, agent) in [(1, A), (2, B)] {
        rig.told("SubagentStart", by(agent, json!({}))).await;
        for mut call in tries(by(agent, bash("toolu_make", "make")), 4) {
            call["error"] = "Exit code 2\nno rule".into();
            rig.told("PostToolUseFailure", call).await;
        }
        let next = by(agent, bash("toolu_next", "make"));
        let fact = context(&rig, "PreToolUse", next).await;
        assert!(fact.is_some(), "{agent} was not told");
        assert_eq!(circles(&rig), told);
    }
    let mut launched = by(A, bash("toolu_launch", "make"));
    launched["tool_input"]["run_in_background"] = true.into();
    for (call, told) in [(launched, 2), (by(A, bash("toolu_pass", "make")), 3)] {
        rig.told("PostToolUse", call).await;
        for mut call in tries(by(A, bash("toolu_make", "make")), 3) {
            call["error"] = "Exit code 2\nno rule".into();
            rig.told("PostToolUseFailure", call).await;
        }
        assert_eq!(circles(&rig), told);
    }
}
