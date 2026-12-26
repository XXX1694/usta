use std::fs;

use ade_bridge::{Forwarder, Health, Installer};
use serde_json::json;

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
    assert_eq!(groups.len(), 3);
    fs::write(&path, before.to_string()).unwrap();

    assert_eq!(installer.health(project.path()), Health::Outdated);
    installer.install(project.path()).unwrap();

    assert_eq!(installer.health(project.path()), Health::Installed);
    assert_eq!(settings(project.path()), current);
}

#[test]
fn before_a_start_the_file_is_put_right_and_theirs_stays() {
    let home = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    let path = Installer::settings_path(project.path());
    let installer = installer(home.path());

    assert_eq!(installer.mends(project.path()).unwrap(), Health::Installed);
    let current = settings(project.path());
    let mut older = current.clone();
    older["model"] = json!("opus");
    older["hooks"]["Stop"] = json!([
        { "hooks": [{ "type": "command", "command": "say done" }] },
        { "hooks": [{ "type": "command", "command": "'/old/bin/usta-hook' ask Stop" }] },
    ]);
    fs::write(&path, older.to_string()).unwrap();

    assert_eq!(installer.mends(project.path()).unwrap(), Health::Installed);
    let mended = settings(project.path());
    assert_eq!(mended["model"], "opus");
    let stops = mended["hooks"]["Stop"].as_array().unwrap();
    assert_eq!(stops.len(), 2, "{stops:?}");
    assert_eq!(stops[0]["hooks"][0]["command"], "say done");
    assert_eq!(stops[1], current["hooks"]["Stop"][0]);

    let once = fs::read_to_string(&path).unwrap();
    installer.mends(project.path()).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), once);
}

#[test]
fn before_a_start_nothing_is_made_where_there_is_no_folder_and_a_mistake_is_left() {
    let home = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    let installer = installer(home.path());
    let gone = project.path().join("gone");
    assert_eq!(installer.mends(&gone).unwrap(), Health::Missing);
    assert!(!gone.exists());

    let path = Installer::settings_path(project.path());
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, "{ oops").unwrap();
    let found = installer.mends(project.path()).unwrap();
    assert_eq!(found, Health::Unreadable);
    assert_eq!(fs::read_to_string(&path).unwrap(), "{ oops");
}
