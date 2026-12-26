use ade_core::AgentStatus;
use serde_json::{Value, json};

use crate::support::{Rig, by, report, rig, stop, subagent};

const A: &str = "a0000000000000001";

async fn is_told(rig: &mut Rig, words: &str) {
    let words: Value = json!({ "prompt": words });
    rig.told("UserPromptSubmit", words).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stop_is_remembered_until_the_person_writes_also_beside_a_helper() {
    let mut rig = rig().await;
    is_told(&mut rig, "Split the work").await;
    rig.stops("A helper is on it.", &[subagent(A)]).await;
    is_told(&mut rig, "Look at the total meanwhile").await;
    assert_eq!(rig.latest_session().stopped_at, None);

    let stopped = json!({ "source": "user", "reason": "stop" });
    let after = rig.told("Interrupt", stopped).await;
    assert_eq!(
        after.agent_status,
        AgentStatus::Working,
        "the helper goes on"
    );
    assert!(after.waits_for_subagents);
    assert!(after.stopped_at >= after.turn_started_at);

    rig.told("SubagentStop", by(A, json!({}))).await;
    rig.told("UserPromptSubmit", report(A)).await;
    let by_itself = rig.told("Stop", stop("The helper is done.", &[])).await;
    assert_eq!(by_itself.agent_status, AgentStatus::Idle);
    assert_eq!(by_itself.stopped_at, after.stopped_at, "nobody wrote");

    is_told(&mut rig, "Go on").await;
    assert_eq!(rig.latest_session().stopped_at, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_closed_in_the_terminal_is_a_stop_and_an_end_is_none() {
    let mut rig = rig().await;
    is_told(&mut rig, "Build it").await;
    let ended = rig.told("Stop", stop("Done.", &[])).await;
    assert_eq!(ended.stopped_at, None);
    is_told(&mut rig, "Now the tests").await;
    let closed = json!({ "source": "user", "reason": "permission_denied" });
    let closed = rig.told("Interrupt", closed).await;
    assert_eq!(closed.agent_status, AgentStatus::Idle);
    assert!(closed.stopped_at.is_some());
}
