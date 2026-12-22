#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use ade_core::{EventBus, SessionId};
use ade_mcp::Toolbox;
use serde_json::json;
use tempfile::TempDir;

use support::desk;
use support::phones::{ANOTHER, BOOTED_BY_USTA, Phones, SAME_BY_SERIAL, SLOW_TO_BOOT};

fn start(device: &str) -> serde_json::Value {
    json!({ "device": device })
}

#[tokio::test]
async fn asking_for_the_started_page_again_keeps_it_unless_it_crashed() {
    let desk = desk();
    assert!(!desk.call("device_start", json!({})).await.failed);
    desk.call("open_app", json!({ "target": "http://localhost:5173" }))
        .await;
    desk.notes.taken();

    let again = desk.call("device_start", json!({ "device": "web" })).await;

    assert!(!again.failed);
    assert!(again.text.contains("already started"), "{}", again.text);
    assert!(desk.notes.taken().iter().all(|call| call == "rest"));

    desk.notes.crashed.store(true, Ordering::SeqCst);
    let fresh = desk.call("device_start", json!({})).await;
    assert!(fresh.text.starts_with("Started web."), "{}", fresh.text);
    let mut done = desk.notes.taken();
    done.retain(|call| call != "rest");
    assert_eq!(done, ["stop", "start web"]);
}

#[tokio::test]
async fn the_emulator_usta_booted_survives_being_asked_for_by_its_serial() {
    let home = TempDir::new().unwrap();
    let (phones, _finish, _begun) = Phones::new();
    let log = phones.log.clone();
    let toolbox = Toolbox::on(EventBus::new(64), home.path(), phones);
    let session = SessionId::new();
    let call = |tool: &'static str, arguments| toolbox.call(session, tool, arguments);

    assert!(!call("device_start", start(BOOTED_BY_USTA)).await.failed);
    let by_serial = call("device_start", start(SAME_BY_SERIAL)).await;
    let by_name = call("device_start", start(BOOTED_BY_USTA)).await;

    assert!(
        by_serial.text.contains("already started"),
        "{}",
        by_serial.text
    );
    assert!(by_name.text.contains("already started"), "{}", by_name.text);
    assert_eq!(
        log.taken(),
        [
            format!("start {BOOTED_BY_USTA}"),
            format!("start {SAME_BY_SERIAL}"),
        ]
    );

    let other = call("device_start", start(ANOTHER)).await;
    assert!(other.text.starts_with("Started android:emulator-5556."));
    assert_eq!(log.taken(), [format!("start {ANOTHER}")]);
    call("device_stop", json!({})).await;
    assert_eq!(log.taken(), ["let go of emulator-5556"]);
    call("device_stop", json!({})).await;
    assert_eq!(log.taken(), ["shut down emulator-5554"]);
}

#[tokio::test]
async fn a_run_does_not_carry_over_to_another_device() {
    let home = TempDir::new().unwrap();
    let (phones, _finish, _begun) = Phones::new();
    let toolbox = Toolbox::on(EventBus::new(64), home.path(), phones);
    let session = SessionId::new();
    let call = |tool: &'static str, arguments| toolbox.call(session, tool, arguments);
    call("device_start", start(BOOTED_BY_USTA)).await;
    call("verify_begin", json!({ "name": "sign in" })).await;
    call("verify_check", json!({ "name": "title", "passed": true })).await;
    call("verify_finish", json!({})).await;

    let swapped = call("device_start", start(ANOTHER)).await;
    let review = call(
        "device_screenshot",
        json!({ "reason": "final_design_review" }),
    )
    .await;

    assert!(
        swapped.text.contains("verification run was dropped"),
        "{}",
        swapped.text
    );
    assert!(review.failed);
    assert!(
        review.text.contains("No verification run"),
        "{}",
        review.text
    );
}

#[tokio::test]
async fn a_screenshot_that_failed_does_not_use_up_the_capture() {
    let home = TempDir::new().unwrap();
    let (phones, _finish, _begun) = Phones::new();
    let log = phones.log.clone();
    let toolbox = Toolbox::on(EventBus::new(64), home.path(), phones);
    let session = SessionId::new();
    let call = |tool: &'static str, arguments| toolbox.call(session, tool, arguments);
    let capture = || call("device_screenshot", json!({ "reason": "failure_capture" }));
    call("device_start", start(BOOTED_BY_USTA)).await;
    call("verify_begin", json!({ "name": "sign in" })).await;
    call("verify_check", json!({ "name": "title", "passed": false })).await;

    log.camera_broken.store(true, Ordering::SeqCst);
    let lost = capture().await;
    log.camera_broken.store(false, Ordering::SeqCst);
    let taken = capture().await;
    let second = capture().await;

    assert!(lost.failed);
    assert!(
        lost.text.contains("did not answer in time"),
        "{}",
        lost.text
    );
    assert!(!taken.failed, "{}", taken.text);
    assert!(taken.picture.is_some());
    assert!(second.failed, "one failure allows one capture");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn quitting_gives_devices_back_without_waiting_for_a_boot() {
    let home = TempDir::new().unwrap();
    let (phones, finish, begun) = Phones::new();
    let log = phones.log.clone();
    let toolbox = Toolbox::on(EventBus::new(64), home.path(), phones);
    let session = SessionId::new();
    let booting = {
        let toolbox = toolbox.clone();
        tokio::spawn(async move {
            toolbox
                .call(session, "device_start", start(SLOW_TO_BOOT))
                .await
        })
    };
    begun.recv_timeout(Duration::from_secs(5)).unwrap();

    let closing = {
        let toolbox = toolbox.clone();
        std::thread::spawn(move || toolbox.close_all())
    };
    let by = Instant::now() + Duration::from_secs(5);
    while !log.abandoned.load(Ordering::SeqCst) {
        assert!(
            Instant::now() < by,
            "nothing was given back while a boot was under way"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    while !closing.is_finished() && Instant::now() < by {
        std::thread::sleep(Duration::from_millis(5));
    }
    let waited = !closing.is_finished();

    finish.send(()).unwrap();
    assert!(!waited, "closing waited for the boot");
    closing.join().unwrap();
    let started = booting.await.unwrap();
    assert!(started.failed, "{}", started.text);
    assert_eq!(
        log.taken(),
        [
            format!("start {SLOW_TO_BOOT}"),
            "abandon".to_owned(),
            "shut down emulator-5558".to_owned()
        ]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn another_device_works_on_while_one_boots() {
    let home = TempDir::new().unwrap();
    let (phones, finish, begun) = Phones::new();
    let log = phones.log.clone();
    let toolbox = Toolbox::on(EventBus::new(64), home.path(), phones);
    let session = SessionId::new();
    toolbox.call(session, "device_start", start(ANOTHER)).await;
    let booting = {
        let toolbox = toolbox.clone();
        tokio::spawn(async move {
            toolbox
                .call(session, "device_start", start(SLOW_TO_BOOT))
                .await
        })
    };
    begun.recv_timeout(Duration::from_secs(5)).unwrap();
    log.taken();

    let tap = toolbox.call(session, "device_tap", json!({ "x": 1, "y": 2 }));
    let tapped = tokio::time::timeout(Duration::from_secs(2), tap).await;

    assert!(!tapped.expect("the tap waited for the boot").failed);
    assert_eq!(log.taken(), ["tap emulator-5556 1,2"]);
    finish.send(()).unwrap();
    assert!(!booting.await.unwrap().failed);
    let screens = toolbox.viewport(session).screens();
    assert_eq!(screens.len(), 2);
}
