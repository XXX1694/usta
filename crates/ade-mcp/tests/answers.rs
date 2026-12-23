#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::sync::atomic::Ordering;
use std::thread;
use std::time::{Duration, Instant};

use ade_devices::Node;
use ade_mcp::News;
use serde_json::json;
use support::stand_in::{FOUND, node, page, staged};

#[test]
fn a_press_is_answered_with_what_it_changed_and_the_rest_keeps_its_references() {
    let before = page(vec![
        node("button", "Add", "e2"),
        node("text", "No tickets", "e3"),
    ]);
    let after = page(vec![
        node("button", "Add", "e2"),
        node("text", "1 ticket", "e40"),
    ]);
    let (stage, desk) = staged(vec![before, after]);
    let begun = Instant::now();
    let reply = desk.call("device_tap", json!({ "ref": "e2", "look": true }));
    let took = begun.elapsed();
    assert!(took < Duration::from_millis(700), "{took:?}");
    assert_eq!(
        reply.text,
        "Tapped e2. What changed (10 other elements are as before, their references still hold):\n\
         - text \"1 ticket\" [e40], new\n\
         - text \"No tickets\" [e3], gone"
    );
    assert_eq!(stage.log.lock().unwrap().len(), 2);
    let reply = desk.call("device_key", json!({ "key": "enter", "look": true }));
    assert_eq!(reply.text, "Pressed enter. Nothing on the screen changed.");
}

#[test]
fn another_screen_is_shown_whole_and_nobody_has_to_read_it_again() {
    let buttons = (50..60).map(|at| node("button", &format!("Setting {at}"), &format!("e{at}")));
    let other = Node {
        children: buttons.collect(),
        ..node("page", "Settings", "e49")
    };
    let (_, desk) = staged(vec![page(vec![]), other]);
    let reply = desk.call("open_app", json!({ "target": "com.shop", "look": true }));
    let start =
        "Opened com.shop. The screen now:\n- page \"Settings\" [e49]\n  - button \"Setting 50\"";
    assert!(reply.text.starts_with(start), "{}", reply.text);
    let tapped = desk.call("device_tap", json!({ "ref": "e55", "look": true }));
    assert!(!tapped.failed, "{}", tapped.text);
}

#[test]
fn a_page_that_opens_late_is_not_answered_with_the_old_one() {
    let (stage, desk) = staged(vec![page(vec![]), page(vec![node("text", "Late", "e9")])]);
    stage.comes_late.store(true, Ordering::SeqCst);
    let reply = desk.call("device_tap", json!({ "ref": "e20", "look": true }));
    assert!(reply.text.contains("\"Late\" [e9], new"), "{}", reply.text);
}

#[test]
fn a_tree_that_is_ahead_of_its_picture_is_answered_when_the_picture_has_followed() {
    let buttons = (50..60).map(|at| node("button", &format!("Setting {at}"), &format!("e{at}")));
    let other = Node {
        children: buttons.collect(),
        ..node("page", "Settings", "e49")
    };
    let (stage, desk) = staged(vec![page(vec![]), other]);
    stage.comes_late.store(true, Ordering::SeqCst);
    stage.tree_comes_first.store(true, Ordering::SeqCst);
    let reply = desk.call("device_tap", json!({ "ref": "e20", "look": true }));
    assert!(reply.text.contains("Setting 50"), "{}", reply.text);
    let log = stage.log.lock().unwrap().clone();
    let moved = log.iter().position(|line| line == "moves");
    let last_read = log.iter().rposition(|line| line == "read");
    assert!(moved.is_some() && moved < last_read, "{log:?}");
}

#[test]
fn a_screen_that_never_stops_moving_is_read_all_the_same() {
    let playing = page(vec![node("text", "Playing", "e9")]);
    let (stage, desk) = staged(vec![page(vec![]), playing]);
    stage.plays_a_film.store(true, Ordering::SeqCst);
    let begun = Instant::now();
    let reply = desk.call("device_tap", json!({ "ref": "e20", "look": true }));
    let took = begun.elapsed();
    assert!(took < Duration::from_secs(3), "{took:?}");
    assert!(reply.text.contains("It is still moving"), "{}", reply.text);
    assert!(
        reply.text.contains("\"Playing\" [e9], new"),
        "{}",
        reply.text
    );
}

#[test]
fn a_password_does_not_come_back_with_the_screen() {
    let form = |shown: &str| {
        let secret = Node {
            secret: true,
            ..node("textbox", "Password", "e5")
        };
        let hint = node("text", &format!("You typed {shown}"), "e6");
        page(vec![secret, hint])
    };
    let (_, desk) = staged(vec![form("nothing"), form("hunter2")]);
    let typed = json!({ "ref": "e5", "text": "hunter2", "look": true });
    let reply = desk.call("device_type", typed);
    assert!(reply.text.contains("You typed ••••"), "{}", reply.text);
    let outline = desk.call("get_accessibility_tree", json!({}));
    let as_json = desk.call("get_accessibility_tree", json!({ "format": "json" }));
    for text in [reply.text, outline.text, as_json.text] {
        assert!(!text.contains("hunter2"), "{text}");
    }
}

