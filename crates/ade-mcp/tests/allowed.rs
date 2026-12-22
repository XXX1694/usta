#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs;

use ade_bridge::Tools;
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
