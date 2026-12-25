use ade_core::{
    AgentStatus, BusEvent, BusRecv, PermissionDecision, QuestionAnswer, TraceKind, TracePayload,
    UserReply,
};
use serde_json::{Value, json};

use crate::support::{self, Rig, bash, by, fixture, hook, rig, stop};

fn approval(event: &BusEvent) -> Option<UserReply> {
    let BusEvent::Trace(row) = event else {
        return None;
    };
    let session_id = row.session_id;
    match &row.payload {
        TracePayload::Permission {
            request_id,
            decision: None,
            ..
        } => Some(UserReply::Permission {
            session_id,
            request_id: request_id.clone(),
            decision: PermissionDecision::AllowOnce,
            reason: None,
        }),
        TracePayload::Question {
            request_id,
            answer: None,
            ..
        } => Some(UserReply::Question {
            session_id,
            request_id: request_id.clone(),
            answer: QuestionAnswer::Chosen { index: 0 },
        }),
        _ => None,
    }
}

type Shown = (TraceKind, String, String, TracePayload);

async fn played(name: &str, change: impl Fn(&mut Value)) -> Vec<Shown> {
    let mut rig = rig().await;
    for mut step in fixture(name) {
        change(&mut step.body);
        let (port, token) = (rig.bridge.port().unwrap(), rig.bridge.token().to_owned());
        let session = rig.session.id.to_string();
        let (path, body) = (rig.path(&step), step.body.to_string());
        let mut request = tokio::spawn(async move {
            support::post(port, &path, Some(&token), Some(&session), &body).await
        });
        let status = loop {
            tokio::select! {
                answered = &mut request => break answered.unwrap().0,
                heard = rig.heard.recv() => if let BusRecv::Event(event) = heard {
                    approval(&event).map(|reply| rig.bus.publish_reply(reply));
                    rig.seen.push(event);
                }
            }
        };
        assert!(matches!(status, 200 | 204), "{name}: {status}");
    }
    rig.quiet().await;
    rig.rows()
        .into_iter()
        .map(|row| (row.kind, row.agent, row.summary, row.payload))
        .collect()
}

