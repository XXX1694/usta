#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use ade_core::{EventBus, SessionId};
use ade_mcp::Toolbox;
use serde_json::json;
use tempfile::TempDir;

use support::phones::{ANOTHER, BOOTED_BY_USTA, Phones};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn several_devices_run_side_by_side_and_each_call_names_its_own() {
    let home = TempDir::new().unwrap();
    let (phones, _finish, _begun) = Phones::new();
    let log = phones.log.clone();
    let toolbox = Toolbox::on(EventBus::new(64), home.path(), phones);
    let session = SessionId::new();
    let call = |tool: &'static str, arguments| toolbox.call(session, tool, arguments);
    let viewport = toolbox.viewport(session);
    let mut lineup = viewport.lineup();
    assert!(lineup.ids().is_empty());

    assert!(
        !call("device_start", json!({ "device": BOOTED_BY_USTA }))
            .await
            .failed
    );
    assert!(
        !call("device_start", json!({ "device": ANOTHER }))
            .await
            .failed
    );
    assert_eq!(
        log.taken(),
        [
            format!("start {BOOTED_BY_USTA}"),
            format!("start {ANOTHER}")
        ]
    );
    let moved = tokio::time::timeout(Duration::from_secs(1), lineup.changed()).await;
    assert_eq!(moved, Ok(true));
    assert_eq!(lineup.ids(), [BOOTED_BY_USTA, ANOTHER]);
    let ids: Vec<String> = viewport
        .screens()
        .iter()
        .map(|screen| screen.id().to_owned())
        .collect();
    assert_eq!(ids, [BOOTED_BY_USTA, ANOTHER]);

    let listed = call("list_devices", json!({})).await;
    assert!(
        listed
            .text
            .contains("android emulator-5554, android emulator-5556 (the tools act on this one)"),
        "{}",
        listed.text
    );

    call("device_tap", json!({ "x": 1, "y": 2 })).await;
    call(
        "device_tap",
        json!({ "x": 1, "y": 2, "device": BOOTED_BY_USTA }),
    )
    .await;
    call(
        "device_tap",
        json!({ "x": 1, "y": 2, "device": "android:emulator-5556" }),
    )
    .await;
    assert_eq!(
        log.taken(),
        [
            "tap emulator-5556 1,2",
            "tap emulator-5554 1,2",
            "tap emulator-5556 1,2"
        ]
    );

    let vague = call("device_tap", json!({ "x": 1, "y": 2, "device": "android" })).await;
    assert!(vague.failed);
    assert!(vague.text.contains("Several devices"), "{}", vague.text);
    let unknown = call("device_tap", json!({ "x": 1, "y": 2, "device": "ios" })).await;
    assert!(unknown.failed);
    assert!(
        unknown.text.contains("No started device"),
        "{}",
        unknown.text
    );

    let stopped = call("device_stop", json!({ "device": BOOTED_BY_USTA })).await;
    assert!(!stopped.failed, "{}", stopped.text);
    assert_eq!(log.taken(), ["shut down emulator-5554"]);
    let left: Vec<String> = viewport
        .screens()
        .iter()
        .map(|screen| screen.id().to_owned())
        .collect();
    assert_eq!(left, [ANOTHER]);
    call("device_tap", json!({ "x": 1, "y": 2, "device": "android" })).await;
    assert_eq!(log.taken(), ["tap emulator-5556 1,2"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn each_screen_streams_only_while_it_is_watched() {
    let home = TempDir::new().unwrap();
    let (phones, _finish, _begun) = Phones::new();
    let toolbox = Toolbox::on(EventBus::new(64), home.path(), phones);
    let session = SessionId::new();
    let call = |tool: &'static str, arguments| toolbox.call(session, tool, arguments);
    call("device_start", json!({ "device": BOOTED_BY_USTA })).await;
    call("device_start", json!({ "device": ANOTHER })).await;
    let screens = toolbox.viewport(session).screens();
    let (first, second) = (&screens[0], &screens[1]);
    let mut first_frames = first.frames();
    let second_frames = second.frames();

    first.watch(true);
    let arrived = tokio::time::timeout(Duration::from_secs(5), first_frames.changed()).await;
    assert_eq!(arrived, Ok(true));
    assert!(first_frames.latest().is_some());
    assert!(second_frames.latest().is_none());

    toolbox.close(session);
    assert!(!first.open());
    assert!(!second.open());
    assert!(toolbox.viewport(session).screens().is_empty());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_touch_in_the_preview_reaches_its_own_device_and_brings_a_fresh_frame() {
    let home = TempDir::new().unwrap();
    let (phones, _finish, _begun) = Phones::new();
    let log = phones.log.clone();
    let toolbox = Toolbox::on(EventBus::new(64), home.path(), phones);
    let session = SessionId::new();
    let call = |tool: &'static str, arguments| toolbox.call(session, tool, arguments);
    call("device_start", json!({ "device": BOOTED_BY_USTA })).await;
    call("device_start", json!({ "device": ANOTHER })).await;
    log.taken();
    let screens = toolbox.viewport(session).screens();
    let second = &screens[1];
    let mut frames = second.frames();

    assert_eq!(second.touch((0.5, 0.25)), Ok(()));
    assert_eq!(second.drag((0.5, 0.75), (0.5, 0.25)), Ok(()));
    assert_eq!(
        log.taken(),
        [
            "tap emulator-5556 500,500",
            "swipe emulator-5556 500,1500 to 500,500"
        ]
    );
    let arrived = tokio::time::timeout(Duration::from_secs(5), frames.changed()).await;
    assert_eq!(arrived, Ok(true));
    toolbox.close(session);
}
