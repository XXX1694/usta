#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::{Arc, Mutex};
use std::time::Duration;

use ade_bridge::{Answering, Bridge, CallError, Forwarder, Tools, call};
use ade_core::{EventBus, SessionId};
use serde_json::{Value, json};
use tempfile::TempDir;

#[derive(Default)]
struct Echo {
    heard: Mutex<Vec<(SessionId, String, Value)>>,
}

impl Tools for Echo {
    fn call(&self, session: SessionId, tool: String, arguments: Value) -> Answering {
        self.heard
            .lock()
            .unwrap()
            .push((session, tool.clone(), arguments.clone()));
        Box::pin(async move { json!({ "text": format!("{tool} heard {arguments}") }) })
    }
}

const PATIENCE: Duration = Duration::from_secs(5);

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
        PATIENCE,
    )
    .await
    .unwrap();

    assert_eq!(
        answer["text"],
        "device_tap heard {\"ref\":\"e25\",\"note\":\"кнопка\"}"
    );
    let heard = echo.heard.lock().unwrap().clone();
    assert_eq!(heard.len(), 1);
    assert_eq!(heard[0].0, session);
    assert_eq!(heard[0].1, "device_tap");
    drop(bridge);
}

#[tokio::test]
async fn a_call_without_the_pass_or_without_usta_is_refused() {
    let home = TempDir::new().unwrap();
    let nobody = call(home.path(), "s", "list_devices", &json!({}), PATIENCE).await;
    assert_eq!(nobody, Err(CallError::NotRunning));

    let echo = Arc::new(Echo::default());
    let _bridge = Bridge::start_serving(home.path(), EventBus::new(64), echo.clone())
        .await
        .unwrap();
    let forwarder = Forwarder::at(home.path());
    std::fs::write(&forwarder.pass, "Authorization: Bearer not-the-token\n").unwrap();
    let session = SessionId::new().to_string();

    let stranger = call(home.path(), &session, "list_devices", &json!({}), PATIENCE).await;

    assert_eq!(stranger, Err(CallError::Refused("status 401".to_owned())));
    assert!(echo.heard.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_bridge_without_tools_answers_that_there_are_none() {
    let home = TempDir::new().unwrap();
    let _bridge = Bridge::start(home.path(), EventBus::new(64)).await.unwrap();
    let session = SessionId::new().to_string();

    let answer = call(home.path(), &session, "list_devices", &json!({}), PATIENCE).await;

    assert_eq!(answer, Err(CallError::Refused("status 404".to_owned())));
}
