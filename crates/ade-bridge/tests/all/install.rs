use std::fs;
use std::path::Path;

use ade_bridge::{BridgeError, Forwarder, Health, Installer, OBSERVED};
use serde_json::{Value, json};

fn installer(home: &Path) -> Installer {
    Installer::new(Forwarder::at(home))
}

fn settings(root: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(Installer::settings_path(root)).unwrap()).unwrap()
}

fn commands(settings: &Value, event: &str) -> Vec<String> {
    settings["hooks"][event]
        .as_array()
        .into_iter()
        .flatten()
        .flat_map(|group| group["hooks"].as_array().cloned().unwrap_or_default())
        .filter_map(|handler| handler["command"].as_str().map(str::to_owned))
        .collect()
}

#[test]
fn a_project_without_settings_gets_every_hook_and_no_status_line() {
    let home = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    let installer = installer(home.path());
    assert_eq!(installer.health(project.path()), Health::Missing);

    installer.install(project.path()).unwrap();

    let written = settings(project.path());
    let script = home.path().join("bin/usta-hook");
    let forwarder = Forwarder::at(home.path());
    for event in OBSERVED {
        let found = commands(&written, event);
        assert!(
            found.contains(&forwarder.command("notify", event)),
            "{event}: {found:?}"
        );
    }
    assert_eq!(
        commands(&written, "Stop"),
        [format!(
            "[ -x '{0}' ] && '{0}' ask Stop || true",
            script.display()
        )]
    );
    assert_eq!(written["hooks"]["Stop"][0]["hooks"][0]["timeout"], 3_660);
    assert_eq!(
        written["hooks"]["Stop"][0]["hooks"][0]["async"],
        Value::Null
    );
    assert_eq!(
        commands(&written, "PermissionRequest"),
        [forwarder.command("ask", "PermissionRequest")]
    );
    assert_eq!(
        written["hooks"]["PermissionRequest"][0]["matcher"],
        Value::Null,
        "a question of the agent comes the same way as a permission"
    );
    let guard = &written["hooks"]["PreToolUse"][1];
    assert_eq!(guard["matcher"], "Bash");
    assert_eq!(
        guard["hooks"][0]["command"],
        forwarder.command("guard", "PreToolUse")
    );
    assert_eq!(guard["hooks"][0]["timeout"], 10);
    let edits = &written["hooks"]["PreToolUse"][2];
    assert_eq!(edits["matcher"], "Edit|Write|MultiEdit|NotebookEdit");
    assert_eq!(edits["hooks"][0]["timeout"], 10);
    assert_eq!(edits["hooks"][0]["async"], Value::Null);
    assert_eq!(
        edits["hooks"][0]["command"],
        forwarder.command("guard", "PreToolUse")
    );
    assert_eq!(
        written["hooks"]["SessionStart"][0]["hooks"][0]["async"],
        true
    );
    assert!(written.get("statusLine").is_none());
    let given: Value = serde_json::from_str(&installer.for_one_session()).unwrap();
    assert_eq!(given["statusLine"], ours(home.path()));
    assert_eq!(installer.health(project.path()), Health::Installed);
    assert!(!project.path().join(".claude/settings.json").exists());
}

#[test]
fn settings_the_user_already_has_are_kept_in_place_and_come_back_on_removal() {
    let home = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    let path = Installer::settings_path(project.path());
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let theirs = json!({
        "permissions": { "allow": ["Bash(cargo test:*)"] },
        "hooks": {
            "Stop": [{ "hooks": [{ "type": "command", "command": "say done" }] }],
            "PreToolUse": [{ "matcher": "Bash", "hooks": [{ "type": "command", "command": "./guard.sh" }] }]
        },
        "statusLine": { "type": "command", "command": "~/.claude/statusline.sh" },
        "env": { "FOO": "bar" }
    });
    fs::write(&path, serde_json::to_string_pretty(&theirs).unwrap()).unwrap();
    let installer = installer(home.path());

    installer.install(project.path()).unwrap();
    let once = fs::read_to_string(&path).unwrap();
    installer.install(project.path()).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), once);

    let merged = settings(project.path());
    let keys: Vec<&str> = merged
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys, ["permissions", "hooks", "statusLine", "env"]);
    assert_eq!(merged["statusLine"], theirs["statusLine"]);
    assert_eq!(commands(&merged, "Stop")[0], "say done");
    assert_eq!(commands(&merged, "Stop").len(), 2);
    assert_eq!(commands(&merged, "PreToolUse")[0], "./guard.sh");
    assert_eq!(commands(&merged, "PreToolUse").len(), 4);
    assert_eq!(installer.health(project.path()), Health::Installed);

    installer.remove(project.path()).unwrap();
    assert_eq!(settings(project.path()), theirs);
    assert_eq!(installer.health(project.path()), Health::Missing);
}

