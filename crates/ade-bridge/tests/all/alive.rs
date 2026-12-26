use std::path::Path;
use std::process::Command;

use ade_bridge::quote;
use serde_json::{Value, json};

use crate::install::{installer, settings};
use crate::support::rig;

#[tokio::test(flavor = "multi_thread")]
async fn a_status_line_alone_does_not_say_that_the_hooks_live() {
    let mut rig = rig().await;
    let line = json!({ "session_id": "s", "rate_limits": {
        "five_hour": { "used_percentage": 41 }
    } });
    assert_eq!(rig.send("/status/", &line.to_string()).await.0, 200);
    rig.quiet().await;
    let session = rig.latest_session();
    assert!(session.plan.is_some(), "its figures are read all the same");
    assert_eq!(session.heard_at, None, "nobody guards this agent");

    let session = rig
        .told("SessionStart", json!({ "source": "startup" }))
        .await;
    assert!(session.heard_at.is_some());
}

#[test]
fn a_session_is_given_the_hooks_of_the_file_word_for_word() {
    let (home, project) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let installer = installer(home.path());
    installer.install(project.path()).unwrap();

    let given: Value = serde_json::from_str(&installer.for_one_session()).unwrap();

    assert!(given["hooks"].is_object(), "{given}");
    assert_eq!(given["hooks"], settings(project.path())["hooks"]);
}

#[test]
fn beside_a_line_of_the_person_a_session_is_given_the_guard_alone() {
    let home = tempfile::tempdir().unwrap();
    let installer = installer(home.path());
    let whole: Value = serde_json::from_str(&installer.for_one_session()).unwrap();
    let beside: Value = serde_json::from_str(&installer.beside_their_own_line()).unwrap();
    assert!(beside.get("statusLine").is_none());
    assert_eq!(beside["hooks"], whole["hooks"]);
    assert_eq!(beside["disableAllHooks"], false);
}

#[test]
fn what_a_session_is_given_passes_the_shells_whole() {
    let home = Path::new("/Users/Айгерим/Library/Application Support/Usta");
    let given = installer(home).for_one_session();
    assert!(given.len() < 12 * 1024, "{} bytes", given.len());
    let shells = ["/bin/sh", "/bin/bash", "/bin/zsh"].map(Path::new);
    for shell in shells.into_iter().filter(|shell| shell.exists()) {
        let line = format!("printf '%s' {}", quote(&given));
        let printed = Command::new(shell).args(["-c", &line]).output().unwrap();
        let printed = String::from_utf8(printed.stdout).unwrap();
        assert_eq!(printed, given, "{}", shell.display());
    }
}
