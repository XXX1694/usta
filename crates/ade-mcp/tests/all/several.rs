use std::time::Duration;

use ade_core::{EventBus, SessionId};
use ade_devices::live::{Act, Pace, Phase, Place, State, Touch};
use ade_mcp::Toolbox;
use serde_json::json;
use tempfile::TempDir;

use crate::support::phones::{ANOTHER, BOOTED_BY_USTA, Phones};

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
    let mut first_pictures = first.live().pictures();

    first.live().pace(Pace::Full);
    let arrived = tokio::time::timeout(Duration::from_secs(5), first_pictures.changed()).await;
    assert!(matches!(arrived, Ok(Ok(()))));
    assert!(first_pictures.borrow().is_some());
    assert!(second.live().pictures().borrow().is_none());

    let mut status = first.live().status();
    let within = Duration::from_secs(5);
    let is_live = status.wait_for(|status| status.state == State::Live);
    assert!(matches!(
        tokio::time::timeout(within, is_live).await,
        Ok(Ok(_))
    ));
    assert!(status.borrow().source.not_the_best.is_some());
    toolbox.close(session);
    assert!(!first.open());
    assert!(!second.open());
    assert!(matches!(status.borrow().state, State::Closed(_)));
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
    let mut pictures = second.live().pictures();
    second.live().pace(Pace::Full);

    let hand = second.live().hand();
    let touch = |phase, y| hand.send(Act::Touch(Touch::one(phase, Place::new(0.5, y))));
    touch(Phase::Down, 0.25);
    touch(Phase::Up, 0.25);
    touch(Phase::Down, 0.75);
    touch(Phase::Move, 0.5);
    touch(Phase::Up, 0.25);
    let mut taken = Vec::new();
    for _ in 0..500 {
        taken.extend(log.taken());
        if taken.len() == 2 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(
        taken,
        [
            "tap emulator-5556 500,500",
            "swipe emulator-5556 500,1500 to 500,500"
        ]
    );
    let arrived = tokio::time::timeout(Duration::from_secs(5), pictures.changed()).await;
    assert!(matches!(arrived, Ok(Ok(()))));
    toolbox.close(session);
}