#[test]
fn removal_deletes_a_file_that_held_nothing_else() {
    let home = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    let installer = installer(home.path());
    installer.install(project.path()).unwrap();
    installer.remove(project.path()).unwrap();
    assert!(!Installer::settings_path(project.path()).exists());
    installer.remove(project.path()).unwrap();
}

#[test]
fn a_status_line_chosen_elsewhere_is_not_overridden() {
    let home = tempfile::tempdir().unwrap();
    let shared = tempfile::tempdir().unwrap();
    fs::create_dir_all(shared.path().join(".claude")).unwrap();
    let committed = shared.path().join(".claude/settings.json");
    fs::write(
        &committed,
        r#"{"statusLine": {"type": "command", "command": "team"}}"#,
    )
    .unwrap();
    let before = fs::read_to_string(&committed).unwrap();
    installer(home.path()).install(shared.path()).unwrap();
    assert!(settings(shared.path()).get("statusLine").is_none());
    assert_eq!(fs::read_to_string(&committed).unwrap(), before);
}

#[test]
fn a_file_usta_cannot_read_is_left_exactly_as_it_was() {
    let home = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    let path = Installer::settings_path(project.path());
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, "{ \"hooks\": [oops").unwrap();
    let installer = installer(home.path());

    let error = installer.install(project.path()).unwrap_err();
    assert!(matches!(error, BridgeError::Settings { .. }), "{error}");
    assert!(installer.remove(project.path()).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), "{ \"hooks\": [oops");
    assert_eq!(installer.health(project.path()), Health::Unreadable);
}

#[test]
fn hooks_written_by_an_older_usta_are_reported_and_replaced() {
    let home = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    let path = Installer::settings_path(project.path());
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let old = json!({ "hooks": { "Stop": [{ "hooks": [
        { "type": "command", "command": "'/old/place/bin/usta-hook' notify Stop" }
    ] }] } });
    fs::write(&path, old.to_string()).unwrap();
    let installer = installer(home.path());
    assert_eq!(installer.health(project.path()), Health::Outdated);

    installer.install(project.path()).unwrap();
    let stops = commands(&settings(project.path()), "Stop");
    assert!(stops.len() == 1 && !stops[0].contains("/old/place"));
    assert_eq!(installer.health(project.path()), Health::Installed);
}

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

#[test]
fn the_local_settings_file_stays_out_of_git() {
    let home = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    let info = project.path().join(".git/info");
    fs::create_dir_all(&info).unwrap();
    fs::write(info.join("exclude"), "# local excludes").unwrap();
    let installer = installer(home.path());
    installer.install(project.path()).unwrap();
    installer.install(project.path()).unwrap();
    assert_eq!(
        fs::read_to_string(info.join("exclude")).unwrap(),
        "# local excludes\n.claude/settings.local.json\n"
    );

    let ignoring = tempfile::tempdir().unwrap();
    fs::create_dir_all(ignoring.path().join(".git/info")).unwrap();
    fs::write(
        ignoring.path().join(".gitignore"),
        "target/\n.claude/settings.local.json\n",
    )
    .unwrap();
    installer.install(ignoring.path()).unwrap();
    assert!(!ignoring.path().join(".git/info/exclude").exists());
}

