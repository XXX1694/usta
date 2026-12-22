#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use ade_devices::{Device, Target};
use serde_json::json;

use support::peer::{Reply, browser};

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