fn with_news(body: &mut Value) {
    let news = [
        ("a_new_number", json!(7)),
        ("a_new_nothing", Value::Null),
        ("a_new_list", json!([1, { "a": [] }])),
        ("aNewObject", json!({ "type": "x", "prompt": "no" })),
    ];
    let places = ["", "/context_window", "/effort", "/background_tasks/0"];
    for place in places {
        if let Some(Value::Object(fields)) = body.pointer_mut(place) {
            fields.extend(news.iter().map(|(key, it)| ((*key).to_owned(), it.clone())));
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn fields_nobody_knows_yet_change_no_row_of_a_recorded_session() {
    for name in ["bash.jsonl", "edits.jsonl", "background_subagent.jsonl"] {
        let (usual, newer) = tokio::join!(played(name, |_| {}), played(name, with_news));
        assert!(usual.len() > 3, "{name}");
        assert_eq!(usual, newer, "{name}");
    }
}

async fn still_works(rig: &mut Rig) {
    let asked = json!({ "prompt": "And now?" });
    let working = rig.told("UserPromptSubmit", asked).await;
    assert_eq!(working.agent_status, AgentStatus::Working);
    let (status, done) = rig.stops("All good", &[]).await;
    assert_eq!(status, 204);
    assert_eq!(done.agent_status, AgentStatus::Idle);
    let rows = rig.rows();
    let said = |text: &str| rows.iter().filter(|row| row.summary == text).count();
    assert_eq!((said("And now?"), said("All good")), (1, 1));
}

#[tokio::test(flavor = "multi_thread")]
async fn events_nobody_knows_yet_pass_in_silence() {
    let mut rig = rig().await;
    for event in ["WorktreeCreated", "TurnPaused", "x"] {
        for route in ["notify", "ask"] {
            let path = format!("/{route}/{event}");
            let body = hook(event, json!({ "anything": [1, null] }));
            assert_eq!(rig.send(&path, &body).await, (204, String::new()));
        }
    }
    rig.quiet().await;
    assert!(rig.rows().is_empty());
    still_works(&mut rig).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_body_that_is_empty_or_no_json_is_refused_and_a_call_in_it_does_not_run() {
    let mut rig = rig().await;
    let deep = "[".repeat(100_000);
    let bodies = [
        "", " ", "not json", "7", "null", "\"text\"", "{\"a\":", &deep,
    ];
    for body in bodies {
        for path in ["/notify/Stop", "/ask/Stop", "/status/"] {
            let told = rig.send(path, body).await;
            assert_eq!(told, (400, String::new()), "{path} {body:.20}");
        }
        let (status, said) = rig.send("/ask/PreToolUse", body).await;
        assert!(status == 200 && said.contains("\"deny\""), "{body:.20}");
    }
    still_works(&mut rig).await;
}

fn known_events() -> Vec<(&'static str, Value)> {
    let mut ran = bash("toolu_1", "ls");
    ran["tool_response"] = json!({ "stdout": "a.txt" });
    ran["duration_ms"] = 12.into();
    let mut failed = bash("toolu_2", "make");
    failed["error"] = "exit 2".into();
    failed["is_interrupt"] = false.into();
    let task = json!({ "task_id": "1", "task_subject": "Tidy", "task_description": "" });
    vec![
        ("SessionStart", json!({ "source": "startup" })),
        ("UserPromptSubmit", json!({ "prompt": "Go" })),
        ("PreToolUse", bash("toolu_1", "ls")),
        ("PostToolUse", ran),
        ("PostToolUseFailure", failed),
        ("PermissionDenied", bash("toolu_3", "ls")),
        (
            "Notification",
            json!({ "message": "?", "notification_type": "agent_needs_input" }),
        ),
        (
            "MessageDisplay",
            json!({ "turn_id": "t", "message_id": "m", "index": 0, "final": true, "delta": "Hi" }),
        ),
        ("SubagentStart", by("a1", json!({}))),
        (
            "SubagentStop",
            by("a1", json!({ "agent_transcript_path": "/x" })),
        ),
        ("TaskCreated", task.clone()),
        ("TaskCompleted", task),
        ("PreCompact", json!({ "trigger": "manual" })),
        (
            "StopFailure",
            json!({ "error": "overloaded", "error_details": null }),
        ),
        (
            "Stop",
            stop("Done", &[json!({ "id": "a1", "type": "subagent" })]),
        ),
        ("SessionEnd", json!({ "reason": "other" })),
    ]
}

#[tokio::test(flavor = "multi_thread")]
async fn known_fields_of_another_type_break_neither_the_session_nor_the_endpoint() {
    let mut rig = rig().await;
    let others = [
        json!(7),
        Value::Null,
        json!({}),
        json!([null]),
        json!(true),
        json!("x"),
    ];
    let common = json!({
        "transcript_path": "/none", "scratchpad_dir": "/none", "model": "opus",
        "agent_id": "a1", "agent_type": "Explore", "prompt_id": "p",
        "context_window": { "context_window_size": 200_000 }, "effort": { "level": "high" },
    });
    for (event, mut fields) in known_events() {
        for (key, value) in common.as_object().unwrap() {
            fields
                .as_object_mut()
                .unwrap()
                .entry(key)
                .or_insert(value.clone());
        }
        let whole: Value = serde_json::from_str(&hook(event, fields)).unwrap();
        for key in whole.as_object().unwrap().keys() {
            for other in &others {
                let mut body = whole.clone();
                body[key] = other.clone();
                let body = body.to_string();
                for route in ["notify", "ask"] {
                    let path = format!("/{route}/{event}");
                    let sent = rig.send(&path, &body);
                    let (status, _) = tokio::time::timeout(support::PATIENCE, sent).await.unwrap();
                    assert!(matches!(status, 200 | 204 | 400), "{path} {key} {status}");
                }
            }
        }
    }
    let mut held = Vec::new();
    for other in &others {
        for body in [
            json!({ "tool_name": other, "tool_input": {} }),
            json!({ "tool_name": "Write", "tool_input": other }),
            json!({ "tool_name": "Write", "permission_suggestions": other }),
        ] {
            let body = hook("PermissionRequest", body);
            held.push(rig.open("/ask/PermissionRequest", &body).await);
        }
        for input in [
            json!({ "questions": other }),
            json!({ "questions": [other] }),
        ] {
            let body = json!({ "tool_name": "AskUserQuestion", "tool_input": input });
            held.push(
                rig.open("/ask/PermissionRequest", &hook("PermissionRequest", body))
                    .await,
            );
        }
    }
    rig.quiet().await;
    drop(held);
    still_works(&mut rig).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stop_whose_model_became_an_object_still_ends_the_turn() {
    let mut rig = rig().await;
    rig.told("UserPromptSubmit", json!({ "prompt": "Go" }))
        .await;
    let mut body = support::stop("It works.", &[]);
    body["model"] = json!({ "id": "claude-opus-6", "display_name": "Opus 6" });
    body["agent_type"] = Value::Null;
    let session = rig.told("Stop", body).await;
    assert_eq!(session.agent_status, ade_core::AgentStatus::Idle);
    assert_eq!(session.activity.as_deref(), Some("It works."));
}
