#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs;
use std::time::{Duration, Instant};

use ade_board::RunIs;
use ade_mcp::{News, SCENARIO};
use serde_json::json;
use support::harbor::{ONE, Pier, TWO, pier, pier_with, run_in};

const PASSWORD: &str = "hunter2-никому";

fn recorded(pier: &Pier) -> String {
    pier.told("device_start", json!({ "device": ONE }));
    pier.told("open_app", json!({ "target": "kz.harbor.app" }));
    let password = pier.reference("Password");
    pier.told("verify_begin", json!({ "name": "Sign in" }));
    pier.told("device_type", json!({ "ref": password, "text": PASSWORD }));
    let sign_in = pier.reference("Sign in");
    pier.told("device_tap", json!({ "ref": sign_in }));
    let trips = pier.reference("Trips");
    let there = json!({ "name": "The trips are open", "passed": true, "ref": trips });
    pier.told("verify_check", there);
    let gone = json!({ "name": "The form is gone", "passed": true, "gone": "Password" });
    pier.told("verify_check", gone);
    let words = json!({ "name": "The first one is Lisbon in October", "passed": true });
    pier.told("verify_check", words);
    pier.told("verify_finish", json!({}));
    pier.told(
        "scenario_save",
        json!({ "about": "Signing in shows the trips" }),
    )
}

fn values() -> serde_json::Value {
    json!({ "password": PASSWORD })
}

#[test]
fn a_verification_run_becomes_a_file_that_a_person_can_read() {
    let pier = pier();
    assert!(
        pier.refused("scenario_save", json!({}))
            .contains("no finished verification run")
    );
    let said = recorded(&pier);
    assert!(said.starts_with("Saved Sign in with 5 steps"), "{said}");
    assert!(said.contains("android and web only after"), "{said}");
    assert!(said.contains("A run asks for password"), "{said}");
    assert!(said.contains("read from its words"), "{said}");
    let text = fs::read_to_string(pier.file("sign-in")).unwrap();
    assert_eq!(
        text,
        r#"version = 1
name = "Sign in"
about = "Signing in shows the trips"

[apps]
ios = "kz.harbor.app"

[secrets]
password = "for the field Password"

[[steps]]
type = "{password}"
into = { role = "textbox", name = "Password" }

[[steps]]
tap = { role = "button", name = "Sign in" }

[[steps]]
check = "The trips are open"
there = { role = "heading", name = "Trips" }

[[steps]]
check = "The form is gone"
gone = { name = "Password" }

[[steps]]
check = "The first one is Lisbon in October"
there = { role = "cell", name = "Lisbon in October" }
"#
    );
    let again = pier.refused("scenario_save", json!({}));
    assert!(again.contains("already a scenario sign-in"), "{again}");
    let more = json!({ "replace": true, "apps": { "web": "http://localhost:5173" } });
    assert!(
        pier.told("scenario_save", more)
            .contains("on android only after")
    );
    let list = pier.told("scenario_list", json!({}));
    assert!(
        list.starts_with(
            "sign-in: 5 steps, on ios, web, needs values for password\nThis Mac runs about "
        ),
        "{list}"
    );
}

#[test]
fn two_phones_play_it_at_once_without_the_agent_and_one_of_them_is_the_agents_own() {
    let pier = pier();
    recorded(&pier);
    let asked = pier.refused(
        "scenario_run",
        json!({ "name": "Sign in", "devices": [ONE] }),
    );
    assert!(asked.contains("needs a value for password"), "{asked}");

    let mut own_news = pier.toolbox.viewport(pier.session).screens()[0].news();
    let order = json!({
        "name": "Sign in",
        "devices": [ONE, TWO],
        "variants": [{ "theme": "dark" }],
        "values": values(),
    });
    let started = pier.told("scenario_run", order);
    let run = run_in(&started);
    let text = pier.until_over(&run);
    assert!(text.starts_with("Sign in passed on all 2 lanes"), "{text}");
    assert!(
        text.contains("- Phone One, dark: passed, 5 steps"),
        "{text}"
    );
    assert!(text.contains("report.html") && text.chars().count() <= 1_500);
    assert!(!text.contains(PASSWORD));
    let report = pier.home.path().join("reports").join(&run);
    assert!(report.join("report.json").is_file());

    let began: Vec<_> = std::iter::from_fn(|| own_news.try_recv().ok())
        .filter_map(|news| match news {
            News::Began(act) => Some(act),
            _ => None,
        })
        .collect();
    assert!(
        began
            .iter()
            .all(|act| act.by.agent.as_deref() == Some(SCENARIO))
    );
    let words: Vec<&str> = began.iter().map(|act| act.words.as_str()).collect();
    assert_eq!(
        words,
        [
            "Open kz.harbor.app",
            "Type password ••••",
            "Tap Sign in",
            "The trips are open",
            "The form is gone",
            "The first one is Lisbon…",
        ]
    );
    assert!(began[2].area.is_some(), "the cursor knows where to go");

    let one = pier.notes(ONE);
    assert!(one.contains(&format!("type {PASSWORD}")));
    assert!(
        !one.contains(&"stop".to_owned()),
        "the agent's own phone stays"
    );
    let two = pier.notes(TWO);
    assert_eq!(two.first().map(String::as_str), Some("set theme"));
    assert_eq!(two[two.len() - 2..], ["put back theme", "stop"]);
    pier.told("device_tap", json!({ "ref": pier.reference("Search") }));
}

