#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "live/hands.rs"]
mod hands;
#[path = "live/page.rs"]
mod page;
#[allow(dead_code)]
#[path = "live/phones.rs"]
mod phones;

use std::thread;
use std::time::Duration;

use ade_devices::live::Pace;
use hands::{Agent, Times, one_call, reference, say, two_calls};
use phones::{Emulator, Simulator};
use serde_json::{Value, json};

const PRESSES: usize = 20;
const LISTS: usize = 5;
const AFTER_A_BOOT: Duration = Duration::from_secs(25);

struct Rows {
    app: &'static str,
    open: [&'static str; 2],
    back: &'static str,
}

const IOS: Rows = Rows {
    app: "com.apple.Preferences",
    open: ["button \"General\"", "button \"Accessibility\""],
    back: "button \"Settings\"",
};
const ANDROID: Rows = Rows {
    app: "com.android.settings",
    open: ["\"Connected devices\"", "\"Network & internet\""],
    back: "\"Navigate up\"",
};

fn found(agent: &Agent, wanted: &str, lost: &mut usize) -> String {
    loop {
        let outline = agent.told("get_accessibility_tree", json!({}));
        if let Some(reference) = reference(&outline, wanted) {
            return reference;
        }
        *lost += 1;
        assert!(*lost < 20, "no {wanted} in\n{outline}");
        thread::sleep(Duration::from_millis(700));
    }
}

fn typed_and_tapped(agent: &Agent, address: &str) {
    agent.told("open_app", json!({ "target": address }));
    let (mut taps, mut texts) = (Times::default(), Times::default());
    let mut lost = 0;
    for _ in 0..PRESSES {
        let field = found(agent, "textbox", &mut lost);
        let typed = json!({ "ref": field, "text": "a" });
        one_call(agent, "device_type", typed, &mut texts);
        let add = found(agent, "button \"Add a ticket\"", &mut lost);
        one_call(agent, "device_tap", json!({ "ref": add }), &mut taps);
    }
    println!("    one call, type: {}", texts.told());
    println!("    one call, tap : {}", taps.told());
}

fn rows_opened(agent: &Agent, rows: &Rows) {
    agent.told("open_app", json!({ "target": rows.app }));
    let (mut one, mut two) = (Times::default(), <[Times; 3]>::default());
    let mut lost = 0;
    for press in 0..PRESSES * 2 {
        let row = rows.open[(press / 2) % 2];
        let wanted = if press % 2 == 0 { row } else { rows.back };
        let tap = json!({ "ref": found(agent, wanted, &mut lost) });
        if press < PRESSES {
            one_call(agent, "device_tap", tap, &mut one);
        } else {
            let tap = json!({ "ref": tap["ref"], "look": false });
            two_calls(agent, "device_tap", tap, &mut two);
        }
    }
    println!("    one call, tap in Settings: {}", one.told());
    say("two calls, tap in Settings", &two);
    println!("    the wanted row was not there at the first look: {lost}");
}

fn filled_form(prefix: &str) -> Value {
    json!([
        { "type": "Aigerim", "into": "Name" },
        { "type": "Almaty", "into": "City" },
        { "type": format!("{prefix}4"), "into": "Guests" },
        { "tap": { "role": "button", "name": "Send" } },
        { "check": "It is booked", "there": format!("Booked for Aigerim in Almaty, guests: {prefix}4") },
    ])
}

fn lists(agent: &Agent, address: &str) {
    let mut times = Times::default();
    for round in 0..LISTS {
        agent.told("open_app", json!({ "target": address }));
        let steps = json!({ "steps": filled_form(&round.to_string()) });
        let answer = one_call(agent, "device_steps", steps, &mut times);
        let first = answer.lines().next().unwrap_or_default().to_owned();
        assert!(answer.starts_with("Played 5 steps"), "{answer}");
        println!("    {first}");
    }
    println!("    a form of 5 steps in one call: {}", times.told());
}

fn device(id: &str, here: &str, rows: Option<&Rows>) {
    println!("=== {id}");
    let agent = Agent::new();
    agent.told("device_start", json!({ "device": id }));
    agent.watched(Pace::Full);
    if let Some(rows) = rows {
        rows_opened(&agent, rows);
    }
    typed_and_tapped(&agent, here);
    lists(&agent, &format!("{here}form"));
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
    let port = page::serve();
    let here = format!("http://127.0.0.1:{port}/");
    if std::env::var_os("USTA_NO_WEB").is_none() {
        device("web", &here, None);
    }
    if let Ok(udid) = std::env::var("USTA_SIMULATOR") {
        let phone = Simulator::booted(&udid);
        device(&phone.id(), &here, Some(&IOS));
    }
    if let Ok(avd) = std::env::var("USTA_AVD") {
        let phone = Emulator::booted_for_nothing_to_stay(&avd);
        thread::sleep(AFTER_A_BOOT);
        let there = format!("http://10.0.2.2:{port}/");
        device(&phone.id(), &there, Some(&ANDROID));
    }
    println!("test how_long_a_press_takes ... ok");
}
