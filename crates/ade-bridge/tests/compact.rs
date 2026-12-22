#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_core::{AgentStatus, TraceKind};
use serde_json::json;

use support::{Rig, rig, subagent};

async fn rested() -> Rig {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Rename the field" }))
        .await;
    rig.stops("Renamed.", &[]).await;
    rig
}

fn messages(rig: &Rig) -> usize {
    rig.rows()
        .iter()
        .filter(|row| row.kind == TraceKind::Message)
        .count()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_rested_session_rests_again_after_compacting() {
    for trigger in ["manual", "auto"] {
        let mut rig = rested().await;
        let during = rig.told("PreCompact", json!({ "trigger": trigger })).await;
        assert_eq!(during.agent_status, AgentStatus::Working);
        assert_eq!(
            during.activity.as_deref(),
            Some("Compacting the conversation")
        );
        let after = rig.told("PostCompact", json!({ "trigger": trigger })).await;
        assert_eq!(after.agent_status, AgentStatus::Idle, "{trigger}");
        assert_eq!(after.activity.as_deref(), Some("Renamed."));
        let started = rig
            .told("SessionStart", json!({ "source": "compact" }))
            .await;
        assert_eq!(started.activity.as_deref(), Some("Renamed."));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stop_around_a_compaction_changes_nothing() {
    for stop_first in [true, false] {
        let mut rig = rested().await;
        let manual = json!({ "trigger": "manual" });
        rig.told("PreCompact", manual.clone()).await;
        if stop_first {
            rig.stops("Renamed.", &[]).await;
            rig.told("PostCompact", manual).await;
        } else {
            rig.told("PostCompact", manual).await;
            rig.stops("Renamed.", &[]).await;
        }
        let after = rig.latest_session();
        assert_eq!(after.agent_status, AgentStatus::Idle, "{stop_first}");
        assert_eq!(after.activity.as_deref(), Some("Renamed."));
        assert_eq!(messages(&rig), 1);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_compact_command_that_came_as_a_prompt_rests_too() {
    let mut rig = rested().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "/compact" }))
        .await;
    let manual = json!({ "trigger": "manual" });
    rig.told("PreCompact", manual.clone()).await;
    let after = rig.told("PostCompact", manual).await;
    assert_eq!(after.agent_status, AgentStatus::Idle);
}

#[tokio::test(flavor = "multi_thread")]
async fn compacting_in_the_middle_of_a_turn_goes_on_working() {
    let mut rig = rested().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Now the tests" }))
        .await;
    let auto = json!({ "trigger": "auto" });
    rig.told("PreCompact", auto.clone()).await;
    let after = rig.told("PostCompact", auto.clone()).await;
    assert_eq!(after.agent_status, AgentStatus::Working);
    assert_eq!(
        after.activity.as_deref(),
        Some("Continuing after compacting")
    );

    rig.stops("It is on it.", &[subagent("a0000000000000001")])
        .await;
    rig.told("PreCompact", auto.clone()).await;
    let after = rig.told("PostCompact", auto).await;
    assert_eq!(after.agent_status, AgentStatus::Working);
    assert_eq!(after.activity.as_deref(), Some("1 subagent is working"));
}
