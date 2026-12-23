#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs;
use std::thread;
use std::time::{Duration, Instant};

use ade_mcp::{Asked, News};
use serde_json::{Value, json};
use support::harbor::{ONE, Pier, pier, pier_with};

const PASSWORD: &str = "hunter2-никому";

fn opened(pier: &Pier) {
    pier.told("device_start", json!({ "device": ONE }));
    pier.told("open_app", json!({ "target": "kz.harbor.app" }));
}

fn signing_in() -> Value {
    json!([
        { "type": PASSWORD, "into": "Password" },
        { "tap": "Sign in" },
        { "wait_for": "Trips" },
        { "check": "The first trip is there", "there": "Lisbon in October" },
    ])
}

#[test]
fn a_list_is_played_in_one_call_and_every_step_is_an_act_of_the_agent() {
    let pier = pier();
    opened(&pier);
    let mut news = pier.toolbox.viewport(pier.session).screens()[0].news();
    let begun = Instant::now();
    let text = pier.told("device_steps", json!({ "steps": signing_in() }));
    println!("PERF four steps on the demo phone: {:?}", begun.elapsed());
    assert!(text.starts_with("Played 4 steps in "), "{text}");
    assert!(
        text.contains(", one check passed. The screen now:"),
        "{text}"
    );
    assert!(text.contains("\"Lisbon in October\""), "{text}");
    assert!(!text.contains(PASSWORD));

    let acts: Vec<_> = std::iter::from_fn(|| news.try_recv().ok())
        .filter_map(|news| match news {
            News::Began(act) => Some(act),
            _ => None,
        })
        .collect();
    let words: Vec<&str> = acts.iter().map(|act| act.words.as_str()).collect();
    assert_eq!(
        words,
        [
            "Type password ••••",
            "Tap Sign in",
            "The first trip is there"
        ]
    );
    assert!(acts.iter().all(|act| act.by.agent.is_none()));
    assert!(acts[..2].iter().all(|act| act.area.is_some()));
}

#[test]
fn a_list_that_passed_becomes_a_scenario_without_its_password() {
    let pier = pier();
    opened(&pier);
    pier.told("device_steps", json!({ "steps": signing_in() }));
    let said = pier.told("scenario_save", json!({ "name": "Sign in" }));
    assert!(said.starts_with("Saved Sign in with 4 steps"), "{said}");
    let text = fs::read_to_string(pier.file("sign-in")).unwrap();
    assert!(!text.contains(PASSWORD), "{text}");
    for line in [
        "type = \"{password}\"",
        "into = { role = \"textbox\", name = \"Password\" }",
        "wait_for = { name = \"Trips\" }",
        "check = \"The first trip is there\"",
    ] {
        assert!(text.contains(line), "no {line} in\n{text}");
    }
}

#[test]
fn the_first_step_that_fails_ends_the_list_and_says_what_is_there_instead() {
    let pier = pier();
    opened(&pier);
    let steps = json!([
        { "type": PASSWORD, "into": "Password" },
        { "check": "One can register", "there": { "role": "button", "name": "Register" } },
        { "tap": "Sign in" },
    ]);
    let text = pier.told("device_steps", json!({ "steps": steps }));
    let start = "Step 2 of 3 failed (check: One can register): looked for the button \
                 \"Register\", the screen shows ";
    assert!(text.starts_with(start), "{text}");
    assert!(text.contains("Step 1 was done."), "{text}");
    assert!(!pier.notes(ONE).contains(&"tap".to_owned()));

    let wrong = pier.refused("device_steps", json!({ "steps": [{ "tpa": "x" }] }));
    assert_eq!(wrong, "Step 1: a step has no field tpa. Did you mean tap?");
    let unseen = pier.refused("device_steps", json!({ "steps": [{ "tap": "e999" }] }));
    assert!(
        unseen.contains("Step 1: there is no element e999"),
        "{unseen}"
    );
}

