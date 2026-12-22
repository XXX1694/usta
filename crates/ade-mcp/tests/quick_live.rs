#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "live/hands.rs"]
mod hands;
#[path = "live/page.rs"]
mod page;
#[allow(dead_code)]
#[path = "live/phones.rs"]
mod phones;

use ade_devices::live::Pace;
use hands::{Agent, Times, reference, say, two_calls};
use phones::{Emulator, Simulator};
use serde_json::json;

const PRESSES: usize = 20;

fn page_presses(what: &str, pace: Pace) {
    let agent = Agent::new();
    let port = page::serve();
    agent.told("device_start", json!({ "device": "web" }));
    agent.told(
        "open_app",
        json!({ "target": format!("http://127.0.0.1:{port}/") }),
    );
    agent.watched(pace);
    let mut outline = agent.told("get_accessibility_tree", json!({}));
    let (mut taps, mut texts) = (<[Times; 3]>::default(), <[Times; 3]>::default());
    for _ in 0..PRESSES {
        let field = reference(&outline, "textbox \"Passenger\"").unwrap();
        let typed = json!({ "ref": field, "text": "a" });
        outline = two_calls(&agent, "device_type", typed, &mut texts);
        let add = reference(&outline, "button \"Add a ticket\"").unwrap();
        outline = two_calls(&agent, "device_tap", json!({ "ref": add }), &mut taps);
    }
    say(&format!("web page, {what}: tap"), &taps);
    say(&format!("web page, {what}: type"), &texts);
    agent.toolbox.close_all();
}

fn settings_presses(device: &str, app: &str, rows: &[&str], back: &str) {
    let agent = Agent::new();
    agent.told("device_start", json!({ "device": device }));
    agent.told("open_app", json!({ "target": app }));
    agent.watched(Pace::Full);
    std::thread::sleep(std::time::Duration::from_secs(4));
    let mut outline = agent.told("get_accessibility_tree", json!({}));
    println!("{outline}");
    let mut times = <[Times; 3]>::default();
    let mut lost = 0;
    for press in 0..PRESSES {
        let row = rows[(press / 2) % rows.len()];
        let wanted = if press % 2 == 0 { row } else { back };
        let mut found = reference(&outline, wanted);
        while found.is_none() {
            lost += 1;
            assert!(lost < 40, "no {wanted} in\n{outline}");
            outline = agent.told("get_accessibility_tree", json!({}));
            found = reference(&outline, wanted);
        }
        let tap = json!({ "ref": found.unwrap() });
        outline = two_calls(&agent, "device_tap", tap, &mut times);
    }
    say(&format!("{device}, {app}: tap"), &times);
    println!("    read again because the screen was not there yet: {lost}");
    agent.toolbox.close_all();
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    if let [ade_devices::ios::SCREEN_FLAG, udid, port] = words.as_slice() {
        if let Err(error) = ade_devices::ios::serve_screen(udid, port) {
            eprintln!("{error}");
            std::process::exit(1);
        }
        return;
    }
    if !words.contains(&"--ignored") && !words.contains(&"--include-ignored") {
        println!(
            "test how_long_a_press_takes ... ignored, uses a browser and real phones: \
             USTA_SIMULATOR=<udid> USTA_AVD=<name> cargo test -p ade-mcp --test quick_live -- \
             --ignored"
        );
        return;
    }
    page_presses("nobody watches", Pace::Paused);
    page_presses("watched", Pace::Full);
    if let Ok(udid) = std::env::var("USTA_SIMULATOR") {
        let phone = Simulator::booted(&udid);
        let rows = ["button \"General\"", "button \"Accessibility\""];
        settings_presses(
            &phone.id(),
            "com.apple.Preferences",
            &rows,
            "button \"Settings\"",
        );
    }
    if let Ok(avd) = std::env::var("USTA_AVD") {
        let phone = Emulator::booted_for_nothing_to_stay(&avd);
        let rows = ["\"Connected devices\"", "\"Network & internet\""];
        settings_presses(
            &phone.id(),
            "com.android.settings",
            &rows,
            "\"Navigate up\"",
        );
    }
    println!("test how_long_a_press_takes ... ok");
}
