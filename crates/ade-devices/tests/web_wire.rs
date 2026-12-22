#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_devices::web::web_address;
use ade_devices::{Device, DeviceError, FrameFormat, Key, Target};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

use support::peer::{Reply, browser};

fn quiet(_: &str, _: &Value) -> Reply {
    Reply::ok(json!({}))
}

#[test]
fn a_page_is_prepared_once_and_only_web_addresses_are_opened() {
    let mut peer = browser(|method, _| match method {
        "Page.navigate" => {
            Reply::ok(json!({ "frameId": "F" })).with("Page.loadEventFired", json!({}))
        }
        _ => Reply::ok(json!({})),
    });
    let asked = peer.asked();
    assert_eq!(asked[0].1, json!({ "behavior": "deny" }));
    let setup: Vec<String> = asked.into_iter().map(|(method, _)| method).collect();
    assert_eq!(
        setup,
        [
            "Browser.setDownloadBehavior",
            "Target.createTarget",
            "Target.attachToTarget",
            "Page.enable",
            "Runtime.enable",
            "Network.enable",
            "Log.enable",
            "DOM.enable",
            "Accessibility.enable",
            "Emulation.setDeviceMetricsOverride",
        ]
    );

    peer.device.open("localhost:5173/cart").unwrap();
    assert_eq!(peer.device.label(), "http://localhost:5173/cart");
    assert_eq!(
        peer.asked_since_setup(),
        [(
            "Page.navigate".to_owned(),
            json!({ "url": "http://localhost:5173/cart" })
        )]
    );

    for refused in [
        "file:///etc/hosts",
        "javascript:alert(1)",
        "chrome://settings",
        "data:text/html,hi",
        "about:blank",
        "two words",
        "",
    ] {
        let error = peer.device.open(refused).unwrap_err();
        assert!(matches!(error, DeviceError::Refused(_)), "{refused}");
    }
    assert_eq!(peer.methods(), ["Page.navigate"]);
    assert_eq!(
        web_address(" https://usta.dev/a?b=1 ").unwrap(),
        "https://usta.dev/a?b=1"
    );
    assert_eq!(
        web_address("127.0.0.1:8080").unwrap(),
        "http://127.0.0.1:8080"
    );
}

#[test]
fn a_failed_navigation_is_an_error_with_the_browsers_reason() {
    let mut peer = browser(|method, _| match method {
        "Page.navigate" => Reply::ok(json!({ "errorText": "net::ERR_CONNECTION_REFUSED" })),
        _ => Reply::ok(json!({})),
    });

    let error = peer.device.open("http://127.0.0.1:1/").unwrap_err();

    assert_eq!(
        error.to_string(),
        "opening http://127.0.0.1:1/ failed: net::ERR_CONNECTION_REFUSED"
    );
    assert_eq!(peer.device.label(), "");
}

