#![allow(clippy::unwrap_used)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use ade_project::{Ground, has_our_status_line, look, settings_file};

fn allow(folder: &Path, mode: u32) {
    fs::set_permissions(folder, fs::Permissions::from_mode(mode)).unwrap();
}

#[test]
fn a_healthy_folder_has_nothing_to_say() {
    let folder = tempfile::tempdir().unwrap();
    assert_eq!(look(folder.path()), None);
}

#[test]
fn a_folder_that_was_moved_is_gone_until_it_is_back() {
    let work = tempfile::tempdir().unwrap();
    let (here, there) = (
        work.path().join("мой проект"),
        work.path().join("elsewhere"),
    );
    fs::create_dir(&here).unwrap();
    fs::rename(&here, &there).unwrap();
    assert_eq!(look(&here), Some(Ground::Gone));
    fs::rename(&there, &here).unwrap();
    assert_eq!(look(&here), None);
    fs::write(work.path().join("file"), "").unwrap();
    assert_eq!(look(&work.path().join("file")), Some(Ground::Gone));
}

#[test]
fn a_folder_nobody_can_write_in_is_read_only() {
    let folder = tempfile::tempdir().unwrap();
    allow(folder.path(), 0o555);
    assert_eq!(look(folder.path()), Some(Ground::ReadOnly));
    allow(folder.path(), 0o755);
    let kept_in = folder.path().join(".claude");
    fs::create_dir(&kept_in).unwrap();
    allow(&kept_in, 0o555);
    assert_eq!(look(folder.path()), Some(Ground::ReadOnly));
    allow(&kept_in, 0o755);
    assert_eq!(look(folder.path()), None);
}

#[test]
fn a_folder_nobody_can_open_is_closed() {
    let folder = tempfile::tempdir().unwrap();
    allow(folder.path(), 0o000);
    let found = look(folder.path());
    allow(folder.path(), 0o755);
    assert_eq!(found, Some(Ground::Closed));
}

#[test]
fn broken_settings_name_their_line() {
    let folder = tempfile::tempdir().unwrap();
    let file = settings_file(folder.path());
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "{\n  \"hooks\": [ oops\n").unwrap();
    let Some(Ground::BrokenSettings { line, said }) = look(folder.path()) else {
        panic!("the settings are broken");
    };
    assert_eq!(line, 2);
    assert!(said.contains("line 2"), "{said}");
    fs::write(&file, "{ \"model\": \"opus\" }").unwrap();
    assert_eq!(look(folder.path()), None);
}

#[test]
fn a_status_line_of_the_person_is_told_apart_from_ours() {
    let folder = tempfile::tempdir().unwrap();
    let file = settings_file(folder.path());
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    for (text, ours) in [
        ("{}", false),
        (r#"{"statusLine":{"command":"my-line"}}"#, false),
        (
            r#"{"statusLine":{"command":"/data/bin/usta-hook status"}}"#,
            true,
        ),
    ] {
        fs::write(&file, text).unwrap();
        assert_eq!(
            has_our_status_line(folder.path(), "usta-hook"),
            ours,
            "{text}"
        );
    }
}

#[test]
fn a_line_kept_in_the_main_checkout_counts_for_its_worktrees_and_folders() {
    let place = tempfile::tempdir().unwrap();
    let (main, aside) = (place.path().join("shop"), place.path().join("aside"));
    let inside = main.join("apps/site");
    let kept = main.join(".git/worktrees/aside");
    fs::create_dir_all(&kept).unwrap();
    let tell = |folder: &std::path::Path, command: &str| {
        let file = settings_file(folder);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        let told = format!(r#"{{"statusLine":{{"command":"{command}"}}}}"#);
        fs::write(file, told).unwrap();
    };
    for folder in [&aside, &inside] {
        tell(folder, "/data/bin/usta-hook status");
    }
    fs::write(aside.join(".git"), format!("gitdir: {}\n", kept.display())).unwrap();
    let ours = || [&aside, &inside].map(|folder| has_our_status_line(folder, "usta-hook"));
    assert_eq!(ours(), [true, true], "nothing stands in the main checkout");
    tell(&main, "my-line");
    assert_eq!(ours(), [false, false]);
    tell(&main, "/another/bin/usta-hook status");
    assert_eq!(ours(), [true, true]);
}

#[test]
fn settings_that_lead_out_of_the_project_are_named() {
    let (folder, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    std::os::unix::fs::symlink(other.path(), folder.path().join(".claude")).unwrap();
    assert_eq!(look(folder.path()), Some(Ground::LinkedAway));
}