#[test]
fn while_a_scenario_runs_the_agent_waits_and_the_view_sees_every_lane() {
    let pier = pier_with(Duration::from_millis(200));
    recorded(&pier);
    let order = json!({ "name": "sign-in", "devices": [ONE, TWO], "values": values() });
    let run = run_in(&pier.told("scenario_run", order));
    let board = pier.toolbox.board();
    let gives_up = Instant::now() + Duration::from_secs(10);
    let seen = loop {
        let state = board.state().borrow().clone();
        let state = state.run(&run).unwrap().clone();
        let works = |at: usize| {
            let lane = &state.lanes[at];
            lane.screen.is_some() && !lane.state.is_over()
        };
        if works(0) && works(1) {
            break state;
        }
        assert!(Instant::now() < gives_up, "{state:#?}");
        std::thread::sleep(Duration::from_millis(1));
    };
    for (lane, id) in seen.lanes.iter().zip([ONE, TWO]) {
        let screen = board.screen(&seen, lane).unwrap();
        assert_eq!((screen.id(), screen.open()), (id, true));
        while screen.live().pictures().borrow().is_none() {
            assert!(Instant::now() < gives_up, "no picture of {id}");
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    for (tool, arguments) in [
        ("device_tap", json!({ "x": 10, "y": 10 })),
        ("open_app", json!({ "target": "kz.other" })),
        ("device_stop", json!({})),
    ] {
        let refused = pier.refused(tool, arguments);
        assert!(
            refused.contains("A scenario runs on this device now"),
            "{refused}"
        );
    }
    pier.told("get_accessibility_tree", json!({}));
    let stopping = pier.told("scenario_stop", json!({ "run": run }));
    assert!(stopping.contains("put back first"), "{stopping}");
    assert!(pier.until_over(&run).contains("was stopped"));
    pier.told("device_stop", json!({}));
}

#[test]
fn a_person_who_touches_the_screen_goes_before_the_runner() {
    let pier = pier_with(Duration::from_millis(20));
    recorded(&pier);
    let screen = pier.toolbox.viewport(pier.session).screens().remove(0);
    let hold = screen.live().hold().clone();
    hold.take_over();
    let order = json!({ "name": "sign-in", "devices": [ONE], "values": values() });
    let before = pier.notes(ONE).len();
    let run = run_in(&pier.told("scenario_run", order));
    std::thread::sleep(Duration::from_millis(400));
    assert_eq!(pier.notes(ONE).len(), before, "the runner did not wait");
    hold.give_back();
    assert!(pier.until_over(&run).contains("passed on Phone One"));
}

#[test]
fn a_run_ends_with_its_session_and_first_puts_everything_back() {
    let pier = pier_with(Duration::from_millis(40));
    recorded(&pier);
    let order = json!({
        "name": "sign-in",
        "devices": [ONE, TWO],
        "variants": [{ "theme": "dark" }],
        "values": values(),
    });
    let run = run_in(&pier.told("scenario_run", order));
    let board = pier.toolbox.board();
    let gives_up = Instant::now() + Duration::from_secs(10);
    while !pier.notes(ONE).contains(&"set theme".to_owned())
        || !pier.notes(TWO).contains(&"set theme".to_owned())
    {
        assert!(Instant::now() < gives_up, "no lane began");
        std::thread::sleep(Duration::from_millis(1));
    }
    pier.toolbox.close(pier.session);
    let state = board.state().borrow().clone();
    let state = state.run(&run).unwrap();
    assert_eq!(state.is, RunIs::Stopped);
    for phone in [ONE, TWO] {
        let notes = pier.notes(phone);
        assert_eq!(
            notes[notes.len() - 2..],
            ["put back theme", "stop"],
            "{notes:?}"
        );
    }
}

fn a_dark_run_going_on(pier: &Pier) {
    recorded(pier);
    let order = json!({
        "name": "Sign in",
        "devices": [ONE, TWO],
        "variants": [{ "theme": "dark" }],
        "values": values(),
    });
    pier.told("scenario_run", order);
    let gives_up = Instant::now() + Duration::from_secs(10);
    let is_dark = |phone: &str| pier.notes(phone).contains(&"set theme".to_owned());
    while !(is_dark(ONE) && is_dark(TWO)) {
        assert!(Instant::now() < gives_up, "the run never began");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn quitting_during_a_run_gives_the_devices_back_before_it_waits_for_the_run() {
    let pier = pier_with(Duration::from_millis(150));
    a_dark_run_going_on(&pier);

    pier.toolbox.close_all();

    let log = pier.log.lock().unwrap().clone();
    let at = |line: &str| log.iter().position(|known| known == line);
    let given_back = at("machine abandon").unwrap();
    for phone in [ONE, TWO] {
        let light = at(&format!("{phone} put back theme")).unwrap();
        assert!(given_back < light, "{log:?}");
    }
}

#[test]
fn a_quit_can_wait_until_every_device_has_its_settings_back() {
    let pier = pier_with(Duration::from_millis(50));
    a_dark_run_going_on(&pier);

    assert!(pier.toolbox.end_runs());

    for phone in [ONE, TWO] {
        let notes = pier.notes(phone);
        assert!(notes.contains(&"put back theme".to_owned()), "{notes:?}");
    }
    assert!(
        !pier
            .log
            .lock()
            .unwrap()
            .contains(&"machine abandon".to_owned())
    );
    assert!(pier.toolbox.end_runs(), "nothing is left to wait for");
}

#[test]
fn what_an_usta_that_was_killed_still_owes_is_put_back_when_the_device_starts_again() {
    let first = pier_with(Duration::from_millis(40));
    recorded(&first);
    let order = json!({
        "name": "sign-in",
        "devices": [TWO],
        "variants": [{ "theme": "dark" }],
        "values": values(),
    });
    let run = run_in(&first.told("scenario_run", order));
    let owed = first.home.path().join("reports/owed.json");
    let gives_up = Instant::now() + Duration::from_secs(10);
    while !owed.exists() {
        assert!(Instant::now() < gives_up, "nothing was written down");
        std::thread::sleep(Duration::from_millis(1));
    }
    let left = fs::read(&owed).unwrap();
    let written = String::from_utf8_lossy(&left);
    assert!(written.contains("ios:ios:two for good"), "{written}");
    first.until_over(&run);
    assert!(!owed.exists(), "a debt that is paid is forgotten");

    let second = pier();
    let reports = second.home.path().join("reports");
    fs::create_dir_all(&reports).unwrap();
    fs::write(reports.join("owed.json"), left).unwrap();
    let again = second.again();
    again.told("device_start", json!({ "device": ONE }));
    assert!(again.notes(ONE).is_empty());
    again.told("device_start", json!({ "device": TWO }));
    assert_eq!(again.notes(TWO), ["put back theme"]);
    assert!(!reports.join("owed.json").exists());
}

#[test]
fn a_device_of_another_session_is_left_alone() {
    let pier = pier();
    recorded(&pier);
    let other = ade_core::SessionId::new();
    pier.toolbox.hand_over(other, TWO).unwrap();
    let before = pier.notes(TWO).len();
    let order = json!({ "name": "sign-in", "devices": [ONE, TWO], "values": values() });
    let run = run_in(&pier.told("scenario_run", order));
    let text = pier.until_over(&run);
    assert!(text.contains("- Phone One: passed"), "{text}");
    let refused = "Phone Two failed before the first step: the device could not be used: \
                   another session of Usta uses it.";
    assert!(text.contains(refused), "{text}");
    let line = "- Phone Two: FAILED before the first step, as said above";
    assert!(text.contains(line), "{text}");
    let done = pier.notes(TWO).split_off(before);
    assert!(done.is_empty(), "{done:?}");
}

#[test]
fn a_wrong_call_is_answered_in_words() {
    let pier = pier();
    recorded(&pier);
    let run = |more: serde_json::Value| {
        let mut order = json!({ "name": "sign-in", "devices": [ONE], "values": values() });
        for (key, value) in more.as_object().unwrap() {
            order[key] = value.clone();
        }
        pier.refused("scenario_run", order)
    };
    assert!(run(json!({ "name": "nothing" })).contains("Known: sign-in"));
    assert!(run(json!({ "devices": ["android:x"] })).contains("There is no device android:x"));
    assert!(run(json!({ "devices": ["ios"] })).contains("several devices of the kind ios"));
    assert!(run(json!({ "devices": ["web"] })).contains("names no app for web"));
    let odd = run(json!({ "variants": [{ "theme": "blue" }] }));
    assert_eq!(odd, "theme takes light, dark, not blue.");
    assert!(run(json!({ "variants": [{ "colour": 1 }] })).contains("not colour"));
    assert!(
        pier.refused("scenario_result", json!({ "run": "x" }))
            .contains("no such run")
    );
    assert!(
        pier.refused("scenario_stop", json!({ "run": "x" }))
            .contains("not going on")
    );
    let stray = json!({ "name": "It is there", "passed": true, "ref": "e99" });
    pier.told("verify_begin", json!({ "name": "again" }));
    assert!(
        pier.refused("verify_check", stray)
            .contains("no element e99")
    );

    fs::write(pier.file("broken"), "version = 1\nname = \"x\"\nstep = 1\n").unwrap();
    let list = pier.told("scenario_list", json!({}));
    assert!(
        list.contains("broken: cannot be read, broken.toml, line 3"),
        "{list}"
    );
}
