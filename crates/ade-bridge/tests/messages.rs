#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_core::{TraceKind, TracePayload};
use serde_json::{Value, json};

use support::{Rig, bash, by, report, rig, subagent};

const A: &str = "a0000000000000001";

fn said(message: &str, index: u32, last: bool, delta: &str) -> Value {
    json!({
        "turn_id": "7a000000",
        "message_id": message,
        "index": index,
        "final": last,
        "delta": delta,
    })
}

fn messages(rig: &Rig) -> Vec<(String, bool)> {
    rig.rows()
        .into_iter()
        .filter(|row| row.kind == TraceKind::Message)
        .map(|row| {
            let running = row.is_running();
            match row.payload {
                TracePayload::Text { text } => (text, running),
                _ => panic!("a message has text"),
            }
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_message_stays_whole_while_a_subagent_uses_tools() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Split the work" }))
        .await;
    rig.told("MessageDisplay", said("m1", 0, false, "The first half, "))
        .await;
    rig.told("PreToolUse", by(A, bash("toolu_sub", "ls"))).await;
    let mut edit = by(
        A,
        json!({
            "tool_name": "Edit",
            "tool_use_id": "toolu_edit",
            "tool_input": { "file_path": "/work/harbor_app/a.dart" },
        }),
    );
    edit["tool_response"] = json!({ "filePath": "/work/harbor_app/a.dart" });
    rig.told("PostToolUse", edit).await;
    assert_eq!(messages(&rig), [("The first half, ".to_owned(), true)]);

    let whole = "The first half, and the second.";
    rig.told("MessageDisplay", said("m1", 1, true, "and the second."))
        .await;
    rig.stops(whole, &[subagent(A)]).await;
    assert_eq!(messages(&rig), [(whole.to_owned(), false)]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_piece_overtaken_by_the_next_tool_still_joins_its_message() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Look around" }))
        .await;
    rig.told("MessageDisplay", said("m1", 0, false, "Let me look "))
        .await;
    rig.told("PreToolUse", bash("toolu_own", "ls")).await;
    rig.told("MessageDisplay", said("m1", 1, true, "around."))
        .await;
    assert_eq!(messages(&rig), [("Let me look around.".to_owned(), false)]);

    rig.told("MessageDisplay", said("m2", 0, true, "Nothing here."))
        .await;
    rig.stops("Nothing here.", &[]).await;
    assert_eq!(
        messages(&rig),
        [
            ("Let me look around.".to_owned(), false),
            ("Nothing here.".to_owned(), false),
        ]
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_piece_that_arrives_after_the_stop_does_not_repeat_the_answer() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Report" }))
        .await;
    let whole = "Both modules are in. All 13 tests pass. Nothing is committed.";
    rig.told(
        "MessageDisplay",
        said("m1", 0, false, "Both modules are in. "),
    )
    .await;
    rig.told(
        "MessageDisplay",
        said("m1", 2, true, "Nothing is committed."),
    )
    .await;
    rig.stops(whole, &[]).await;
    rig.told(
        "MessageDisplay",
        said("m1", 1, false, "All 13 tests pass. "),
    )
    .await;
    assert_eq!(messages(&rig), [(whole.to_owned(), false)]);
}

#[tokio::test(flavor = "multi_thread")]
async fn what_the_agent_says_after_a_report_is_not_taken_for_its_last_answer() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Split the work" }))
        .await;
    let started = "I have started the work.";
    rig.stops(started, &[subagent(A)]).await;
    rig.told("UserPromptSubmit", report(A)).await;
    rig.told("MessageDisplay", said("m2", 0, false, "I")).await;
    let rest = " checked the diff: two tests fail.";
    rig.told("MessageDisplay", said("m2", 1, true, rest)).await;
    let checked = format!("I{rest}");
    let told = [(started.to_owned(), false), (checked.clone(), false)];
    assert_eq!(messages(&rig), told);
    rig.stops(&checked, &[]).await;
    assert_eq!(messages(&rig), told);
}
