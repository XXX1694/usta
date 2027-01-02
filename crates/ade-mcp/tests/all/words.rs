use ade_bridge::{Asked, Tools as _};
use ade_core::deeds::Named;
use ade_core::deeds::{self, OURS, Tense};
use ade_core::{BusEvent, BusRecv, SessionId, TraceKind};
use ade_devices::Beats;
use ade_mcp::{DemoMachine, Toolbox, catalog};
use serde_json::{Value, json};

use crate::support;
use crate::support::desk;

const TENSES: [Tense; 3] = [Tense::Asked, Tense::Running, Tense::Done];

fn spoken(tool: &str) -> String {
    format!("mcp__{}__{tool}", catalog::SERVER)
}

#[test]
fn every_tool_of_the_catalog_has_words() {
    for entry in catalog::entries() {
        let tool = spoken(entry.name);
        assert!(deeds::of(&tool).is_some(), "{} has no words", entry.name);
        let said = TENSES.map(|tense| deeds::say(&tool, tense, None));
        for words in &said {
            let is_human = !words.contains(['_', ':']) && !words.contains(entry.name);
            assert!(is_human, "{}: {words}", entry.name);
            assert!(words.starts_with(char::is_uppercase), "{words}");
        }
        assert_ne!(
            said[1], said[2],
            "{}: during and after sound the same",
            entry.name
        );
        assert_ne!(said[0], said[1], "{}", entry.name);
    }
}

#[test]
fn no_words_are_kept_for_a_tool_that_is_gone() {
    let known: Vec<&str> = catalog::entries().iter().map(|entry| entry.name).collect();
    for deed in &OURS {
        assert!(
            known.contains(&deed.tool),
            "{} is not in the catalog",
            deed.tool
        );
    }
    assert_eq!(known.len(), OURS.len());
}

fn asked(session: SessionId, tool: &str, arguments: Value, id: Option<&str>) -> Asked {
    Asked {
        session,
        tool: tool.to_owned(),
        arguments,
        tool_use: id.map(str::to_owned),
    }
}

fn told(desk: &mut support::Desk) -> Vec<String> {
    let mut told = Vec::new();
    while let Some(BusRecv::Event(BusEvent::Trace(event))) = desk.heard.try_recv() {
        if event.kind == TraceKind::DeviceAction {
            told.push(event.summary.clone());
        }
    }
    told
}

#[tokio::test]
async fn the_steps_of_a_device_are_told_with_names_and_no_ids() {
    let mut desk = desk();
    desk.call(
        "open_app",
        json!({ "target": "http://localhost:5173/cart" }),
    )
    .await;
    desk.call("get_accessibility_tree", json!({})).await;
    desk.call("device_tap", json!({ "ref": "e2" })).await;
    desk.call("device_tap", json!({ "x": 20, "y": 40 })).await;
    desk.call("device_key", json!({ "key": "enter" })).await;
    let up = json!({ "from_x": 50, "from_y": 500, "to_x": 50, "to_y": 100 });
    desk.call("device_swipe", up).await;
    let told = told(&mut desk);
    assert_eq!(told[0], "Started a web page");
    assert_eq!(told[1], "Opened localhost:5173/cart");
    assert_eq!(told[2], "Read the screen");
    assert!(
        told[3].starts_with("Tapped ") && !told[3].contains("e2"),
        "{}",
        told[3]
    );
    assert_eq!(
        told[4..],
        ["Tapped the screen", "Pressed Enter", "Swiped up"]
    );
}

