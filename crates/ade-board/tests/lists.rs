#![allow(clippy::unwrap_used, clippy::expect_used)]

use ade_board::{Act, Aim, Expect, LONGEST_LIST, Step, Way, steps_in};
use ade_devices::Key;
use serde_json::{Value, json};

fn known(reference: &str) -> Option<Aim> {
    (reference == "e7").then(|| Aim {
        reference: Some("e7".to_owned()),
        ..Aim::named("button", "Pay")
    })
}

fn acts(list: Value) -> Vec<Act> {
    let steps = steps_in(&list, known).unwrap();
    steps.into_iter().map(|step: Step| step.act).collect()
}

fn named(name: &str) -> Aim {
    Aim {
        name: Some(name.to_owned()),
        ..Aim::default()
    }
}

#[test]
fn a_list_speaks_the_words_of_a_scenario() {
    let read = acts(json!([
        { "open": "localhost:5173" },
        { "type": "a {b}", "into": "Name" },
        { "tap": { "role": "button", "name": "Save" }, "into": null },
        { "key": "enter" },
        { "swipe": "up", "by": 0.4 },
        { "wait_for": "Saved" },
        { "check": "It is there", "there": "Saved" },
        { "check": "The sum", "of": "Total", "value": "12" },
    ]));
    assert_eq!(
        read[1],
        Act::Type {
            text: "a {{b}".to_owned(),
            into: Some(named("Name")),
        }
    );
    assert_eq!(read[2], Act::Tap(Aim::named("button", "Save")));
    assert_eq!(read[3], Act::Press(Key::Enter));
    assert!(matches!(read[4], Act::Swipe { way: Way::Up, by, .. } if by == 0.4));
    assert_eq!(read[5], Act::WaitFor(named("Saved")));
    let Act::Check { expect, .. } = &read[7] else {
        panic!("not a check");
    };
    assert_eq!(*expect, Expect::Value("12".to_owned()));
}

#[test]
fn a_reference_points_at_what_the_agent_saw() {
    let pay = known("e7").unwrap();
    let read = acts(json!([
        { "tap": "e7" },
        { "tap": { "ref": "e7" } },
        { "type": "x", "into": "e7" },
        { "check": "One can pay", "enabled": "e7" },
    ]));
    assert_eq!((&read[0], &read[1]), (&Act::Tap(pay.clone()), &read[0]));
    assert!(matches!(&read[2], Act::Type { into: Some(into), .. } if *into == pay));
    assert!(matches!(&read[3], Act::Check { of, expect: Expect::Enabled, .. } if *of == pay));
}

#[test]
fn a_mistake_names_the_step() {
    let why = |list: Value| steps_in(&list, known).unwrap_err();
    assert_eq!(
        why(json!([{ "tap": "Save" }, { "tapp": "Save" }])),
        "Step 2: a step has no field tapp. Did you mean tap?"
    );
    assert_eq!(
        why(json!([{ "tap": "e99" }])),
        "Step 1: there is no element e99 on the last read screen"
    );
    assert!(why(json!([{ "tap": "a", "key": "enter" }])).contains("one step does one thing"));
    assert!(why(json!([])).starts_with("Give steps as a list"));
    assert!(why(json!(["Save"])).contains("a step is an object"));
    let many = vec![json!({ "key": "tab" }); LONGEST_LIST + 1];
    assert!(why(Value::Array(many)).contains("takes 25 steps at most, this one has 26"));
}
