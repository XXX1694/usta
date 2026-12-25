use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::json;

use crate::support::peer::{Peer, Reply, browser};

const PICTURE: &[u8] = b"a picture";
const SIZE: (u32, u32) = (1440, 900);

fn page(asks_for_a_password: bool, is_ever_quiet: bool) -> Peer {
    browser(move |method, _| match method {
        "Page.navigate" => {
            let one =
                |id: &str| json!({ "requestId": id, "request": { "url": "http://localhost" } });
            let navigated = Reply::ok(json!({}))
                .with("Network.requestWillBeSent", one("1"))
                .with("Network.requestWillBeSent", one("2"))
                .with("Network.loadingFinished", json!({ "requestId": "1" }))
                .with("Page.loadEventFired", json!({}));
            match is_ever_quiet {
                true => navigated.with("Network.loadingFinished", json!({ "requestId": "2" })),
                false => navigated,
            }
        }
        "Runtime.evaluate" => Reply::ok(json!({ "result": { "value": asks_for_a_password } })),
        "Page.captureScreenshot" => Reply::ok(json!({ "data": STANDARD.encode(PICTURE) })),
        _ => Reply::ok(json!({})),
    })
}

#[test]
fn a_page_is_taken_in_its_size_when_its_network_is_quiet() {
    let mut peer = page(false, true);
    let begun = Instant::now();
    let snapped = peer.device.snaps("http://localhost:42010/", SIZE).unwrap();
    assert_eq!(snapped.png, PICTURE);
    assert!(!snapped.asks_to_sign_in);
    let took = begun.elapsed();
    let is_a_second = Duration::from_millis(900)..Duration::from_secs(8);
    assert!(is_a_second.contains(&took), "{took:?}");
    let sizes = peer.asked_since_setup().into_iter();
    let mut sizes = sizes.filter(|(method, _)| method == "Emulation.setDeviceMetricsOverride");
    let (_, size) = sizes.next().unwrap();
    assert_eq!(
        (&size["width"], &size["height"]),
        (&json!(1440), &json!(900))
    );
}

#[test]
fn a_page_that_wants_a_password_is_told_as_one() {
    let mut peer = page(true, true);
    let snapped = peer.device.snaps("localhost:42010", SIZE).unwrap();
    assert!(snapped.asks_to_sign_in);
}

#[test]
fn a_page_that_never_falls_silent_is_taken_after_ten_seconds() {
    let mut peer = page(false, false);
    let begun = Instant::now();
    peer.device.snaps("http://localhost:42010/", SIZE).unwrap();
    let took = begun.elapsed();
    let about_ten = Duration::from_secs(10)..Duration::from_secs(20);
    assert!(about_ten.contains(&took), "{took:?}");
}
