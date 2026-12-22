#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs;
use std::sync::atomic::Ordering;
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, Instant};

use ade_bridge::Tools;
use ade_core::SessionId;
use ade_mcp::Asked;
use serde_json::{Value, json};
use support::harbor::{ONE, Pier, TWO, pier, run_in};

const RUN: &str = "scenario_run";
const FILE: &str = r#"version = 1
name = "Look around"

[apps]
ios = "kz.harbor.app"

[[steps]]
tap = "Sign in"
"#;

fn put(pier: &Pier, text: &str) {
    let file = pier.file("look-around");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}

fn call(devices: &[&str]) -> Value {
    json!({ "name": "Look around", "devices": devices })
}

fn shown(pier: &Pier, devices: &[&str]) -> String {
    let plan = pier.toolbox.plan_of(pier.session, RUN, &call(devices));
    plan.expect("the card says nothing about the run")
}

#[test]
fn the_card_says_every_step_and_which_device_is_already_on() {
    let pier = pier();
    put(&pier, FILE);
    assert_eq!(
        shown(&pier, &[ONE, TWO]),
        "Already on, the run takes it over: Phone One\n\
         Scenario \"Look around\"\n\
         Quits and opens kz.harbor.app on ios\n\
         1. Tap \"Sign in\""
    );
    assert!(shown(&pier, &[TWO]).starts_with("Scenario "));
    let other = pier.toolbox.plan_of(pier.session, "device_tap", &json!({}));
    assert_eq!(other, None);
}

#[test]
fn only_what_was_shown_runs() {
    let pier = pier();
    put(&pier, FILE);
    shown(&pier, &[TWO]);
    put(&pier, &FILE.replace("Sign in", "Delete my account"));
    let refused = pier.refused(RUN, call(&[TWO]));
    assert!(refused.contains("not the one whose steps"), "{refused}");
    assert!(pier.notes(TWO).is_empty(), "{:?}", pier.notes(TWO));

    assert!(shown(&pier, &[TWO]).contains("Delete my account"));
    put(&pier, FILE);
    pier.refused(RUN, call(&[TWO]));

    shown(&pier, &[TWO]);
    let run = run_in(&pier.told(RUN, call(&[TWO])));
    assert!(pier.until_over(&run).contains("passed on Phone Two"));
}

#[test]
fn a_file_that_could_not_be_shown_does_not_run_once_it_can_be_read() {
    let pier = pier();
    put(&pier, "steps = 7");
    let said = shown(&pier, &[TWO]);
    assert!(said.contains("look-around.toml"), "{said}");
    put(&pier, FILE);
    let refused = pier.refused(RUN, call(&[TWO]));
    assert!(refused.contains("not the one whose steps"), "{refused}");
}

#[test]
fn a_run_does_not_take_a_device_on_which_a_list_is_played() {
    let pier = pier();
    put(&pier, FILE);
    pier.told("device_start", json!({ "device": ONE }));
    pier.told("open_app", json!({ "target": "kz.harbor.app" }));
    let toolbox = pier.toolbox.clone();
    let session = pier.session;
    let playing = thread::spawn(move || {
        let steps = json!({ "steps": [{ "wait": 1.5 }, { "wait": 0.01 }] });
        toolbox.answer_now(&Asked {
            session,
            tool: "device_steps".to_owned(),
            arguments: steps,
            tool_use: None,
        })
    });
    let begun = Instant::now();
    let tap = json!({ "x": 1, "y": 1 });
    while !pier.ask("device_tap", tap.clone()).failed {
        assert!(
            begun.elapsed() < Duration::from_secs(1),
            "the list never began"
        );
        thread::sleep(Duration::from_millis(5));
    }

    let run = run_in(&pier.told(RUN, call(&[ONE])));
    let text = pier.until_over(&run);

    assert!(
        text.contains("A list of steps is played on this device"),
        "{text}"
    );
    assert!(!playing.is_finished(), "the list was over before the run");
    let refused = pier.refused("device_tap", tap);
    assert!(refused.contains("A list of steps is played"), "{refused}");
    let played = playing.join().unwrap();
    assert!(played.text.starts_with("Played 2 steps"), "{}", played.text);
}

#[test]
fn a_password_that_the_screen_repeats_stays_out_of_every_answer() {
    const PASSWORD: &str = "hunter2-никому";
    let pier = pier();
    pier.told("device_start", json!({ "device": ONE }));
    pier.told("open_app", json!({ "target": "kz.harbor.app" }));
    pier.weather.echoes.store(true, Ordering::SeqCst);
    let steps = json!([
        { "type": PASSWORD, "into": "Password" },
        { "tap": "You typed nothing" },
    ]);
    let failed = pier.told("device_steps", json!({ "steps": steps }));
    assert!(failed.starts_with("Step 2 of 2 failed"), "{failed}");
    assert!(failed.contains("You typed ••••"), "{failed}");
    assert!(!failed.contains(PASSWORD), "{failed}");

    let console = pier.told("web_console", json!({}));
    assert_eq!(console, "the form got ••••");
}

#[test]
fn a_session_neither_stops_nor_reads_the_run_of_another() {
    let mut pier = pier();
    put(&pier, &format!("{FILE}\n[[steps]]\nwait = 60\n"));
    let run = run_in(&pier.told(RUN, call(&[TWO])));
    let owner = std::mem::replace(&mut pier.session, SessionId::new());
    let known = json!({ "run": run });
    let refused = pier.refused("scenario_result", known.clone());
    assert!(refused.contains("in this session"), "{refused}");
    pier.refused("scenario_stop", known.clone());

    pier.session = owner;
    assert!(
        pier.told("scenario_result", known.clone())
            .contains(" is running, ")
    );
    pier.told("scenario_stop", known);
    assert!(pier.until_over(&run).contains("was stopped"));
}

#[test]
fn a_run_stops_while_its_phone_still_boots_and_the_phone_is_given_back() {
    let pier = pier();
    put(&pier, FILE);
    let (booted, boots) = channel();
    *pier.weather.starting.lock().unwrap() = Some(boots);
    let run = run_in(&pier.told(RUN, call(&[TWO])));
    let begun = Instant::now();
    let soon = Duration::from_secs(5);
    while pier.weather.starting.lock().unwrap().is_some() {
        assert!(begun.elapsed() < soon, "no lane asked for its phone");
        thread::sleep(Duration::from_millis(2));
    }

    pier.told("scenario_stop", json!({ "run": run }));
    let text = pier.until_over(&run);
    assert!(text.contains("was stopped"), "{text}");
    assert!(begun.elapsed() < soon, "the run waited for the boot");

    booted.send(()).unwrap();
    while !pier.notes(TWO).contains(&"stop".to_owned()) {
        assert!(begun.elapsed() < soon * 2, "the phone stays on");
        thread::sleep(Duration::from_millis(2));
    }
}
