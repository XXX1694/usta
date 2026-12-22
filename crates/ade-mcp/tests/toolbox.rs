#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::atomic::Ordering;
use std::time::Duration;

use ade_core::SessionId;
use ade_devices::live::Pace;
use serde_json::json;

use support::{PNG, desk};

#[tokio::test]
async fn a_session_drives_its_own_device_and_every_step_is_told() {
    let mut desk = desk();

    let nothing = desk.call("get_accessibility_tree", json!({})).await;
    assert!(nothing.failed);
    assert!(nothing.text.contains("device_start"), "{}", nothing.text);

    let opened = desk
        .call("open_app", json!({ "target": "localhost:5173/cart" }))
        .await;
    assert!(!opened.failed, "{}", opened.text);
    let read = desk.call("get_accessibility_tree", json!({})).await;
    assert_eq!(read.text, "- page \"Cart\"\n  - button \"Pay\" [e7]\n");
    let as_data = desk
        .call("get_accessibility_tree", json!({ "format": "json" }))
        .await;
    assert_eq!(
        as_data.text,
        r#"{"role":"page","name":"Cart","children":[{"ref":"e7","role":"button","name":"Pay"}]}"#
    );
    assert!(!desk.call("device_tap", json!({ "ref": "e7" })).await.failed);
    assert!(
        !desk
            .call("device_tap", json!({ "x": 10, "y": 20 }))
            .await
            .failed
    );
    let typed = json!({ "text": "4242 4242", "ref": "e9" });
    assert!(!desk.call("device_type", typed).await.failed);
    assert!(
        !desk
            .call("device_key", json!({ "key": "Enter" }))
            .await
            .failed
    );
    let swiped = json!({ "from_x": 1, "from_y": 2, "to_x": 3, "to_y": 4 });
    assert!(!desk.call("device_swipe", swiped).await.failed);
    let console = desk.call("web_console", json!({})).await;
    assert_eq!(console.text, "console error: boom");

    assert_eq!(
        desk.notes.taken(),
        [
            "start web",
            "open localhost:5173/cart",
            "tree",
            "tree",
            "tap e7",
            "tap 10,20",
            "type 4242 4242 into e9",
            "key enter",
            "swipe (1, 2) (3, 4)",
        ]
    );
    let steps: Vec<(String, String)> = desk
        .steps()
        .into_iter()
        .map(|(action, detail, _)| (action, detail))
        .collect();
    let told = |action: &str, detail: &str| (action.to_owned(), detail.to_owned());
    assert_eq!(
        steps,
        [
            told("device_start", "web"),
            told("open_app", "localhost:5173/cart"),
            told("read_screen", "2 elements"),
            told("read_screen", "2 elements"),
            told("tap", "e7"),
            told("tap", "10, 20"),
            told("type", "text"),
            told("key", "enter"),
            told("swipe", "1, 2 to 3, 4"),
        ]
    );

    let other = SessionId::new();
    let elsewhere = desk
        .toolbox
        .call(other, "device_tap", json!({ "ref": "e7" }))
        .await;
    assert!(elsewhere.failed);
    desk.toolbox.close(desk.session);
    let mut last = desk.notes.taken();
    last.retain(|call| call != "rest");
    assert_eq!(last, ["stop"]);
}

#[tokio::test]
async fn wrong_calls_are_answered_with_what_to_do_instead() {
    let desk = desk();
    desk.call("device_start", json!({})).await;

    for (tool, arguments, expected) in [
        (
            "device_tap",
            json!({ "x": 1 }),
            "Give a ref, or both x and y.",
        ),
        (
            "device_tap",
            json!({ "ref": "e404" }),
            "there is no element e404",
        ),
        ("device_type", json!({}), "The argument text is missing."),
        (
            "device_key",
            json!({ "key": "f13" }),
            "Known keys: enter, tab",
        ),
        (
            "device_swipe",
            json!({ "from_x": 1 }),
            "Give from_x, from_y, to_x and to_y.",
        ),
        ("open_app", json!({}), "The argument target is missing."),
        (
            "device_start",
            json!({ "device": "ios:1" }),
            "brew install cameroncooke/axe/axe",
        ),
        (
            "verify_check",
            json!({ "name": "total" }),
            "The argument passed is missing",
        ),
        (
            "device_screenshot",
            json!({ "reason": "curious" }),
            "failure_capture or final_design_review",
        ),
        ("make_coffee", json!({}), "There is no tool make_coffee."),
    ] {
        let reply = desk.call(tool, arguments).await;
        assert!(reply.failed, "{tool}");
        assert!(reply.text.contains(expected), "{tool}: {}", reply.text);
    }

    let listed = desk.call("list_devices", json!({})).await;
    assert_eq!(
        listed.text,
        "web (ready): a headless browser page\nios (not available): axe is not installed. \
         Install it with: brew install cameroncooke/axe/axe\nStarted now: web "
    );
    assert_eq!(desk.call("device_stop", json!({})).await.text, "Stopped.");
    assert_eq!(
        desk.call("device_stop", json!({})).await.text,
        "No device was started."
    );
}

