#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::time::Duration;

use ade_board::{Act, Aim, Expect, Platform, Scenario, Shelf, Step, Way, read, write};
use ade_devices::Key;

const SIGN_IN: &str = r#"version = 1
name = "Sign in"
about = "From the first screen to the cart"

[apps]
ios = "com.example.shop"
android = "com.example.shop"
web = "http://localhost:5173/"

[secrets]
password = "The password of the test user"

[[steps]]
type = "aigerim@example.com"
into = { role = "textbox", name = "Email" }

[[steps]]
type = "{password}"
into = { role = "textbox", name = "Password" }

[[steps]]
tap = { role = "button", name = "Sign in" }
android = { role = "button", name = "SIGN IN" }

[[steps]]
swipe = "up"
by = 0.4

[[steps]]
key = "enter"

[[steps]]
wait = 1.5

[[steps]]
tap = { at = [0.5, 0.25], from = "an image on Pixel 9" }

[[steps]]
check = "The cart has one item"
there = { role = "text", name = "1 item", nth = 2 }

[[steps]]
check = "The total is right"
of = { name = "Total" }
value = "12 ₸"

[[steps]]
note = "The picture looks good"
"#;

fn why(text: &str) -> String {
    read("sign-in.toml", text).unwrap_err().to_string()
}

fn swapped(from: &str, to: &str) -> String {
    assert!(SIGN_IN.contains(from));
    why(&SIGN_IN.replacen(from, to, 1))
}

#[test]
fn a_file_is_read_and_written_back_letter_for_letter() {
    let scenario = read("sign-in.toml", SIGN_IN).unwrap();
    assert_eq!(scenario.steps.len(), 10);
    assert_eq!(scenario.apps[&Platform::Web], "http://localhost:5173/");
    assert_eq!(scenario.placeholders(), ["password"]);
    assert_eq!(
        scenario.steps[2].own[&Platform::Android],
        Aim::named("button", "SIGN IN")
    );
    assert_eq!(
        scenario.steps[5].act,
        Act::Wait(Duration::from_millis(1500))
    );
    assert_eq!(write(&scenario), SIGN_IN);
}

#[test]
fn a_mistake_names_its_line() {
    assert_eq!(
        swapped("tap =", "tpa ="),
        "sign-in.toml, line 22: a step has no field tpa. Did you mean tap?"
    );
    assert_eq!(
        swapped("version = 1", "version = 2"),
        "sign-in.toml, line 1: this Usta reads version 1, the file says 2"
    );
    assert_eq!(
        swapped("by = 0.4", "by = 40"),
        "sign-in.toml, line 27: by is a share of the screen, from 0 to 1"
    );
    assert!(swapped("nth = 2", "nht = 2").contains("line 40: a target has no field nht"));
    assert!(swapped("key = \"enter\"", "key = \"entre\"").contains("line 30: there is no key"));
    assert!(swapped("about =", "abut =").contains("line 3: a scenario has no field abut"));
    assert!(swapped("ios = \"com", "iso = \"com").contains("line 6: [apps] has no field iso"));
    assert!(swapped("value = \"12 ₸\"", "value = 12 ₸").contains("line 45"));
    assert!(swapped("password = \"The", "code = \"The").contains("{password} is used"));
    assert!(swapped("wait = 1.5", "wait = 1.5\ntap = \"x\"").contains("one step does one thing"));
    assert!(swapped("there = {", "of = {").contains("needs either text or value"));
    assert!(why("name = \"x\"").contains("write version = 1"));
}

#[test]
fn the_short_form_of_a_target_is_its_name() {
    let text = "version = 1\nname = \"a\"\n[[steps]]\ntap = \"Save\"\n";
    let scenario = read("a.toml", text).unwrap();
    let save = Aim {
        name: Some("Save".to_owned()),
        ..Aim::default()
    };
    assert_eq!(scenario.steps[0].act, Act::Tap(save));
}

fn small(name: &str) -> Scenario {
    let steps = vec![
        Step::from(Act::Press(Key::Back)),
        Step::from(Act::Swipe {
            way: Way::Down,
            by: 0.5,
            on: None,
        }),
        Step::from(Act::Check {
            name: "Quotes \"and\" \\ lines\nstay".to_owned(),
            of: Aim::named("button", "Save"),
            expect: Expect::Gone,
        }),
    ];
    Scenario {
        name: name.to_owned(),
        apps: BTreeMap::from([(Platform::Web, "localhost:1".to_owned())]),
        steps,
        ..Scenario::default()
    }
}

#[test]
fn a_shelf_keeps_scenarios_by_a_readable_file_name_and_never_overwrites_by_itself() {
    let project = tempfile::tempdir().unwrap();
    let shelf = Shelf::of(project.path());
    assert_eq!(shelf.all().unwrap(), []);
    assert!(
        shelf
            .get("Sign in")
            .unwrap_err()
            .contains("no scenarios yet")
    );

    let kept = shelf.put(&small("Sign in, вход!"), false).unwrap();
    assert!(kept.ends_with(".ade/scenarios/sign-in-вход.toml"));
    assert_eq!(shelf.get("sign in вход").unwrap(), small("Sign in, вход!"));
    let twice = shelf.put(&small("Sign in, вход!"), false).unwrap_err();
    assert!(twice.contains("already"), "{twice}");
    shelf.put(&small("Sign in, вход!"), true).unwrap();

    let broken = project.path().join(".ade/scenarios/broken.toml");
    std::fs::write(broken, "version = 1\nnme = \"x\"\n").unwrap();
    let all = shelf.all().unwrap();
    assert_eq!(all.len(), 2);
    let error = all[0].scenario.as_ref().unwrap_err();
    assert!(error.contains("broken.toml, line 2"), "{error}");
    assert!(shelf.get("nowhere").unwrap_err().contains("sign-in-вход"));
}

#[test]
fn a_shelf_that_leads_outside_the_project_is_refused() {
    let (project, elsewhere) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    std::fs::create_dir(project.path().join(".ade")).unwrap();
    let link = project.path().join(".ade/scenarios");
    std::os::unix::fs::symlink(elsewhere.path(), link).unwrap();
    let refused = Shelf::of(project.path())
        .put(&small("a"), false)
        .unwrap_err();
    assert!(refused.contains("outside"), "{refused}");
}