#[test]
fn a_person_who_takes_the_screen_while_it_settles_goes_before_the_next_press() {
    let (_, desk) = staged(vec![page(vec![]), page(vec![node("text", "New", "e9")])]);
    let hold = desk.screen().live().hold().clone();
    let person = thread::spawn(move || {
        thread::sleep(Duration::from_millis(60));
        hold.take_over();
        hold
    });
    let reply = desk.call("device_tap", json!({ "ref": "e20", "look": true }));
    assert!(reply.text.contains("\"New\" [e9], new"), "{}", reply.text);
    let hold = person.join().unwrap();
    let refused = desk.call("device_tap", json!({ "ref": "e20", "look": true }));
    assert!(refused.failed, "{}", refused.text);
    assert!(refused.text.contains("person is using"), "{}", refused.text);
    hold.give_back();
}

#[test]
fn a_press_that_worked_stays_a_success_when_the_screen_cannot_be_read() {
    let (stage, desk) = staged(vec![page(vec![])]);
    stage.breaks.store(true, Ordering::SeqCst);
    let reply = desk.call("device_tap", json!({ "ref": "e20", "look": true }));
    assert!(!reply.failed);
    let start = "Tapped e20. The screen could not be read";
    assert!(reply.text.starts_with(start), "{}", reply.text);
    let quick = desk.call("device_tap", json!({ "ref": "e20", "look": false }));
    assert_eq!(quick.text, "Tapped e20.");
}

#[test]
fn after_an_unseen_act_a_reference_is_looked_up_where_it_is_now() {
    let field = |name: &str, reference: &str| node("textbox", name, reference);
    let before = page(vec![field("Name", "e2"), field("City", "e3")]);
    let (stage, desk) = staged(vec![before.clone(), before.clone(), before]);
    desk.call("device_tap", json!({ "ref": "e2", "look": false }));
    desk.call("device_tap", json!({ "ref": "e3", "look": false }));
    desk.call("device_key", json!({ "key": "enter", "look": false }));
    let log = stage.log.lock().unwrap().clone();
    assert_eq!(log, ["tap e2", "read", "tap e3", "key enter"]);
}

#[test]
fn a_reading_after_an_unseen_act_waits_for_the_screen_to_rest() {
    let late = page(vec![node("text", "Late", "e9")]);
    let (stage, desk) = staged(vec![page(vec![]), late]);
    stage.comes_late.store(true, Ordering::SeqCst);
    desk.call("device_tap", json!({ "ref": "e20", "look": false }));
    let tree = desk.call("get_accessibility_tree", json!({}));
    assert!(tree.text.contains("Late"), "{}", tree.text);
    let begun = Instant::now();
    desk.call("get_accessibility_tree", json!({}));
    assert!(begun.elapsed() < Duration::from_millis(100));
}

#[test]
fn a_list_tells_where_an_element_was_when_the_device_knows_it_only_afterwards() {
    let (_, desk) = staged(vec![page(vec![])]);
    let mut news = desk.screen().news();
    let steps = json!([{ "tap": "e20" }]);
    let reply = desk.call("device_steps", json!({ "steps": steps }));
    assert!(reply.text.starts_with("Played 1 step"), "{}", reply.text);
    let heard: Vec<News> = std::iter::from_fn(|| news.try_recv().ok()).collect();
    let told = |news: &News| matches!(news, News::At { area, .. } if *area == FOUND);
    let landed = |news: &News| matches!(news, News::Landed { .. });
    let at = heard.iter().position(told);
    assert!(
        at.is_some() && at < heard.iter().position(landed),
        "{heard:?}"
    );
}

#[test]
fn a_device_that_can_find_an_element_tells_its_place_before_the_press() {
    let (stage, desk) = staged(vec![page(vec![])]);
    stage.knows_places.store(true, Ordering::SeqCst);
    let mut news = desk.screen().news();
    desk.call("device_tap", json!({ "ref": "e20" }));
    desk.call("device_steps", json!({ "steps": [{ "tap": "e21" }] }));
    let heard: Vec<News> = std::iter::from_fn(|| news.try_recv().ok()).collect();
    let placed = |news: &&News| matches!(news, News::Began(act) if act.area == Some(FOUND));
    assert_eq!(heard.iter().filter(placed).count(), 2, "{heard:?}");
}

#[test]
fn a_page_that_loads_is_read_when_it_is_there() {
    let (stage, desk) = staged(vec![page(vec![])]);
    stage.loads.store(5, Ordering::SeqCst);
    desk.call("device_tap", json!({ "ref": "e20", "look": true }));
    assert_eq!(stage.loads.load(Ordering::SeqCst), 0);
    assert_eq!(
        stage.log.lock().unwrap().len(),
        2,
        "it is read once, at the end"
    );
}