#[tokio::test]
async fn a_screenshot_is_given_only_after_a_failure_or_a_passed_run() {
    let mut desk = desk();
    desk.call("open_app", json!({ "target": "http://localhost:5173" }))
        .await;
    let shoot = |reason: &'static str| desk.call("device_screenshot", json!({ "reason": reason }));

    let no_run = shoot("failure_capture").await;
    assert!(
        no_run.failed && no_run.text.contains("verify_begin"),
        "{}",
        no_run.text
    );
    assert!(
        desk.call("verify_check", json!({ "name": "x", "passed": true }))
            .await
            .failed
    );

    desk.call("verify_begin", json!({ "name": "checkout" }))
        .await;
    desk.call("get_accessibility_tree", json!({})).await;
    let navigating = shoot("failure_capture").await;
    assert!(navigating.failed);
    assert!(
        navigating.text.contains("get_accessibility_tree"),
        "{}",
        navigating.text
    );
    assert!(navigating.picture.is_none());

    let failed = json!({ "name": "total", "passed": false, "detail": "shows 0.00" });
    let recorded = desk.call("verify_check", failed).await;
    assert!(recorded.text.contains("failure_capture") && recorded.text.contains("3 left"));
    assert!(shoot("final_design_review").await.failed);
    let capture = shoot("failure_capture").await;
    assert!(!capture.failed, "{}", capture.text);
    let picture = capture.picture.unwrap();
    assert_eq!(picture.mime, "image/png");
    assert_eq!(picture.data, "iVBORwEC");
    assert!(shoot("failure_capture").await.failed);

    let closed = desk.call("verify_finish", json!({})).await;
    assert_eq!(
        closed.text,
        "The run is closed (0 passed, 1 failed). No screenshot is allowed."
    );
    assert!(
        shoot("final_design_review")
            .await
            .text
            .contains("failed checks")
    );

    desk.call("verify_begin", json!({ "name": "checkout again" }))
        .await;
    desk.call("verify_check", json!({ "name": "total", "passed": true }))
        .await;
    assert!(shoot("final_design_review").await.failed);
    let passed = desk.call("verify_finish", json!({})).await;
    assert!(
        passed
            .text
            .starts_with("The run passed (1 passed, 0 failed).")
    );
    assert!(shoot("failure_capture").await.failed);
    assert!(!shoot("final_design_review").await.failed);
    assert!(shoot("final_design_review").await.failed);

    let shots = desk
        .notes
        .taken()
        .into_iter()
        .filter(|call| call == "screenshot")
        .count();
    assert_eq!(shots, 2);
    let folder = desk
        .home
        .path()
        .join("captures")
        .join(desk.session.to_string());
    let mut kept: Vec<std::path::PathBuf> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    kept.sort();
    assert_eq!(kept.len(), 2);
    let (first, second) = (&kept[0], &kept[1]);
    assert!(first.to_string_lossy().ends_with("-01-failure_capture.png"));
    assert!(
        second
            .to_string_lossy()
            .ends_with("-02-final_design_review.png")
    );
    assert_eq!(std::fs::read(first).unwrap(), PNG);
    assert_eq!(std::fs::read(second).unwrap(), PNG);
    let steps = desk.steps();
    let captures: Vec<&(String, String, Option<String>)> = steps
        .iter()
        .filter(|(action, _, _)| action == "screenshot")
        .collect();
    assert_eq!(captures.len(), 2);
    assert_eq!(captures[0].2.as_deref(), first.to_str());
    assert_eq!(captures[1].1, "final_design_review");
    assert!(steps.contains(&(
        "check_failed".to_owned(),
        "total: shows 0.00".to_owned(),
        None
    )));
    assert!(steps.contains(&(
        "verify_finish".to_owned(),
        "1 passed, 0 failed".to_owned(),
        None
    )));
}

#[tokio::test]
async fn a_crash_counts_as_a_failure_and_progress_is_passed_on() {
    let mut desk = desk();
    desk.call("open_app", json!({ "target": "http://localhost:5173" }))
        .await;
    desk.call("verify_begin", json!({ "name": "cart" })).await;
    desk.notes.crashed.store(true, Ordering::SeqCst);

    let tapped = desk.call("device_tap", json!({ "ref": "e7" })).await;

    assert!(tapped.text.contains("crashed"), "{}", tapped.text);
    let capture = desk
        .call("device_screenshot", json!({ "reason": "failure_capture" }))
        .await;
    assert!(!capture.failed, "{}", capture.text);

    desk.steps();
    let noted = json!({ "summary": "Checking the cart", "done": 2, "total": 5 });
    assert_eq!(desk.call("report_progress", noted).await.text, "Noted.");
    assert_eq!(
        desk.steps(),
        [(
            "said".to_owned(),
            "Checking the cart (2 of 5)".to_owned(),
            None
        )]
    );
}

#[tokio::test]
async fn frames_come_only_while_someone_is_watching() {
    let desk = desk();
    desk.call("device_start", json!({ "device": "web" })).await;
    let viewport = desk.toolbox.viewport(desk.session);
    let screens = viewport.screens();
    assert_eq!(screens.len(), 1);
    let screen = &screens[0];
    let mut pictures = screen.live().pictures();
    assert_eq!(viewport.platform(), Some("web"));
    assert!(pictures.borrow().is_none());
    tokio::time::sleep(Duration::from_millis(250)).await;
    assert_eq!(desk.notes.frames.load(Ordering::SeqCst), 0);

    screen.live().pace(Pace::Full);
    let arrived = tokio::time::timeout(Duration::from_secs(5), pictures.changed()).await;
    assert!(matches!(arrived, Ok(Ok(()))));
    assert_eq!(pictures.borrow().as_ref().unwrap().size, (8, 4));

    screen.live().pace(Pace::Paused);
    tokio::time::sleep(Duration::from_millis(400)).await;
    let after_hiding = desk.notes.frames.load(Ordering::SeqCst);
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert_eq!(desk.notes.frames.load(Ordering::SeqCst), after_hiding);
    assert!(desk.notes.taken().contains(&"rest".to_owned()));

    desk.toolbox.close_all();
    assert!(desk.notes.taken().contains(&"stop".to_owned()));
    assert_eq!(viewport.platform(), None);
}
