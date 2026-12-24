use std::fs;
use std::path::Path;

use ade_bridge::{Forwarder, Health, Installer};
use serde_json::{Value, json};

use crate::install::{installer, settings};

#[test]
fn the_hook_that_held_questions_before_the_terminal_saw_them_is_taken_out() {
    let home = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    let path = Installer::settings_path(project.path());
    let installer = installer(home.path());
    installer.install(project.path()).unwrap();
    let current = settings(project.path());
    let mut before = current.clone();
    let held = json!({ "matcher": "AskUserQuestion", "hooks": [{
        "type": "command",
        "command": Forwarder::at(home.path()).command("ask", "PreToolUse"),
    }] });
    let groups = before["hooks"]["PreToolUse"].as_array_mut().unwrap();
    groups.insert(1, held);
    fs::write(&path, before.to_string()).unwrap();

    assert_eq!(installer.health(project.path()), Health::Outdated);
    installer.install(project.path()).unwrap();
    assert_eq!(settings(project.path()), current);
}

#[test]
fn hooks_from_before_the_edit_guard_are_outdated_and_gain_it() {
    let home = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    let path = Installer::settings_path(project.path());
    let installer = installer(home.path());
    installer.install(project.path()).unwrap();
    let current = settings(project.path());
    let mut before = current.clone();
    let groups = before["hooks"]["PreToolUse"].as_array_mut().unwrap();
    groups.retain(|group| group["matcher"] != "Edit|Write|MultiEdit|NotebookEdit");
    assert_eq!(groups.len(), 2);
    fs::write(&path, before.to_string()).unwrap();

    assert_eq!(installer.health(project.path()), Health::Outdated);
    installer.install(project.path()).unwrap();

    assert_eq!(installer.health(project.path()), Health::Installed);
    assert_eq!(settings(project.path()), current);
}