#[tokio::test]
async fn the_toolbox_names_the_element_before_it_is_tapped() {
    let desk = desk();
    let named = |tool: &str, arguments: Value| {
        desk.toolbox
            .names(&asked(desk.session, tool, arguments, None))
            .map(|named| named.said)
    };
    assert_eq!(named("device_tap", json!({ "ref": "e2" })), None);
    desk.call(
        "open_app",
        json!({ "target": "http://localhost:5173/cart" }),
    )
    .await;
    desk.call("get_accessibility_tree", json!({})).await;
    let tapped = named("device_tap", json!({ "ref": "e2" })).unwrap();
    assert!(!tapped.is_empty() && !tapped.contains("e2"), "{tapped}");
    assert_eq!(
        named("device_key", json!({ "key": "back" })).as_deref(),
        Some("Back")
    );
    assert_eq!(
        named("get_accessibility_tree", json!({})).as_deref(),
        Some("the screen")
    );
    let typed = named("device_type", json!({ "ref": "e2", "text": "hunter2" })).unwrap();
    assert!(!typed.contains("hunter2"), "{typed}");
}

#[tokio::test]
async fn with_two_devices_the_words_say_which_one() {
    let home = tempfile::TempDir::new().unwrap();
    let bus = ade_core::EventBus::new(256);
    let mut heard = bus.subscribe();
    let machine = std::sync::Arc::new(DemoMachine::with_company(Beats::default()));
    let toolbox = Toolbox::on(bus, home.path(), machine);
    let session = SessionId::new();
    let parts =
        |tool: &str, arguments: Value| toolbox.names(&asked(session, tool, arguments, None));
    let named = |tool: &str, arguments: Value| parts(tool, arguments).map(|named| named.said);
    let (iphone, pixel) = ("ios:harbor-17-pro", "android:harbor-pixel");

    toolbox.call(session, "list_devices", json!({})).await;
    let first = named("device_start", json!({ "device": iphone })).unwrap();
    toolbox
        .call(session, "device_start", json!({ "device": iphone }))
        .await;
    let back = json!({ "device": iphone, "key": "back" });
    assert_eq!(named("device_key", back.clone()).as_deref(), Some("Back"));

    toolbox
        .call(session, "device_start", json!({ "device": pixel }))
        .await;
    assert_eq!(
        parts("device_key", back),
        Some(Named::from("Back").on("on", first.as_str()))
    );
    let read = named("get_accessibility_tree", json!({ "device": pixel })).unwrap();
    let second = read.strip_prefix("the screen of ").unwrap().to_owned();
    assert_ne!(first, second);
    let open = json!({ "device": pixel, "target": "app.harbor.expenses" });
    assert_eq!(
        named("open_app", open.clone()),
        Some(format!("Expenses on {second}"))
    );
    toolbox.call(session, "open_app", open).await;
    let steps = json!({ "device": pixel, "steps": [{ "tap": "Sign in" }] });
    let through = named("device_steps", steps).unwrap();
    assert!(through.ends_with(&format!(" on {second}")), "{through}");

    let mut started = Vec::new();
    while let Some(BusRecv::Event(BusEvent::Trace(event))) = heard.try_recv() {
        if event.kind == TraceKind::DeviceAction {
            assert!(!event.summary.contains("harbor-"), "{}", event.summary);
            started.push(event.summary.clone());
        }
    }
    assert_eq!(
        started[..2],
        [format!("Started {first}"), format!("Started {second}")]
    );
}

#[tokio::test]
async fn a_call_heard_late_is_still_told_by_what_was_tapped() {
    let home = tempfile::TempDir::new().unwrap();
    let machine = std::sync::Arc::new(DemoMachine::with_company(Beats::default()));
    let toolbox = Toolbox::on(ade_core::EventBus::new(256), home.path(), machine);
    let session = SessionId::new();
    let device = json!({ "device": "ios:harbor-17-pro" });
    toolbox.call(session, "device_start", device).await;
    let look = || toolbox.call(session, "get_accessibility_tree", json!({}));
    look().await;
    let tap = |id| asked(session, "device_tap", json!({ "ref": "e5" }), Some(id));
    let before = toolbox.names(&tap("toolu_1"));
    assert_eq!(before, Some("Sign in".into()));

    assert!(!toolbox.answer(tap("toolu_1")).await.failed);
    look().await;
    assert_eq!(toolbox.names(&tap("toolu_1")), before, "the hook came late");
    assert_ne!(
        toolbox.names(&tap("toolu_2")),
        before,
        "another screen is open"
    );
}