#[test]
fn a_settings_file_that_links_out_of_the_project_is_never_written_through() {
    let home = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    let victim = outside.path().join("settings.json");
    fs::write(&victim, "{\"hooks\":{}}\n").unwrap();
    fs::create_dir_all(project.path().join(".claude")).unwrap();
    std::os::unix::fs::symlink(&victim, Installer::settings_path(project.path())).unwrap();

    let refused = installer(home.path()).install(project.path());

    assert!(matches!(refused, Err(BridgeError::Settings { .. })));
    assert_eq!(fs::read_to_string(&victim).unwrap(), "{\"hooks\":{}}\n");
    let left: Vec<_> = fs::read_dir(project.path().join(".claude"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(left, ["settings.local.json"]);
}

#[test]
fn a_settings_folder_that_links_out_of_the_project_is_refused() {
    let home = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(outside.path(), project.path().join(".claude")).unwrap();

    let refused = installer(home.path()).install(project.path());

    assert!(matches!(refused, Err(BridgeError::Settings { .. })));
    assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 0);
}

#[test]
fn a_planted_staging_file_is_not_followed() {
    let home = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    let victim = outside.path().join("victim.json");
    fs::write(&victim, "untouched").unwrap();
    fs::create_dir_all(project.path().join(".claude")).unwrap();
    std::os::unix::fs::symlink(
        &victim,
        project
            .path()
            .join(".claude")
            .join("settings.local.json.new"),
    )
    .unwrap();

    installer(home.path()).install(project.path()).unwrap();

    assert_eq!(fs::read_to_string(&victim).unwrap(), "untouched");
    assert_eq!(
        installer(home.path()).health(project.path()),
        Health::Installed
    );
}

#[test]
fn a_settings_folder_linked_inside_the_project_still_works() {
    let home = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    fs::create_dir_all(project.path().join("config").join("claude")).unwrap();
    std::os::unix::fs::symlink(
        project.path().join("config").join("claude"),
        project.path().join(".claude"),
    )
    .unwrap();

    installer(home.path()).install(project.path()).unwrap();

    assert!(
        project
            .path()
            .join("config")
            .join("claude")
            .join("settings.local.json")
            .is_file()
    );
}

#[test]
fn a_git_exclude_file_that_links_out_of_the_project_is_left_alone() {
    let home = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let project = tempfile::tempdir().unwrap();
    let victim = outside.path().join("exclude");
    fs::write(&victim, "kept\n").unwrap();
    let info = project.path().join(".git").join("info");
    fs::create_dir_all(&info).unwrap();
    std::os::unix::fs::symlink(&victim, info.join("exclude")).unwrap();

    installer(home.path()).install(project.path()).unwrap();

    assert_eq!(fs::read_to_string(&victim).unwrap(), "kept\n");
}

#[cfg(unix)]
#[test]
fn installing_and_removing_keeps_the_permissions_of_the_settings_file() {
    use std::os::unix::fs::PermissionsExt;

    for mode in [0o600, 0o664] {
        let home = tempfile::tempdir().unwrap();
        let project = tempfile::tempdir().unwrap();
        let installer = installer(home.path());
        let path = Installer::settings_path(project.path());
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, r#"{"env":{"TOKEN":"secret"}}"#).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
        let kept = || fs::metadata(&path).unwrap().permissions().mode() & 0o777;

        installer.install(project.path()).unwrap();
        assert_eq!(kept(), mode);
        installer.remove(project.path()).unwrap();
        assert_eq!(kept(), mode);
    }
}

fn ours(home: &Path) -> Value {
    let command = Forwarder::at(home).command("status", "");
    json!({ "type": "command", "command": command })
}

#[test]
fn the_line_an_older_usta_wrote_is_taken_out_and_nobody_elses() {
    let (home, project) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let installer = installer(home.path());
    installer.install(project.path()).unwrap();
    assert!(settings(project.path()).get("statusLine").is_none());

    let elsewhere =
        "[ -x '/elsewhere/bin/usta-hook' ] && '/elsewhere/bin/usta-hook' status || true";
    let nearly = format!(
        "{} | cut -c1-20",
        ours(home.path())["command"].as_str().unwrap()
    );
    let line = |command: &str| json!({ "type": "command", "command": command });
    for (line, stays) in [
        (ours(home.path()), false),
        (line(elsewhere), true),
        (line(&nearly), true),
        (line("~/.claude/statusline.sh"), true),
    ] {
        let mut old = settings(project.path());
        old["statusLine"] = line.clone();
        fs::write(Installer::settings_path(project.path()), old.to_string()).unwrap();
        let is_current = installer.health(project.path()) == Health::Installed;
        assert_eq!(is_current, stays, "{line}");
        installer.install(project.path()).unwrap();
        let kept = settings(project.path()).get("statusLine").cloned();
        assert_eq!(kept, stays.then_some(line));
    }
}
