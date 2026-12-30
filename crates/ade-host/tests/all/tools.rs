use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ade_bridge::{Answering, Asked, Caller, Card, Forwarder, Stands, Tools, call};
use ade_core::{EventBus, SessionId, WindowId};
use ade_host::Link;
use serde_json::{Value, json};
use tokio::runtime::Handle;

use crate::house::House;
use crate::window::PATIENCE;

#[derive(Default)]
struct Bench {
    heard: Mutex<Vec<String>>,
    is_slow: bool,
}

impl Tools for Bench {
    fn call(&self, asked: Asked) -> Answering {
        self.heard.lock().unwrap().push(asked.tool.clone());
        let pause = Duration::from_secs(if self.is_slow { 600 } else { 0 });
        Box::pin(async move {
            tokio::time::sleep(pause).await;
            json!({ "text": format!("{} did {}", asked.tool, asked.arguments) })
        })
    }

    fn heard(&self, _: SessionId, tool_use: &str, by: Caller) {
        let agent = by.agent.unwrap_or_default();
        self.heard
            .lock()
            .unwrap()
            .push(format!("{tool_use} {agent}"));
    }

    fn plan_of(&self, _: SessionId, tool: &str, _: &Value) -> Option<String> {
        Some(format!("{tool} removes the shop"))
    }

    fn stands(&self, card: &Card) -> bool {
        let is_shown = card.stands == Stands::Shown;
        let mut heard = self.heard.lock().unwrap();
        heard.push(format!("{} {is_shown}", card.plan));
        false
    }
}

fn a_window(house: &House, tools: Option<Arc<Bench>>) -> Link {
    let (place, nobody) = (house.place.clone(), "/nowhere/usta-host".into());
    let bus = EventBus::new(16);
    let link = Link::begins(
        &Handle::current(),
        place,
        nobody,
        WindowId::new(),
        Some(&bus),
    );
    if let Some(tools) = tools {
        link.lends(tools);
    }
    link
}

async fn taps(house: &House) -> Value {
    let session = SessionId::new().to_string();
    let arguments = json!({ "ref": "e25" });
    let home = house.folder.path();
    let answer = call(home, &session, "device_tap", &arguments, None, PATIENCE).await;
    answer.unwrap()
}

async fn until(what: &str, mut is_so: impl AsyncFnMut() -> bool) {
    let looks = async {
        while !is_so().await {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    let looked = tokio::time::timeout(PATIENCE, looks).await;
    assert!(looked.is_ok(), "{what}");
}

fn is_told(answer: &Value, words: &str) -> bool {
    answer["text"].as_str().unwrap().contains(words)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_tool_is_answered_by_the_window_and_without_one_at_once() {
    let house = House::keeping(tempfile::tempdir().unwrap()).await;
    let alone = taps(&house).await;
    assert!(
        is_told(&alone, "window is closed") && alone["failed"] == true,
        "{alone}"
    );

    let bench = Arc::new(Bench::default());
    let window = a_window(&house, Some(Arc::clone(&bench)));
    until("the window to answer", async || {
        is_told(&taps(&house).await, "device_tap did {\"ref\":\"e25\"}")
    })
    .await;
    let without_tools = a_window(&house, None);
    assert!(is_told(&taps(&house).await, "device_tap did"));
    drop(without_tools);
    drop(window);
    until("the window to be gone", async || {
        is_told(&taps(&house).await, "window is closed")
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_window_that_closes_in_the_middle_of_a_call_does_not_hold_the_agent() {
    let house = House::keeping(tempfile::tempdir().unwrap()).await;
    let bench = Arc::new(Bench {
        is_slow: true,
        ..Bench::default()
    });
    let window = a_window(&house, Some(Arc::clone(&bench)));
    let closes = async {
        until("the call to arrive", async || {
            !bench.heard.lock().unwrap().is_empty()
        })
        .await;
        drop(window);
    };
    let calls = async {
        loop {
            let answer = taps(&house).await;
            if is_told(&answer, "closed before it answered") {
                return answer;
            }
        }
    };
    let (answer, ()) = tokio::join!(tokio::time::timeout(PATIENCE, calls), closes);
    assert_eq!(answer.unwrap()["failed"], true);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_window_hears_which_card_stands_and_may_say_no_to_it() {
    let house = House::keeping(tempfile::tempdir().unwrap()).await;
    let bench = Arc::new(Bench::default());
    let _window = a_window(&house, Some(Arc::clone(&bench)));
    until("the window to answer", async || {
        is_told(&taps(&house).await, "device_tap did")
    })
    .await;
    let mut asks = Command::new("/bin/sh")
        .arg(Forwarder::at(house.folder.path()).script)
        .args(["ask", "PermissionRequest"])
        .env("USTA_SESSION", SessionId::new().to_string())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let removes = json!({ "tool_name": "mcp__usta__device_app", "tool_input": {} });
    let mut stdin = asks.stdin.take().unwrap();
    stdin.write_all(removes.to_string().as_bytes()).unwrap();
    drop(stdin);
    let answer = tokio::task::spawn_blocking(move || asks.wait_with_output());
    let answer = answer.await.unwrap().unwrap();
    let answer = String::from_utf8(answer.stdout).unwrap();
    assert!(answer.contains("\"deny\""), "{answer}");
    let heard = bench.heard.lock().unwrap();
    assert!(heard.contains(&"device_app removes the shop true".to_owned()));
}