#[test]
fn a_tap_on_an_element_clicks_the_middle_of_its_box() {
    let mut peer = browser(|method, params| match method {
        "DOM.getBoxModel" if params["backendNodeId"] == 25 => Reply::ok(json!({
            "model": { "content": [40.0, 270.0, 132.0, 270.0, 132.0, 300.0, 40.0, 300.0] }
        })),
        "DOM.getBoxModel" => Reply::error("Could not compute box model."),
        "DOM.scrollIntoViewIfNeeded" if params["backendNodeId"] == 99 => {
            Reply::error("No node with given id found")
        }
        _ => Reply::ok(json!({})),
    });

    peer.device.tap(&Target::Element("e25".to_owned())).unwrap();

    let asked = peer.asked_since_setup();
    assert_eq!(asked[0].0, "DOM.scrollIntoViewIfNeeded");
    assert_eq!(asked[1].0, "DOM.getBoxModel");
    let clicks: Vec<(String, f64, f64)> = asked[2..]
        .iter()
        .map(|(_, event)| {
            (
                event["type"].as_str().unwrap().to_owned(),
                event["x"].as_f64().unwrap(),
                event["y"].as_f64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        clicks,
        [
            ("mouseMoved".to_owned(), 86.0, 285.0),
            ("mousePressed".to_owned(), 86.0, 285.0),
            ("mouseReleased".to_owned(), 86.0, 285.0),
        ]
    );

    let stale = peer.device.tap(&Target::Element("e99".to_owned()));
    assert!(matches!(stale, Err(DeviceError::NoSuchElement(reference)) if reference == "e99"));
    let hidden = peer.device.tap(&Target::Element("e7".to_owned()));
    assert!(matches!(hidden, Err(DeviceError::NotOnScreen(reference)) if reference == "e7"));
    let nonsense = peer.device.tap(&Target::Element("button".to_owned()));
    assert!(matches!(nonsense, Err(DeviceError::NoSuchElement(_))));

    peer.device.tap(&Target::Point { x: 10, y: 20 }).unwrap();
    let last = peer.asked().pop().unwrap().1;
    assert_eq!(
        (last["x"].as_f64(), last["y"].as_f64()),
        (Some(10.0), Some(20.0))
    );
}

#[test]
fn text_goes_into_the_named_field_and_keys_are_pressed_and_released() {
    let mut peer = browser(|method, _| match method {
        "Page.getNavigationHistory" => Reply::ok(json!({
            "currentIndex": 1,
            "entries": [{ "id": 7 }, { "id": 9 }]
        })),
        "Page.navigateToHistoryEntry" => {
            Reply::ok(json!({})).with("Page.loadEventFired", json!({}))
        }
        _ => Reply::ok(json!({})),
    });

    peer.device.type_text("80", Some("e2")).unwrap();
    peer.device.type_text(" and more", None).unwrap();
    peer.device.key(Key::Enter).unwrap();
    peer.device.key(Key::Tab).unwrap();
    peer.device.key(Key::Back).unwrap();
    let home = peer.device.key(Key::Home);
    peer.device.swipe((640, 600), (640, 200)).unwrap();

    assert!(matches!(home, Err(DeviceError::Unsupported("home"))));
    let asked = peer.asked_since_setup();
    assert_eq!(
        asked[0],
        ("DOM.focus".to_owned(), json!({ "backendNodeId": 2 }))
    );
    assert_eq!(
        asked[1],
        ("Input.insertText".to_owned(), json!({ "text": "80" }))
    );
    assert_eq!(asked[2].1, json!({ "text": " and more" }));
    assert_eq!(asked[3].1["type"], "keyDown");
    assert_eq!(asked[3].1["text"], "\r");
    assert_eq!(asked[3].1["windowsVirtualKeyCode"], 13);
    assert_eq!(asked[4].1["type"], "keyUp");
    assert_eq!(asked[5].1["type"], "rawKeyDown");
    assert_eq!(asked[5].1["key"], "Tab");
    assert_eq!(asked[7].0, "Page.getNavigationHistory");
    assert_eq!(asked[8].1, json!({ "entryId": 7 }));
    let wheel = &asked[9].1;
    assert_eq!(wheel["type"], "mouseWheel");
    assert_eq!(
        (wheel["deltaX"].as_i64(), wheel["deltaY"].as_i64()),
        (Some(0), Some(400))
    );
}

#[test]
fn what_went_wrong_on_the_page_is_collected_once() {
    let mut peer = browser(|method, _| {
        match method {
        "Accessibility.getFullAXTree" => Reply::ok(json!({ "nodes": [] }))
            .with(
                "Runtime.consoleAPICalled",
                json!({ "type": "log", "args": [{ "value": "fine" }] }),
            )
            .with(
                "Runtime.consoleAPICalled",
                json!({ "type": "error", "args": [{ "value": "boom" }, { "value": 42 }] }),
            )
            .with(
                "Runtime.exceptionThrown",
                json!({ "exceptionDetails": { "text": "Uncaught", "exception": {
                    "description": "Error: late failure\n    at <anonymous>:1:1"
                } } }),
            )
            .with(
                "Network.requestWillBeSent",
                json!({ "requestId": "1", "request": { "method": "GET", "url": "http://h/missing.json" } }),
            )
            .with(
                "Network.responseReceived",
                json!({ "requestId": "1", "response": { "status": 404, "url": "http://h/missing.json" } }),
            )
            .with(
                "Network.requestWillBeSent",
                json!({ "requestId": "2", "request": { "method": "POST", "url": "http://h/save" } }),
            )
            .with(
                "Network.loadingFailed",
                json!({ "requestId": "2", "errorText": "net::ERR_CONNECTION_RESET" }),
            )
            .with(
                "Network.loadingFailed",
                json!({ "requestId": "2", "errorText": "net::ERR_ABORTED", "canceled": true }),
            )
            .with(
                "Network.requestWillBeSent",
                json!({ "requestId": "3", "request": { "method": "GET", "url": "http://h/favicon.ico" } }),
            )
            .with(
                "Network.responseReceived",
                json!({ "requestId": "3", "response": { "status": 404, "url": "http://h/favicon.ico" } }),
            )
            .with(
                "Log.entryAdded",
                json!({ "entry": { "level": "error", "source": "network", "text": "Failed to load resource" } }),
            )
            .with(
                "Log.entryAdded",
                json!({ "entry": { "level": "error", "source": "security", "text": "Mixed content" } }),
            )
            .with("Page.javascriptDialogOpening", json!({ "message": "Really?" })),
        _ => Reply::ok(json!({})),
    }
    });

    peer.device.tree().unwrap();
    let problems = wait_for_problems(&mut peer.device, 6);

    assert_eq!(
        problems,
        [
            "console error: boom 42",
            "uncaught: Error: late failure",
            "http 404: GET http://h/missing.json",
            "request failed: net::ERR_CONNECTION_RESET POST http://h/save",
            "log error: Mixed content",
            "dialog: Really?",
        ]
    );
    assert!(peer.device.problems().is_empty());
    assert!(!peer.device.crashed());
    peer.device.tree().unwrap();
    assert_eq!(
        peer.methods(),
        [
            "Accessibility.getFullAXTree",
            "Page.handleJavaScriptDialog",
            "Accessibility.getFullAXTree",
        ]
    );
}

fn wait_for_problems(device: &mut dyn Device, wanted: usize) -> Vec<String> {
    let mut seen = Vec::new();
    for _ in 0..200 {
        seen.extend(device.problems());
        if seen.len() >= wanted {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    seen
}

#[test]
fn frames_come_while_someone_watches_and_stop_when_nobody_does() {
    let picture = STANDARD.encode([0xff, 0xd8, 0xff, 0xe0, 1, 2, 3]);
    let sent = picture.clone();
    let mut peer = browser(move |method, _| match method {
        "Page.startScreencast" => Reply::ok(json!({})).with(
            "Page.screencastFrame",
            json!({ "data": sent, "sessionId": 5, "metadata": {} }),
        ),
        "Inspector.crash" => Reply::ok(json!({})).with("Inspector.targetCrashed", json!({})),
        _ => Reply::ok(json!({})),
    });

    let mut frame = None;
    for _ in 0..200 {
        frame = peer.device.frame().unwrap();
        if frame.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let frame = frame.unwrap();
    assert_eq!(frame.format, FrameFormat::Jpeg);
    assert_eq!(frame.bytes, [0xff, 0xd8, 0xff, 0xe0, 1, 2, 3]);
    assert!(peer.device.frame().unwrap().is_none());
    peer.device.rest();
    peer.device.rest();

    let methods = peer.methods();
    assert_eq!(
        methods
            .iter()
            .filter(|method| *method == "Page.startScreencast")
            .count(),
        1
    );
    assert_eq!(
        methods
            .iter()
            .filter(|method| *method == "Page.screencastFrameAck")
            .count(),
        1
    );
    assert_eq!(methods.last().unwrap(), "Page.stopScreencast");
    let ack = peer
        .asked_since_setup()
        .into_iter()
        .find(|(method, _)| method == "Page.screencastFrameAck")
        .unwrap();
    assert_eq!(ack.1, json!({ "sessionId": 5 }));
}

#[test]
fn a_browser_that_goes_away_is_reported_and_not_waited_for() {
    let mut peer = browser(quiet);
    let shot = peer.device.screenshot();
    assert!(matches!(shot, Err(DeviceError::Parse(_))));

    let (ours, theirs) = std::os::unix::net::UnixStream::pair().unwrap();
    drop(theirs);
    let lost = ade_devices::web::WebDevice::over(ours.try_clone().unwrap(), ours);
    assert!(matches!(lost, Err(DeviceError::Protocol(_))));
}

fn dialog(kind: &str) -> Reply {
    Reply::ok(json!({})).with(
        "Page.javascriptDialogOpening",
        json!({ "message": "Sure?", "type": kind }),
    )
}

fn answers(peer: &support::peer::Peer) -> Vec<bool> {
    peer.asked()
        .into_iter()
        .filter(|(method, _)| method == "Page.handleJavaScriptDialog")
        .map(|(_, params)| params["accept"].as_bool().unwrap())
        .collect()
}

#[test]
fn a_tap_that_opens_a_dialog_is_answered_at_once_instead_of_hanging() {
    let mut peer = browser(|method, params| match method {
        "Input.dispatchMouseEvent" if params["type"] == "mouseReleased" => {
            dialog("confirm").until_the_dialog_is_answered()
        }
        _ => Reply::ok(json!({})),
    });
    let started = std::time::Instant::now();

    peer.device.tap(&Target::Point { x: 10, y: 20 }).unwrap();

    assert!(started.elapsed() < std::time::Duration::from_secs(5));
    assert_eq!(answers(&peer), [false]);
}

#[test]
fn a_page_with_unsaved_changes_can_still_be_left() {
    for held in [true, false] {
        let mut peer = browser(move |method, _| match method {
            "Page.navigate" if held => dialog("beforeunload").until_the_dialog_is_answered(),
            "Page.navigate" => dialog("beforeunload"),
            "Page.handleJavaScriptDialog" => {
                Reply::ok(json!({})).with("Page.loadEventFired", json!({}))
            }
            _ => Reply::ok(json!({})),
        });
        let started = std::time::Instant::now();

        peer.device.open("localhost:5173").unwrap();

        assert!(
            started.elapsed() < std::time::Duration::from_secs(5),
            "{held}"
        );
        assert_eq!(answers(&peer), [true], "{held}");
    }
}

#[test]
fn a_waiting_dialog_is_cleared_before_a_screenshot_and_a_swipe() {
    for swipe in [true, false] {
        let mut peer = browser(|method, _| match method {
            "Accessibility.getFullAXTree" => dialog("alert"),
            _ => Reply::ok(json!({})),
        });
        peer.device.tree().unwrap();

        if swipe {
            peer.device.swipe((10, 20), (10, 10)).unwrap();
        } else {
            let _ = peer.device.screenshot();
        }

        assert_eq!(answers(&peer), [false], "{swipe}");
    }
}
