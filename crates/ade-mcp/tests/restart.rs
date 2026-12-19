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
    assert!(desk.notes.taken().is_empty());

    desk.notes.crashed.store(true, Ordering::SeqCst);
    let fresh = desk.call("device_start", json!({})).await;
    assert!(fresh.text.starts_with("Started web."), "{}", fresh.text);
    assert_eq!(desk.notes.taken(), ["start web", "stop"]);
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
            format!("start {BOOTED_BY_USTA}"),
        ]
    );

    let other = call("device_start", start(ANOTHER)).await;
    assert!(other.text.starts_with("Started android:emulator-5556."));
    assert_eq!(
        log.taken(),
        [
            format!("start {ANOTHER}"),
            "shut down emulator-5554".to_owned()
        ]
    );
    call("device_stop", json!({})).await;
    assert_eq!(log.taken(), ["let go of emulator-5556"]);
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
    assert!(!closing.is_finished());

    finish.send(()).unwrap();
    booting.await.unwrap();
    closing.join().unwrap();
    let lines = log.taken();
    assert_eq!(
        lines[..2],
        [format!("start {SLOW_TO_BOOT}"), "abandon".to_owned()]
    );
}
