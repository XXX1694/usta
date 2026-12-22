#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs;
use std::time::{Duration, Instant};

use serde_json::json;
use support::harbor::{ONE, Pier, TWO, pier_with};

const FILE: &str = r#"version = 1
name = "Wait"

[apps]
ios = "kz.harbor.app"

[[steps]]
wait = 30
"#;

fn a_dark_run_going_on(pier: &Pier) {
    let file = pier.file("wait");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, FILE).unwrap();
    let order = json!({
        "name": "Wait",
        "devices": [ONE, TWO],
        "variants": [{ "theme": "dark" }],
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
