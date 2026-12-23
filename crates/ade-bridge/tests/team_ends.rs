#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(unix)]

mod support;

use ade_core::{Party, Standing, SubagentState, Timeline, TimelineItem, WordKind};
use serde_json::{Value, json};

use support::team::{A, B, expected, launch, launched, member, picture, stopped, told};
use support::{Rig, bash, by, rig, subagent};

fn apart(what: &str) -> Value {
    json!({ "description": what, "run_in_background": true })
}

async fn two_at_work() -> Rig {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Port it" }))
        .await;
    for (call, what, agent) in [("toolu_a", "Port one", A), ("toolu_b", "Port two", B)] {
        rig.told("PreToolUse", launch(call, apart(what))).await;
        rig.told("PostToolUse", launched(call, apart(what), agent))
            .await;
        rig.told("SubagentStart", by(agent, json!({}))).await;
    }
    rig
}

fn in_the_chat(rig: &Rig) -> Vec<SubagentState> {
    let mut timeline = Timeline::default();
    for row in rig.rows() {
        timeline.apply(std::sync::Arc::new(row));
    }
    let agents = timeline.items().iter().filter_map(|item| match item {
        TimelineItem::Subagent(agent) => Some(agent.state()),
        _ => None,
    });
    agents.collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn an_agent_the_end_of_a_turn_no_longer_names_has_left() {
    let mut rig = two_at_work().await;
    let (_, after) = rig.stops("Both are on it.", &[subagent(B)]).await;
    assert_eq!(after.activity.as_deref(), Some("1 subagent working"));
    let seen = picture(&rig);
    assert_eq!(member(&seen, A).standing(), Standing::Left);
    assert_eq!(seen.at_work(), 1);
    assert_eq!(
        in_the_chat(&rig),
        [SubagentState::Left, SubagentState::Working]
    );

    rig.told("SubagentStop", by(A, stopped("Ported after all.")))
        .await;
    let seen = picture(&rig);
    assert_eq!(member(&seen, A).standing(), Standing::Done);
    assert_eq!(member(&seen, A).report().unwrap().1, "Ported after all.");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_end_that_is_told_twice_is_one_report() {
    let mut rig = two_at_work().await;
    for _ in 0..2 {
        rig.told("SubagentStop", by(A, stopped("Ported."))).await;
    }
    let once = [
        (WordKind::Task, "main", "A"),
        (WordKind::Task, "main", "B"),
        (WordKind::Report, "A", "main"),
    ];
    assert_eq!(told(&picture(&rig)), expected(&once));
}

fn hand_back(agent: &str, said: &str) -> String {
    format!(
        "<agent-message from=\"{agent}\">\n[Subagent hand-back] It is done. \
         The report follows:\n  {said}\n</agent-message>"
    )
}

#[tokio::test(flavor = "multi_thread")]
async fn a_late_hand_back_of_the_first_round_does_not_end_the_second() {
    let mut rig = two_at_work().await;
    rig.told("SubagentStop", by(A, stopped("Ported."))).await;
    let letter = json!({
        "tool_name": "SendMessage", "tool_use_id": "toolu_m",
        "tool_input": { "to": A, "message": "And build it" },
    });
    rig.told("PreToolUse", letter.clone()).await;
    let mut woke = letter;
    woke["tool_response"] = json!({ "success": true, "resumedAgentId": A });
    rig.told("PostToolUse", woke).await;
    rig.told("SubagentStart", by(A, json!({}))).await;
    rig.told("PreToolUse", by(A, bash("toolu_x", "make"))).await;

    rig.told(
        "UserPromptSubmit",
        json!({ "prompt": hand_back(A, "Ported, seven tests.") }),
    )
    .await;
    let seen = picture(&rig);
    let first = member(&seen, A);
    assert_eq!((first.standing(), first.rounds()), (Standing::Works, 2));
    assert_eq!(first.report().unwrap().1, "Ported, seven tests.");
}

#[tokio::test(flavor = "multi_thread")]
async fn whoever_writes_is_never_taken_for_the_main_agent() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Ask docs" }))
        .await;
    let named = json!({ "description": "Write the docs", "name": "docs" });
    rig.told("PostToolUse", launched("toolu_a", named, A)).await;
    for from in ["docs", "a00000000000000ff"] {
        let wrote = format!("<agent-message from=\"{from}\">\nHalf way there.\n</agent-message>");
        rig.told("UserPromptSubmit", json!({ "prompt": wrote }))
            .await;
    }
    let seen = picture(&rig);
    let wrote = seen.words.iter().filter(|it| it.kind == WordKind::Message);
    let from: Vec<&Party> = wrote.map(|word| &word.from).collect();
    let docs = Party::Member(member(&seen, A).key().unwrap());
    let stranger = Party::Stranger("a00000000000000ff".to_owned());
    assert_eq!(from, [&docs, &stranger]);
}

#[tokio::test(flavor = "multi_thread")]
async fn whom_the_person_stopped_has_not_failed() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Look around" }))
        .await;
    let task = json!({ "description": "Read the core" });
    rig.told("PreToolUse", launch("toolu_a", task)).await;
    rig.told("SubagentStart", by(A, json!({}))).await;
    rig.told("PreToolUse", by(A, bash("toolu_1", "ls"))).await;
    rig.told("Interrupt", json!({ "source": "user" })).await;
    let seen = picture(&rig);
    let one = member(&seen, A);
    assert_eq!(one.standing(), Standing::Stopped);
    assert!(one.failures().is_empty() && one.fault().is_none());
    let told_of_a_fault = seen.words.iter().any(|it| it.kind == WordKind::Fault);
    assert!(!told_of_a_fault);
    assert_eq!(in_the_chat(&rig), [SubagentState::Stopped]);
}
