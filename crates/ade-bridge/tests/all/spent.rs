use ade_core::{AgentSpent, BusEvent};
use serde_json::{Value, json};

use crate::support::{Rig, by, rig, subagent};

const A: &str = "a0000000000000001";

fn spent(rig: &Rig) -> Vec<AgentSpent> {
    rig.seen
        .iter()
        .filter_map(|event| match event {
            BusEvent::AgentSpent(_, spent) => Some(AgentSpent::clone(spent)),
            _ => None,
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn the_status_line_tells_what_the_session_cost_and_how_the_cache_held() {
    let mut rig = rig().await;
    let line = json!({
        "session_id": "s",
        "model": { "id": "claude-opus-5-6", "display_name": "Opus 5.6" },
        "cost": { "total_cost_usd": 1.25, "total_duration_ms": 1 },
        "prompt_cache": {
            "hit_ratio": 0.914, "misses": 2, "warm": true,
            "last_miss_cause": { "causes": ["model_changed"], "tools_added": [] },
        },
    });
    rig.send("/status/", &line.to_string()).await;
    rig.quiet().await;
    let told = rig.latest_session().spent.unwrap();
    assert!((told.dollars - 1.25).abs() < f64::EPSILON);
    assert_eq!((told.cache_hit_percent, told.cache_misses), (Some(91), 2));
    assert_eq!(told.last_miss.as_deref(), Some("model_changed"));

    rig.send("/status/", &json!({ "session_id": "s" }).to_string())
        .await;
    rig.quiet().await;
    assert!(rig.latest_session().spent.is_some());
}

#[tokio::test(flavor = "multi_thread")]
async fn the_status_line_names_the_pr_of_the_branch() {
    let mut rig = rig().await;
    let page = "https://github.com/harbor/app/pull/42";
    for (pr, number) in [
        (
            json!({ "number": 42, "url": page, "review_state": "pending" }),
            Some(42),
        ),
        (
            json!({ "number": 42, "url": page, "review_state": "PAUSED", "kind": 7 }),
            Some(42),
        ),
        (
            json!({ "number": 42, "url": "https://evil.example/pull/42" }),
            None,
        ),
        (json!({ "url": page }), Some(42)),
        (json!(["42"]), None),
        (json!({ "url": page }), Some(42)),
        (json!(null), None),
    ] {
        let line = json!({ "session_id": "s", "pr": pr });
        rig.send("/status/", &line.to_string()).await;
        rig.quiet().await;
        let told = rig.latest_session().pr;
        assert_eq!(told.map(|pr| pr.number), number, "{line}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn what_a_subagent_used_is_told_for_a_launch_that_waited_and_for_one_that_did_not() {
    let mut rig = rig().await;
    rig.told("SubagentStart", by(A, json!({}))).await;
    rig.told(
        "PostToolUse",
        json!({
            "tool_name": "Agent",
            "tool_use_id": "toolu_1",
            "tool_input": { "subagent_type": "general-purpose" },
            "tool_response": {
                "status": "completed", "agentId": A, "resolvedModel": "claude-sonnet-5-6",
                "totalTokens": 31_000, "totalToolUseCount": 7, "totalDurationMs": 45_000,
            },
        }),
    )
    .await;
    let told = spent(&rig);
    assert_eq!(told.len(), 1);
    assert_eq!(told[0].model.as_deref(), Some("claude-sonnet-5-6"));
    assert_eq!(
        (told[0].last_context_tokens, told[0].tool_calls),
        (31_000, 7)
    );

    rig.stops("It is on it.", &[subagent(A)]).await;
    let report = format!(
        "<task-notification>\n<task-id>{A}</task-id>\n<status>completed</status>\n\
         <summary>Agent finished</summary>\n<usage><subagent_tokens>52000</subagent_tokens>\
         <tool_uses>9</tool_uses><duration_ms>61000</duration_ms></usage>\n</task-notification>"
    );
    rig.told("UserPromptSubmit", json!({ "prompt": report }))
        .await;
    let told = spent(&rig);
    assert_eq!(told.len(), 2);
    assert_eq!(
        (told[1].last_context_tokens, told[1].milliseconds),
        (52_000, 61_000)
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_odd_cost_or_cache_does_not_cost_the_whole_status_line() {
    let line = |cost: &Value, cache: &Value| {
        json!({
            "session_id": "s",
            "model": { "id": "claude-opus-5-6", "display_name": "Opus 5.6" },
            "context_window": { "context_window_size": 200_000, "used_percentage": 40.0 },
            "cost": cost,
            "prompt_cache": cache,
        })
        .to_string()
    };
    let cost = json!({ "total_cost_usd": 1.25 });
    let warm = json!({ "hit_ratio": 0.9, "misses": 2 });
    for odd in [
        json!("1.25"),
        json!(1.25),
        json!([1.25]),
        json!({ "total_cost_usd": "1.25" }),
    ] {
        let mut rig = rig().await;
        rig.send("/status/", &line(&odd, &warm)).await;
        rig.quiet().await;
        let told = rig.latest_session();
        assert!(told.context.is_some(), "{odd} cost the whole line");
        assert_eq!(told.model.as_deref(), Some("Opus 5.6"), "{odd}");
        assert_eq!(told.spent, None, "{odd}");
    }
    for (odd, hit, misses) in [
        (json!("warm"), None, 0),
        (json!([0.9, 2]), None, 0),
        (json!({ "hit_ratio": "high", "misses": 2 }), None, 2),
        (json!({ "hit_ratio": 0.9, "misses": -1 }), Some(90), 0),
        (
            json!({ "hit_ratio": 0.9, "misses": 2, "last_miss_cause": "model_changed" }),
            Some(90),
            2,
        ),
        (
            json!({ "hit_ratio": 0.9, "misses": 2, "last_miss_cause": { "causes": "tools" } }),
            Some(90),
            2,
        ),
    ] {
        let mut rig = rig().await;
        rig.send("/status/", &line(&cost, &odd)).await;
        rig.quiet().await;
        let told = rig.latest_session();
        assert!(told.context.is_some(), "{odd} cost the whole line");
        let spent = told.spent.unwrap();
        assert!((spent.dollars - 1.25).abs() < f64::EPSILON);
        assert_eq!((spent.cache_hit_percent, spent.cache_misses), (hit, misses));
        assert_eq!(spent.last_miss, None, "{odd}");
    }
}
