use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use ade_project::{Ground, has_its_own_status_line, look, settings_file};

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

fn tell(folder: &std::path::Path, file: &str, command: &str) {
    let file = folder.join(".claude").join(file);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    let told = serde_json::json!({ "statusLine": { "command": command } });
    fs::write(file, told.to_string()).unwrap();
}

#[test]
fn a_status_line_of_the_person_is_told_apart_from_ours() {
    for (file, command, theirs) in [
        ("settings.local.json", "my-line", true),
        ("settings.json", "the-line-of-the-team", true),
        ("settings.local.json", "/data/bin/usta-hook status", false),
    ] {
        let folder = tempfile::tempdir().unwrap();
        assert!(!has_its_own_status_line(folder.path(), "usta-hook"));
        tell(folder.path(), file, command);
        let found = has_its_own_status_line(folder.path(), "usta-hook");
        assert_eq!(found, theirs, "{file}: {command}");
    }
}

#[test]
fn a_line_kept_in_the_main_checkout_counts_for_its_worktrees_and_folders() {
    let place = tempfile::tempdir().unwrap();
    let (main, aside) = (place.path().join("shop"), place.path().join("aside"));
    let inside = main.join("apps/site");
    let kept = main.join(".git/worktrees/aside");
    for folder in [&kept, &aside, &inside] {
        fs::create_dir_all(folder).unwrap();
    }
    fs::write(aside.join(".git"), format!("gitdir: {}\n", kept.display())).unwrap();
    let theirs = || [&aside, &inside].map(|folder| has_its_own_status_line(folder, "usta-hook"));
    assert_eq!(
        theirs(),
        [false, false],
        "nothing stands in the main checkout"
    );
    tell(&main, "settings.local.json", "my-line");
    assert_eq!(theirs(), [true, true]);
    tell(
        &main,
        "settings.local.json",
        "/another/bin/usta-hook status",
    );
    assert_eq!(theirs(), [false, false]);
}

#[test]
fn settings_that_lead_out_of_the_project_are_named() {
    let (folder, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    std::os::unix::fs::symlink(other.path(), folder.path().join(".claude")).unwrap();
    assert_eq!(look(folder.path()), Some(Ground::LinkedAway));
}

#[test]
fn a_settings_file_that_may_only_be_read_is_left_alone_and_keeps_nobody_deaf() {
    let folder = tempfile::tempdir().unwrap();
    let file = settings_file(folder.path());
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "{}").unwrap();
    assert_eq!(look(folder.path()), None);
    allow(&file, 0o444);
    let found = look(folder.path()).unwrap();
    assert_eq!(found, Ground::LockedSettings);
    assert!(found.leaves_the_settings_alone() && !found.keeps_usta_deaf());
    allow(&file, 0o644);
    fs::write(&file, "{ oops").unwrap();
    allow(&file, 0o444);
    let found = look(folder.path());
    assert!(matches!(found, Some(Ground::BrokenSettings { .. })));
}

#[test]
fn a_settings_file_that_is_a_link_is_named_wherever_it_leads() {
    let (folder, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let root = folder.path();
    fs::create_dir_all(root.join(".claude")).unwrap();
    fs::write(root.join("local.json"), "{}").unwrap();
    fs::write(other.path().join("local.json"), "{}").unwrap();
    let file = settings_file(root);
    let outside = other.path().join("local.json");
    for leads_to in [
        Path::new("../local.json"),
        Path::new("../nowhere"),
        &outside,
    ] {
        std::os::unix::fs::symlink(leads_to, &file).unwrap();
        let found = look(root);
        assert_eq!(found, Some(Ground::LinkedSettings), "{leads_to:?}");
        assert!(found.is_some_and(|ground| !ground.keeps_usta_deaf()));
        fs::remove_file(&file).unwrap();
    }
    std::os::unix::fs::symlink(&outside, &file).unwrap();
    fs::write(&outside, "{\n \"hooks\": 1 }").unwrap();
    assert!(
        matches!(look(root), Some(Ground::BrokenSettings { line: 2, .. })),
        "a mistake behind the link is told, not the link"
    );
    fs::remove_file(&file).unwrap();
    fs::write(&file, "{}").unwrap();
    assert_eq!(look(root), None);
}
