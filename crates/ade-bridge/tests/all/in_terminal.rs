use ade_core::{AgentStatus, TaskSession, UserReply};
use serde_json::{Value, json};

use crate::support::{self, Rig, bash, by, rig, waiting_card};

fn notice(kind: &str) -> Value {
    json!({ "message": "Claude needs your permission to use Bash", "notification_type": kind })
}

fn ended(mut call: Value) -> Value {
    call["tool_response"] = json!({ "stdout": "src", "stderr": "" });
    call
}

fn failed(mut call: Value) -> Value {
    call["error"] = "exit code 1".into();
    call
}

fn edit(id: &str) -> Value {
    json!({
        "tool_name": "Edit",
        "tool_use_id": id,
        "tool_input": { "file_path": "/work/a.rs", "old_string": "a", "new_string": "b" },
    })
}

async fn seen_answered(rig: &mut Rig) -> TaskSession {
    rig.bus.publish_reply(UserReply::AnsweredInTerminal {
        session_id: rig.session.id,
    });
    rig.quiet().await;
    rig.latest_session()
}

async fn asked_over(rig: &mut Rig, call: Value) -> TaskSession {
    rig.told("UserPromptSubmit", json!({ "prompt": "Build it" }))
        .await;
    rig.told("PreToolUse", call).await;
    let asked = rig.told("Notification", notice("permission_prompt")).await;
    assert!(asked.asks_in_its_terminal());
    asked
}

fn goes_on(session: &TaskSession) {
    assert_eq!(session.agent_status, AgentStatus::Working);
    assert_eq!(session.attention, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_is_over_when_its_tool_has_run() {
    for call in [bash("toolu_1", "ls"), edit("toolu_1")] {
        let mut rig = rig().await;
        asked_over(&mut rig, call.clone()).await;
        goes_on(&rig.told("PostToolUse", ended(call)).await);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_is_over_when_its_tool_has_failed() {
    let mut rig = rig().await;
    let call = bash("toolu_1", "make all");
    asked_over(&mut rig, call.clone()).await;
    goes_on(&rig.told("PostToolUseFailure", failed(call)).await);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_of_a_subagent_is_over_when_its_tool_has_run() {
    let mut rig = rig().await;
    let launch = json!({ "tool_name": "Agent", "tool_use_id": "toolu_launch",
        "tool_input": { "subagent_type": "general-purpose", "prompt": "Add it" } });
    rig.told("PreToolUse", launch).await;
    rig.told("SubagentStart", by("a1", json!({}))).await;
    let call = by("a1", bash("toolu_sub", "ls"));
    asked_over(&mut rig, call.clone()).await;
    goes_on(&rig.told("PostToolUse", ended(call)).await);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_form_of_a_server_is_over_when_it_is_filled_in() {
    for (opens, closes) in [
        ("elicitation_dialog", "elicitation_response"),
        ("elicitation_url_dialog", "elicitation_complete"),
    ] {
        let mut rig = rig().await;
        rig.told("UserPromptSubmit", json!({ "prompt": "Book it" }))
            .await;
        let asked = rig.told("Notification", notice(opens)).await;
        assert_eq!(asked.agent_status, AgentStatus::NeedsYou);
        goes_on(&rig.told("Notification", notice(closes)).await);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_stands_while_the_tools_of_others_end() {
    let mut rig = rig().await;
    rig.told("SubagentStart", by("a1", json!({}))).await;
    rig.told("PreToolUse", by("a1", bash("toolu_before", "ls")))
        .await;
    let call = bash("toolu_main", "make all");
    asked_over(&mut rig, call.clone()).await;
    let after = by("a1", bash("toolu_after", "pwd"));
    rig.told("PostToolUse", ended(by("a1", bash("toolu_before", "ls"))))
        .await;
    rig.told("PreToolUse", after.clone()).await;
    let still = rig.told("PostToolUse", ended(after)).await;
    assert!(still.asks_in_its_terminal());
    goes_on(&rig.told("PostToolUse", ended(call)).await);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_trouble_outlives_the_end_of_a_tool() {
    let mut rig = rig().await;
    let call = by("a1", bash("toolu_sub", "ls"));
    rig.told("SubagentStart", by("a1", json!({}))).await;
    asked_over(&mut rig, call.clone()).await;
    let error = json!({ "error": "server_error",
        "last_assistant_message": "API Error: 500 Internal server error" });
    rig.told("StopFailure", error).await;
    let after = rig.told("PostToolUse", ended(call)).await;
    assert_eq!(after.agent_status, AgentStatus::NeedsYou);
    assert!(after.trouble.is_some());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_is_over_when_the_window_saw_the_answer() {
    let mut rig = rig().await;
    asked_over(&mut rig, bash("toolu_1", "make all")).await;
    goes_on(&seen_answered(&mut rig).await);

    rig.told("PostToolUse", ended(bash("toolu_1", "make all")))
        .await;
    rig.told("PreToolUse", bash("toolu_2", "make test")).await;
    let next = rig.told("Notification", notice("permission_prompt")).await;
    assert!(next.asks_in_its_terminal(), "the next question is heard");
}

#[tokio::test(flavor = "multi_thread")]
async fn what_the_window_saw_neither_answers_a_card_nor_ends_a_trouble() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Build it" }))
        .await;
    let request = support::hook("PermissionRequest", bash("toolu_1", "make all"));
    let waiting = rig.open("/ask/PermissionRequest", &request).await;
    rig.until("the card", waiting_card).await;
    let session = seen_answered(&mut rig).await;
    assert_eq!(session.agent_status, AgentStatus::NeedsYou);
    drop(waiting);
    rig.quiet().await;

    let error = json!({ "error": "server_error",
        "last_assistant_message": "API Error: 500 Internal server error" });
    rig.told("StopFailure", error).await;
    let session = seen_answered(&mut rig).await;
    assert_eq!(session.agent_status, AgentStatus::NeedsYou);
    assert!(session.trouble.is_some());
}

async fn seen_asking(rig: &mut Rig) -> TaskSession {
    rig.bus.publish_reply(UserReply::AsksInTerminal {
        session_id: rig.session.id,
    });
    rig.quiet().await;
    rig.latest_session()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_the_window_saw_calls_the_person_until_it_is_answered() {
    let mut rig = rig().await;
    rig.told("SessionStart", json!({ "source": "startup" }))
        .await;
    let asked = seen_asking(&mut rig).await;
    assert!(asked.asks_in_its_terminal());
    let answered = seen_answered(&mut rig).await;
    assert_eq!(answered.agent_status, AgentStatus::Idle);
    assert_eq!(answered.attention, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_dialog_beside_a_card_is_no_second_question() {
    let mut rig = rig().await;
    let (request, card) = rig.asks(bash("toolu_1", "make")).await;
    let before = rig.latest_session();
    seen_asking(&mut rig).await;
    let after = rig.latest_session();
    assert_eq!(after.attention, before.attention);
    assert!(rig.row(card.id).is_running());
    request.abort();
}
