use ade_devices::live::{Cut, Live, Pace, Picture, Place};
use ade_devices::{DemoPhone, Device, Part, Setting, Sketch};
use serde_json::{Value, json};
use std::sync::Arc;
use std::thread::sleep;
use std::time::{Duration, Instant};

use crate::support::peer::{Reply, browser};

const PATIENCE: Duration = Duration::from_secs(20);
const COVER: [u8; 3] = [128, 128, 128];

fn called<'a>(sketch: &'a Sketch, name: &str) -> (usize, &'a Part) {
    let mut parts = sketch.parts().iter().enumerate();
    let found = parts.find(|(_, part)| part.name == name);
    found.unwrap_or_else(|| panic!("no {name} in {sketch:?}"))
}

fn picture_of(live: &Live) -> Arc<Picture> {
    let begun = Instant::now();
    loop {
        if let Some(picture) = live.pictures().borrow().clone() {
            return picture;
        }
        assert!(begun.elapsed() < PATIENCE, "the phone shows nothing");
        sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_button_of_the_demo_is_found_where_it_is_seen_and_cut_out() {
    let mut phone = DemoPhone::default();
    let live = phone.live().unwrap();
    live.pace(Pace::Full);
    let picture = picture_of(&live);
    let sketch = phone.sketch().unwrap();
    let (at, button) = called(&sketch, "Sign in");
    assert_eq!(sketch.at(button.area.center()), Some(at));
    assert_eq!(
        (button.role.as_str(), button.reference.as_str()),
        ("button", "e5")
    );
    let shot = sketch.shot(&picture, at).unwrap();
    let (width, height) = picture.shown_size();
    assert!(shot.width() < width && shot.height() < height / 10);
    let middle = shot.get_pixel(shot.width() / 8, shot.height() / 2).0;
    assert!(
        middle.iter().all(|part| *part < 60),
        "a dark button, {middle:?}"
    );
    live.close();
}

#[test]
fn the_password_is_covered_in_its_own_picture_and_in_that_of_its_neighbours() {
    let mut phone = DemoPhone::default();
    let live = phone.live().unwrap();
    live.pace(Pace::Full);
    let picture = picture_of(&live);
    let sketch = phone.sketch().unwrap();
    let shown = picture.shown_size();
    let field = Cut::of(called(&sketch, "Password").1.area, shown).unwrap();
    let mut touched = Vec::new();
    for at in 0..sketch.parts().len() {
        let frame = Cut::of(sketch.frame_of(at, shown).unwrap(), shown).unwrap();
        let Some(shared) = frame.shared_with(field) else {
            continue;
        };
        let shot = sketch.shot(&picture, at).unwrap();
        for y in shared.top..shared.bottom {
            for x in shared.left..shared.right {
                let pixel = shot.get_pixel(x - frame.left, y - frame.top).0;
                assert_eq!(pixel, COVER, "{x}, {y} of {:?}", sketch.parts()[at]);
            }
        }
        touched.push(sketch.parts()[at].name.as_str());
    }
    assert!(touched.contains(&"Password"), "{touched:?}");
    assert!(touched.len() >= 2, "the whole screen too: {touched:?}");
    live.close();
}

#[test]
fn a_scrolled_and_a_turned_demo_are_sketched_as_they_are_seen() {
    let mut phone = DemoPhone::default();
    phone.open("harbor").unwrap();
    let button = phone.sketch().unwrap();
    let button = called(&button, "Sign in").1.reference.clone();
    phone.tap(&ade_devices::Target::Element(button)).unwrap();
    let before = phone.sketch().unwrap();
    phone.swipe((200, 700), (200, 600)).unwrap();
    let after = phone.sketch().unwrap();
    let top = |sketch: &Sketch, name: &str| called(sketch, name).1.area.top;
    let moved = top(&before, "Almaty mountains") - top(&after, "Almaty mountains");
    assert!((moved - 100.0 / 874.0).abs() < 0.002, "{moved}");
    assert!((top(&before, "Trips") - top(&after, "Trips")).abs() < 1e-6);
    let lying = Setting::Orientation(ade_devices::Orientation::Landscape);
    phone.set(&lying, "").unwrap();
    let lying = phone.sketch().unwrap();
    let cell = called(&lying, "Lisbon in October").1.area;
    assert!(
        cell.left > 0.2 && cell.width < 0.5,
        "a column in the middle, {cell:?}"
    );
}

fn page(names: &[&str]) -> Value {
    let node = |id: usize, role: &str, name: &str, children: &[usize]| {
        json!({
            "nodeId": id.to_string(),
            "parentId": "1",
            "role": { "value": role },
            "name": { "value": name },
            "backendDOMNodeId": id,
            "childIds": children.iter().map(usize::to_string).collect::<Vec<_>>(),
        })
    };
    let mut nodes = vec![
        node(1, "RootWebArea", names[0], &[2, 3, 4]),
        node(2, "button", names[1], &[]),
        node(3, "textbox", names[2], &[]),
        node(4, "textbox", names[3], &[]),
    ];
    nodes[0].as_object_mut().unwrap().remove("parentId");
    nodes[2]["value"] = json!({ "value": "hunter2" });
    json!({ "nodes": nodes })
}

fn snapshot() -> Value {
    let strings = [
        "BUTTON",
        "id",
        "pay",
        "INPUT",
        "type",
        "password",
        "data-testid",
        "city",
        "HTML",
        "class",
        "field wide dark",
    ];
    json!({
        "strings": strings,
        "documents": [{
            "scrollOffsetX": 0,
            "scrollOffsetY": 400,
            "nodes": {
                "backendNodeId": [1, 2, 3, 4],
                "nodeName": [8, 0, 3, 3],
                "attributes": [[], [1, 2], [4, 5, 9, 10], [6, 7]],
            },
            "layout": {
                "nodeIndex": [0, 1, 2, 3, 3],
                "bounds": [
                    [0, 0, 1280, 3000], [128, 480, 256, 80], [128, 600, 256, 40],
                    [128, 700, 100, 20], [128, 720, 200, 20],
                ],
                "paintOrders": [1, 2, 2, 2, 2],
            },
        }],
    })
}

#[test]
fn a_page_is_sketched_from_one_picture_of_its_layout_where_it_is_scrolled_to() {
    let mut peer = browser(|method, _| match method {
        "Accessibility.getFullAXTree" => Reply::ok(page(&["Cart", "Pay", "Code word", "City"])),
        "DOMSnapshot.captureSnapshot" => Reply::ok(snapshot()),
        _ => Reply::ok(json!({})),
    });
    let sketch = peer.device.sketch().unwrap();
    let (at, pay) = called(&sketch, "Pay");
    assert_eq!(pay.id, "button#pay");
    let (wide, tall) = ade_devices::web::VIEWPORT;
    let middle = Place::new(256.0 / wide as f32, 120.0 / tall as f32);
    assert_eq!(sketch.at(middle), Some(at));
    let hidden = called(&sketch, "Code word").1;
    assert!(hidden.is_private, "a password by its type: {hidden:?}");
    assert_eq!(hidden.id, "input.field.wide");
    assert!(!format!("{sketch:?}").contains("hunter2"));
    let city = called(&sketch, "City").1;
    assert_eq!(city.id, "input[data-testid=\"city\"]");
    assert!(
        (city.area.height * tall as f32 - 40.0).abs() < 0.01,
        "both lines"
    );
    assert_eq!(
        peer.methods(),
        ["Accessibility.getFullAXTree", "DOMSnapshot.captureSnapshot"],
        "nothing of the page is touched"
    );
}