#[test]
fn a_reference_works_in_a_list_as_long_as_its_element_is_there() {
    let pier = pier();
    opened(&pier);
    let (password, sign_in) = (pier.reference("Password"), pier.reference("Sign in"));
    let steps = json!([
        { "type": PASSWORD, "into": password },
        { "tap": sign_in },
        { "check": "The form is gone", "gone": "Password" },
    ]);
    let text = pier.told("device_steps", json!({ "steps": steps }));
    assert!(text.starts_with("Played 3 steps"), "{text}");
}

#[test]
fn a_person_who_touches_the_screen_ends_the_list() {
    let pier = pier_with(Duration::from_millis(150));
    opened(&pier);
    let screen = pier.toolbox.viewport(pier.session).screens().remove(0);
    let hold = screen.live().hold().clone();
    let person = thread::spawn(move || {
        thread::sleep(Duration::from_millis(250));
        hold.touched();
    });
    let many: Vec<Value> = (0..12).map(|_| json!({ "key": "tab" })).collect();
    let text = pier.told("device_steps", json!({ "steps": many }));
    person.join().unwrap();
    assert!(
        text.contains("failed (press tab): the person used this device"),
        "{text}"
    );
}

#[test]
fn while_a_list_plays_another_press_waits_for_its_end() {
    let pier = pier_with(Duration::from_millis(100));
    opened(&pier);
    let (toolbox, session) = (pier.toolbox.clone(), pier.session);
    let playing = thread::spawn(move || {
        toolbox.answer_now(&Asked {
            session,
            tool: "device_steps".to_owned(),
            arguments: json!({ "steps": [{ "key": "tab" }, { "key": "tab" }, { "wait": 0.5 }] }),
            tool_use: None,
        })
    });
    thread::sleep(Duration::from_millis(200));
    let refused = pier.refused("device_key", json!({ "key": "enter" }));
    assert!(refused.contains("A list of steps is played"), "{refused}");
    assert!(!playing.join().unwrap().failed);
    pier.told("device_key", json!({ "key": "enter" }));
}

#[tokio::test]
async fn a_list_nobody_waits_for_any_more_stops() {
    let pier = pier();
    opened(&pier);
    let toolbox = pier.toolbox.clone();
    let many: Vec<Value> = (0..20).map(|_| json!({ "wait": 0.3 })).collect();
    let steps = json!({ "steps": many });
    let session = pier.session;
    let call = tokio::spawn(async move { toolbox.call(session, "device_steps", steps).await });
    tokio::time::sleep(Duration::from_millis(300)).await;
    call.abort();
    let begun = Instant::now();
    while pier.ask("device_key", json!({ "key": "tab" })).failed {
        assert!(begun.elapsed() < Duration::from_secs(2), "the list goes on");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[test]
fn the_checks_of_a_list_count_in_an_open_verification_run() {
    let pier = pier();
    opened(&pier);
    pier.told("verify_begin", json!({ "name": "Sign in" }));
    let shot = json!({ "reason": "failure_capture" });
    assert!(pier.ask("device_screenshot", shot.clone()).failed);
    let steps = json!([{ "check": "One can register", "there": "Register" }]);
    let text = pier.told("device_steps", json!({ "steps": steps }));
    assert!(text.contains("Nothing was done before it."), "{text}");
    assert!(pier.ask("device_screenshot", shot).picture.is_some());
}

#[test]
fn a_password_in_a_list_is_known_to_the_permission_card() {
    let pier = pier();
    opened(&pier);
    pier.told("get_accessibility_tree", json!({}));
    let asks = |steps: Value| {
        let arguments = json!({ "steps": steps });
        ade_bridge::Tools::types_a_password(&pier.toolbox, pier.session, &arguments)
    };
    let by_reference = json!([{ "type": "x", "into": { "ref": pier.reference("Password") } }]);
    assert!(asks(signing_in()) && asks(by_reference));
    assert!(
        asks(json!([{ "type": "x", "into": "Новый пароль" }])),
        "not on this screen yet"
    );
    assert!(!asks(
        json!([{ "tap": "Password" }, { "type": "x", "into": "Email" }])
    ));
}
