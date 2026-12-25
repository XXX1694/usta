use std::sync::{Arc, Mutex};
use std::time::Duration;

use ade_bridge::{Answering, Asked, Bridge, CallError, Caller, Forwarder, Tools, call};
use ade_core::{EventBus, SessionId};
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::support;

#[derive(Default)]
struct Echo {
    asked: Mutex<Vec<Asked>>,
    heard: Mutex<Vec<(SessionId, String, Caller)>>,
}

impl Tools for Echo {
    fn call(&self, asked: Asked) -> Answering {
        let said = format!("{} heard {}", asked.tool, asked.arguments);
        self.asked.lock().unwrap().push(asked);
        Box::pin(async move { json!({ "text": said }) })
    }

    fn heard(&self, session: SessionId, tool_use: &str, by: Caller) {
        let mut heard = self.heard.lock().unwrap();
        heard.push((session, tool_use.to_owned(), by));
    }
}

const PATIENCE: Duration = Duration::from_secs(60);

#[tokio::test]
async fn a_tool_call_reaches_the_app_with_its_session_and_comes_back() {
    let home = TempDir::new().unwrap();
    let echo = Arc::new(Echo::default());
    let bridge = Bridge::start_serving(home.path(), EventBus::new(64), echo.clone())
        .await
        .unwrap();
    let session = SessionId::new();

    let answer = call(
        home.path(),
        &session.to_string(),
        "device_tap",
        &json!({ "ref": "e25", "note": "кнопка" }),
        Some("toolu_01AbC-9"),
        PATIENCE,
    )
    .await
    .unwrap();

    assert_eq!(
        answer["text"],
        "device_tap heard {\"ref\":\"e25\",\"note\":\"кнопка\"}"
    );
    let asked = echo.asked.lock().unwrap().clone();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].session, session);
    assert_eq!(asked[0].tool, "device_tap");
    assert_eq!(asked[0].tool_use.as_deref(), Some("toolu_01AbC-9"));
    drop(bridge);
}

#[tokio::test]
async fn a_call_without_the_pass_or_without_usta_is_refused() {
    let home = TempDir::new().unwrap();
    let nobody = call(home.path(), "s", "list_devices", &json!({}), None, PATIENCE).await;
    assert_eq!(nobody, Err(CallError::NotRunning));

    let echo = Arc::new(Echo::default());
    let _bridge = Bridge::start_serving(home.path(), EventBus::new(64), echo.clone())
        .await
        .unwrap();
    let forwarder = Forwarder::at(home.path());
    std::fs::write(&forwarder.pass, "Authorization: Bearer not-the-token\n").unwrap();
    let session = SessionId::new().to_string();

    let stranger = call(
        home.path(),
        &session,
        "list_devices",
        &json!({}),
        None,
        PATIENCE,
    )
    .await;

    assert_eq!(stranger, Err(CallError::Refused("status 401".to_owned())));
    assert!(echo.asked.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_bridge_without_tools_answers_that_there_are_none() {
    let home = TempDir::new().unwrap();
    let _bridge = Bridge::start(home.path(), EventBus::new(64)).await.unwrap();
    let session = SessionId::new().to_string();

    let answer = call(
        home.path(),
        &session,
        "list_devices",
        &json!({}),
        None,
        PATIENCE,
    )
    .await;

    assert_eq!(answer, Err(CallError::Refused("status 404".to_owned())));
}

#[tokio::test]
async fn an_id_that_could_break_the_request_is_left_out() {
    let home = TempDir::new().unwrap();
    let echo = Arc::new(Echo::default());
    let _bridge = Bridge::start_serving(home.path(), EventBus::new(64), echo.clone())
        .await
        .unwrap();
    let session = SessionId::new().to_string();
    let long = "a".repeat(200);
    for id in ["toolu\r\nX-Usta-Session: other", "", " ", long.as_str()] {
        let empty = json!({});
        let answered = call(
            home.path(),
            &session,
            "list_devices",
            &empty,
            Some(id),
            PATIENCE,
        );
        answered.await.unwrap();
    }
    let asked = echo.asked.lock().unwrap();
    assert_eq!(asked.len(), 4);
    assert!(asked.iter().all(|asked| asked.tool_use.is_none()));
    assert!(
        asked
            .iter()
            .all(|asked| asked.session.to_string() == session)
    );
}

#[tokio::test]
async fn who_calls_a_tool_of_usta_is_told_from_the_hook_even_for_two_at_once() {
    let recorded = include_str!("../fixtures/two_subagents_tap.jsonl");
    let home = TempDir::new().unwrap();
    let echo = Arc::new(Echo::default());
    let bridge = Bridge::start_serving(home.path(), EventBus::new(64), echo.clone())
        .await
        .unwrap();
    let session = SessionId::new();
    let mut calls = Vec::new();
    for line in recorded.lines() {
        let line: Value = serde_json::from_str(line).unwrap();
        if let Some(hook) = line.get("hook") {
            let (port, session) = (bridge.port().unwrap(), session.to_string());
            let path = "/notify/PreToolUse";
            let token = bridge.token();
            let token = Some(token.as_str());
            support::post(port, path, token, Some(&session), &hook.to_string()).await;
        } else {
            let meta = &line["call"]["_meta"]["claudecode/toolUseId"];
            calls.push(meta.as_str().unwrap().to_owned());
        }
    }

    let heard = echo.heard.lock().unwrap().clone();
    let by = |id: &str| {
        let known = heard.iter().find(|(_, known, _)| known == id);
        known.map(|(_, _, by)| by.clone()).unwrap()
    };
    assert_eq!(calls, ["toolu_2_0", "toolu_3_0", "toolu_1_2"]);
    let (first, second) = (by(&calls[0]), by(&calls[1]));
    assert_eq!(first.agent.as_deref(), Some("a5b9cde66d1cb853c"));
    assert_eq!(second.agent.as_deref(), Some("acbec432eb69e5ccb"));
    assert_eq!(first.kind.as_deref(), Some("general-purpose"));
    assert_eq!(by(&calls[2]), Caller::default(), "the main agent");
    assert_eq!(heard.len(), 3, "other tools are nobody's business here");
}
