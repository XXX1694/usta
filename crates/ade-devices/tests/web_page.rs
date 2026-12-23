#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::io::Cursor;
use std::sync::atomic::{AtomicI64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use ade_devices::Device;
use ade_devices::live::{
    Act, Button, Key, Live, Modifiers, Pace, Phase, Place, Press, Roll, State, Touch, Wheel,
};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

use support::peer::{Peer, Reply, browser};

const TOUCHED: &str = "Input.dispatchMouseEvent";
const KEYED: &str = "Input.dispatchKeyEvent";

fn jpeg() -> String {
    let mut bytes = Cursor::new(Vec::new());
    image::RgbImage::new(16, 10)
        .write_to(&mut bytes, image::ImageFormat::Jpeg)
        .unwrap();
    STANDARD.encode(bytes.into_inner())
}

fn casting() -> (Peer, Live) {
    let picture = jpeg();
    let sent = AtomicI64::new(0);
    let peer = browser(move |method, _| {
        let left = match method {
            "Page.startScreencast" => 1,
            "Page.screencastFrameAck" => 3,
            _ => return Reply::ok(json!({})),
        };
        let number = sent.fetch_add(1, Ordering::SeqCst);
        if number >= left {
            return Reply::ok(json!({}));
        }
        let frame = json!({ "data": picture, "sessionId": 5 + number, "metadata": {} });
        Reply::ok(json!({})).with("Page.screencastFrame", frame)
    });
    let live = peer.device.live().unwrap();
    (peer, live)
}

fn wait_for(what: &str, done: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !done() {
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        thread::sleep(Duration::from_millis(2));
    }
}

fn sent(peer: &Peer, wanted: &str) -> Vec<Value> {
    peer.asked_since_setup()
        .into_iter()
        .filter(|(method, _)| method == wanted)
        .map(|(_, params)| params)
        .collect()
}

#[test]
fn a_page_streams_only_while_somebody_looks_and_every_frame_is_acknowledged() {
    let (peer, live) = casting();
    thread::sleep(Duration::from_millis(40));
    assert!(peer.methods().is_empty(), "{:?}", peer.methods());

    live.pace(Pace::Full);
    let pictures = live.pictures();
    let number = || pictures.borrow().as_ref().map(|picture| picture.number);
    wait_for("three frames", || number() == Some(3));
    assert_eq!(pictures.borrow().as_ref().unwrap().size, (16, 10));
    assert_eq!(live.status().borrow().state, State::Live);
    wait_for("three answers", || {
        sent(&peer, "Page.screencastFrameAck").len() == 3
    });
    assert_eq!(
        sent(&peer, "Page.screencastFrameAck")[0],
        json!({ "sessionId": 5 })
    );

    live.pace(Pace::Paused);
    wait_for("the end of the cast", || {
        peer.methods().last().unwrap() == "Page.stopScreencast"
    });
    assert_eq!(sent(&peer, "Page.startScreencast").len(), 1);
}

#[test]
fn a_long_look_at_the_tree_does_not_hold_the_mouse() {
    let mut peer = browser(|method, _| match method {
        "Accessibility.getFullAXTree" => {
            thread::sleep(Duration::from_millis(1));
            Reply::ok(json!({ "nodes": [] })).until_the_dialog_is_answered()
        }
        _ => Reply::ok(json!({})),
    });
    let live = peer.device.live().unwrap();
    let asked = peer.watcher();
    let looking = thread::spawn(move || peer.device.tree().map(drop));
    wait_for("the question", || {
        asked().iter().any(|method| method.starts_with("Access"))
    });

    live.hand().send(Act::Hover(Place::MIDDLE));

    wait_for("the mouse", || {
        asked().iter().any(|method| method == TOUCHED)
    });
    assert!(!looking.is_finished(), "the tree was still being read");
}

#[test]
fn the_mouse_and_the_keyboard_work_on_the_page() {
    let (peer, live) = casting();
    let hand = live.hand();
    let at = Place::new(0.5, 0.25);
    hand.send(Act::Hover(at));
    for _ in 0..2 {
        hand.send(Act::Touch(Touch::one(Phase::Down, at)));
        hand.send(Act::Touch(Touch::one(Phase::Up, at)));
    }
    hand.send(Act::Wheel(Wheel {
        at,
        by: (0.0, -0.125),
        roll: Roll::Coasting,
    }));
    wait_for("the wheel", || {
        sent(&peer, TOUCHED)
            .last()
            .is_some_and(|event| event["type"] == "mouseWheel")
    });
    let events = sent(&peer, TOUCHED);
    let clicks: Vec<(&str, u64)> = events
        .iter()
        .filter(|event| event["type"] != "mouseMoved" && event["type"] != "mouseWheel")
        .map(|event| {
            assert_eq!(
                (event["x"].as_f64(), event["y"].as_f64()),
                (Some(640.0), Some(200.0))
            );
            (
                event["type"].as_str().unwrap(),
                event["clickCount"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        clicks,
        [
            ("mousePressed", 1),
            ("mouseReleased", 1),
            ("mousePressed", 2),
            ("mouseReleased", 2)
        ]
    );
    assert_eq!(events.last().unwrap()["deltaY"], json!(100.0));

    hand.send(Act::Text("ы".to_owned()));
    hand.send(Act::Press(Press {
        key: Key::Letter('a'),
        with: Modifiers {
            command: true,
            ..Modifiers::default()
        },
    }));
    hand.send(Act::Press(Press::plain(Key::Left)));
    wait_for("the keys", || sent(&peer, KEYED).len() == 6);
    let keys = sent(&peer, KEYED);
    assert_eq!(
        (&keys[0]["type"], &keys[0]["text"]),
        (&json!("keyDown"), &json!("ы"))
    );
    assert_eq!(keys[2]["commands"], json!(["selectAll"]));
    assert_eq!(keys[2]["modifiers"], json!(4));
    assert_eq!(keys[4]["key"], json!("ArrowLeft"));

    hand.send(Act::Text("one\ntwo".to_owned()));
    hand.send(Act::Button(Button::Back));
    wait_for("the way back", || {
        !sent(&peer, "Runtime.evaluate").is_empty()
    });
    assert_eq!(
        sent(&peer, "Input.insertText"),
        [json!({ "text": "one\ntwo" })]
    );
}

#[test]
fn a_press_that_is_cancelled_ends_outside_the_page() {
    let (peer, live) = casting();
    live.hand()
        .send(Act::Touch(Touch::one(Phase::Down, Place::MIDDLE)));
    live.hand().let_go();
    wait_for("the release", || {
        sent(&peer, TOUCHED)
            .last()
            .is_some_and(|event| event["type"] == "mouseReleased")
    });
    let last = sent(&peer, TOUCHED).pop().unwrap();
    assert!(last["x"].as_f64().unwrap() < 0.0);
    assert_eq!(last["clickCount"], json!(0));
}

#[test]
fn a_crashed_page_is_lost_and_restart_loads_it_again() {
    let peer = browser(|method, _| match method {
        "Page.startScreencast" => Reply::ok(json!({})).with("Inspector.targetCrashed", json!({})),
        _ => Reply::ok(json!({})),
    });
    let live = peer.device.live().unwrap();
    live.pace(Pace::Full);
    wait_for("the crash", || {
        matches!(
            live.status().borrow().state,
            State::Lost {
                retrying: false,
                ..
            }
        )
    });
    live.restart();
    wait_for("the page to load again", || {
        !sent(&peer, "Page.reload").is_empty()
    });
}
