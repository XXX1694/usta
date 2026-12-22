#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(unix)]

mod support;

use ade_core::{AgentStatus, BusEvent, TraceEvent, TraceKind, TracePayload};
use serde_json::json;
use support::{bash, by, report, rig, subagent};

const AGENT_SESSION: &str = "d5d92d09-ddc1-400d-973d-c2442a887d76";

#[tokio::test(flavor = "multi_thread")]
async fn a_long_message_sent_as_a_paste_is_recorded_as_the_user_wrote_it() {
    let mut rig = rig().await;
    let prompt = json!({
        "hook_event_name": "UserPromptSubmit",
        "session_id": AGENT_SESSION,
        "prompt": "\n<pasted_content id=\"56a8\">\nRename the money type.\nKeep the tests green.\n</pasted_content id=\"56a8\">\n",
    });
    rig.send("/notify/UserPromptSubmit", &prompt.to_string())
        .await;
    let asked = rig
        .until("the prompt", |event| match event {
            BusEvent::Trace(trace) if trace.kind == TraceKind::Prompt => Some(trace.clone()),
            _ => None,
        })
        .await;
    rig.quiet().await;

    assert_eq!(asked.summary, "Rename the money type.");
    assert_eq!(
        asked.payload,
        TracePayload::Text {
            text: "Rename the money type.\nKeep the tests green.".to_owned()
        }
    );
    let session = rig.latest_session();
    assert_eq!(session.title, "Rename the money type.");
    assert_eq!(
        session.prompt,
        "Rename the money type.\nKeep the tests green."
    );
}

fn prompts(rows: &[TraceEvent]) -> Vec<&str> {
    rows.iter()
        .filter(|row| row.kind == TraceKind::Prompt)
        .map(|row| row.summary.as_str())
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_report_of_a_subagent_is_a_quiet_row_and_not_the_users_words() {
    let mut rig = rig().await;
    let agent = "a0000000000000001";
    rig.told("SubagentStart", by(agent, json!({}))).await;
    let told = rig.told("UserPromptSubmit", report(agent)).await;
    assert_eq!(told.agent_status, AgentStatus::Working);
    assert_eq!(
        (told.title.as_str(), told.prompt.as_str()),
        ("New session", "")
    );

    let rows = rig.rows();
    assert_eq!(prompts(&rows), Vec::<&str>::new());
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].kind, TraceKind::Subagent);
    assert_eq!(rows[0].agent, "general-purpose");
    assert_eq!(rows[0].summary, "Agent \"Add the sub function\" finished");
    assert!(!rows[0].is_running());
    assert_eq!(
        rows[0].payload,
        TracePayload::Text {
            text: "Added sub & its test.".to_owned()
        }
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_person_who_writes_about_the_tag_is_still_heard() {
    let mut rig = rig().await;
    let written = [
        "Why does <task-notification> show up in my chat?",
        "<task-notification> is shown as my message, fix it",
        "<task-notification>\nwhat is <task-id> for?\n</task-notification>",
        "Here it is again:\n<task-notification>\n<task-id>a1</task-id>\n<status>completed</status>\n<summary>Agent \"x\" finished</summary>\n</task-notification>",
        "<task-notification>\n<task-id>a1</task-id>\n<status>completed</status>\n<summary>Agent \"x\" finished</summary>\n</task-notification>\nThis came as my own message, why?",
    ];
    for prompt in written {
        rig.told("UserPromptSubmit", json!({ "prompt": prompt }))
            .await;
    }
    let rows = rig.rows();
    assert_eq!(prompts(&rows).len(), written.len());
    assert_eq!(rows.len(), written.len());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_report_does_not_reach_into_the_work_of_other_subagents() {
    let mut rig = rig().await;
    let (a, b) = ("a0000000000000001", "a0000000000000002");
    rig.told("UserPromptSubmit", json!({ "prompt": "Split the work" }))
        .await;
    rig.stops("Both are on it.", &[subagent(a), subagent(b)])
        .await;
    rig.told("PreToolUse", by(b, bash("toolu_b", "make all")))
        .await;
    rig.told("UserPromptSubmit", report(a)).await;
    let running: Vec<TraceEvent> = rig
        .rows()
        .into_iter()
        .filter(TraceEvent::is_running)
        .collect();
    assert_eq!(running.len(), 1);
    assert_eq!(running[0].summary, "make all");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_clock_of_a_turn_starts_with_the_words_of_the_user() {
    let mut rig = rig().await;
    let agent = "a0000000000000001";
    let first = rig
        .told("UserPromptSubmit", json!({ "prompt": "Split the work" }))
        .await;
    let started = first.turn_started_at.unwrap();
    rig.stops("It is on it.", &[subagent(agent)]).await;
    let reported = rig.told("UserPromptSubmit", report(agent)).await;
    assert_eq!(reported.turn_started_at, Some(started));

    rig.stops("Done.", &[]).await;
    let second = rig
        .told("UserPromptSubmit", json!({ "prompt": "Now the docs" }))
        .await;
    let restarted = second.turn_started_at.unwrap();
    assert!(restarted > started);

    rig.stops("Done.", &[]).await;
    let woken = rig.told("UserPromptSubmit", report(agent)).await;
    assert!(woken.turn_started_at.unwrap() > restarted);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_report_handed_back_by_a_subagent_is_not_the_users_words() {
    let mut rig = rig().await;
    let agent = "a0000000000000001";
    rig.told("UserPromptSubmit", json!({ "prompt": "Split the work" }))
        .await;
    rig.told("SubagentStart", by(agent, json!({}))).await;
    rig.told(
        "PreToolUse",
        by(
            agent,
            json!({ "tool_name": "SubagentHandback", "tool_use_id": "toolu_back", "tool_input": {} }),
        ),
    )
    .await;
    let prompt = format!(
        "<agent-message from=\"{agent}\">\n[Subagent hand-back] The text below is the final report \
         of a subagent this session delegated to. The report follows:\n  Added words.py.\n  \n  \
         ```python\n  def count(text):\n      return len(text.split())\n  ```\n</agent-message>"
    );
    let told = rig
        .told("UserPromptSubmit", json!({ "prompt": prompt }))
        .await;
    assert_eq!(told.prompt, "Split the work");

    let rows = rig.rows();
    assert_eq!(prompts(&rows), ["Split the work"]);
    assert_eq!(rows.len(), 2, "handing back is not a step of its own");
    assert_eq!(rows[1].kind, TraceKind::Subagent);
    assert_eq!(rows[1].agent, "general-purpose");
    assert_eq!(rows[1].summary, "Subagent reported back");
    assert_eq!(
        rows[1].payload,
        TracePayload::Text {
            text:
                "Added words.py.\n\n```python\ndef count(text):\n    return len(text.split())\n```"
                    .to_owned()
        }
    );
}
