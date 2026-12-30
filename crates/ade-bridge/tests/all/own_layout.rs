use std::fs;
use std::path::Path;

use ade_bridge::{Does, Health, Installer};
use serde_json::{Value, json};

use crate::install::installer;
use crate::taken_back::{SETTINGS, project_with};

const LAYOUTS: [&str; 8] = [
    "{\n    \"env\": { \"A\": \"1\",   \"B\": \"2\" },\n\n    \"permissions\": {\"allow\": [\n        \"Bash(ls:*)\"\n    ]}\n}\n",
    "{\n\t\"model\": \"opus\",\n\t\"hooks\": {\n\t\t\"Stop\": [\n\t\t\t{ \"hooks\": [ {\"type\": \"command\", \"command\": \"say done\"} ] }\n\t\t]\n\t}\n}",
    "{ \"env\": {\"A\":\"1\"}, \"permissions\": {\"allow\": [\"Bash(ls:*)\"]},\n\t\"model\": \"opus\" }",
    "{\"env\":{\"A\":\"\\u0031\"},\"big\":1.0e3}",
    "{\r\n  \"env\": { \"A\": \"1\" },\r\n  \"hooks\": { \"Notification\": [{ \"hooks\": [{ \"type\": \"command\", \"command\": \"say hi\" }] }] },\r\n  \"model\": \"opus\"\r\n}\r\n",
    "\n\n{\n  \"env\": { \"A\": \"] } \\\" , {\" }\n}\n\n",
    "{\n  \"statusLine\": { \"type\": \"command\", \"command\": \"mine.sh\" },\n  \"env\": {}\n}",
    "{\"hooks\":{\"PreToolUse\":[{\"matcher\":\"Bash\",\"hooks\":[{\"type\":\"command\",\"command\":\"./guard.sh\"}]}]}}",
];

fn text_in(project: &Path) -> String {
    fs::read_to_string(project.join(SETTINGS)).unwrap()
}

fn leaves(installer: &Installer, project: &Path) -> Option<Does> {
    let steps = installer.would_remove(project).unwrap();
    let does = steps.does_to(&Installer::settings_path(project));
    steps.are_done().unwrap();
    does
}

#[test]
fn usta_adds_its_lines_and_leaves_every_other_letter_where_it_stood() {
    for theirs in LAYOUTS {
        let home = tempfile::tempdir().unwrap();
        let project = project_with(&[(SETTINGS, theirs)]);
        let installer = installer(home.path());

        installer.install(project.path()).unwrap();
        assert_eq!(installer.health(project.path()), Health::Installed);
        let once = text_in(project.path());
        installer.install(project.path()).unwrap();
        assert_eq!(
            text_in(project.path()),
            once,
            "a second time changes nothing"
        );
        fs::remove_dir_all(home.path().join("bridge/before")).unwrap();

        assert_eq!(leaves(&installer, project.path()), Some(Does::Trims));
        assert_eq!(text_in(project.path()), theirs, "without any record");
    }
}

#[test]
fn what_the_person_wrote_beside_the_lines_of_usta_keeps_its_layout() {
    for theirs in LAYOUTS {
        let home = tempfile::tempdir().unwrap();
        let project = project_with(&[(SETTINGS, theirs)]);
        let installer = installer(home.path());
        installer.install(project.path()).unwrap();
        let adds = |text: &str| text.replacen('{', "{ \"mine\" :[1,  2],\n", 1);
        let path = project.path().join(SETTINGS);
        fs::write(&path, adds(&text_in(project.path()))).unwrap();

        assert_eq!(leaves(&installer, project.path()), Some(Does::Trims));
        assert_eq!(text_in(project.path()), adds(theirs));
    }
}

#[test]
fn a_file_an_earlier_usta_wrote_loses_its_lines_and_nothing_else() {
    let home = tempfile::tempdir().unwrap();
    let project = project_with(&[(SETTINGS, "{\n  \"env\": {}\n}\n")]);
    let installer = installer(home.path());
    installer.install(project.path()).unwrap();
    let ours: Value = serde_json::from_str(&text_in(project.path())).unwrap();
    let mut mixed = json!({ "hooks": ours["hooks"], "model": "opus" });
    let of_the_person = json!({ "type": "command", "command": "say done" });
    let at_the_stop = mixed["hooks"]["Stop"][0]["hooks"].as_array_mut().unwrap();
    at_the_stop.insert(0, of_the_person.clone());
    at_the_stop.push(of_the_person);
    let path = project.path().join(SETTINGS);
    fs::write(&path, serde_json::to_string_pretty(&mixed).unwrap()).unwrap();
    fs::remove_dir_all(home.path().join("bridge/before")).unwrap();

    assert_eq!(leaves(&installer, project.path()), Some(Does::Trims));
    let handler = "          {\n            \"type\": \"command\",\n            \"command\": \"say done\"\n          }";
    let wanted = format!(
        "{{\n  \"hooks\": {{\n    \"Stop\": [\n      {{\n        \"hooks\": [\n{handler},\n{handler}\n        ]\n      }}\n    ]\n  }},\n  \"model\": \"opus\"\n}}"
    );
    assert_eq!(text_in(project.path()), wanted);
}

#[test]
fn a_file_that_says_one_name_twice_is_never_guessed_at() {
    let theirs =
        "{\"env\":{\"A\":\"1\"},\"env\":{\"A\":\"2\"},\"hooks\":{},\"hooks\":{\"Stop\":[]}}";
    let home = tempfile::tempdir().unwrap();
    let project = project_with(&[(SETTINGS, theirs)]);
    let installer = installer(home.path());
    installer.install(project.path()).unwrap();
    assert_eq!(installer.health(project.path()), Health::Installed);
    installer.remove(project.path()).unwrap();
    assert_eq!(text_in(project.path()), theirs);
}

#[test]
fn a_refused_link_says_what_stands_behind_it() {
    let home = tempfile::tempdir().unwrap();
    let installer = installer(home.path());
    let older = r#"{"hooks":{"Stop":[{"hooks":[{"type":"command","command":"/a/usta-hook"}]}]}}"#;
    for (behind, said) in [
        ("{\n \"env\": oops }", "line 2"),
        (older, "put a file in the place of the link"),
        ("{}", "it is a link, and Usta writes through no link"),
    ] {
        let project = project_with(&[("local.json", behind)]);
        let link = project.path().join(SETTINGS);
        fs::create_dir_all(link.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink("../local.json", &link).unwrap();
        let why = installer.install(project.path()).unwrap_err().to_string();
        assert!(why.contains(said), "{why}");
        let left = fs::read_to_string(project.path().join("local.json")).unwrap();
        assert_eq!(left, behind);
    }
}
