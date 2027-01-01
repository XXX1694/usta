use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use ade_bridge::{Health, Installer};

use crate::install::installer;
use crate::taken_back::{EXCLUDE, SETTINGS, tree};

const MINE: &str = "{ \"permissions\": {\"allow\": [\"Bash(ls:*)\"]},\n\t\"model\": \"opus\" }";

pub fn room() -> (tempfile::TempDir, PathBuf) {
    let room = tempfile::tempdir().unwrap();
    let at = room.path().canonicalize().unwrap();
    (room, at)
}

pub fn git_in(folder: &Path, args: &[&str]) -> String {
    let done = Command::new("git")
        .args(args)
        .current_dir(folder)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("GIT_CONFIG_COUNT", "2")
        .env("GIT_CONFIG_KEY_0", "maintenance.auto")
        .env("GIT_CONFIG_VALUE_0", "false")
        .env("GIT_CONFIG_KEY_1", "gc.auto")
        .env("GIT_CONFIG_VALUE_1", "0")
        .env("GIT_AUTHOR_NAME", "a person")
        .env("GIT_AUTHOR_EMAIL", "person@example.com")
        .env("GIT_COMMITTER_NAME", "a person")
        .env("GIT_COMMITTER_EMAIL", "person@example.com")
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&done.stderr);
    assert!(done.status.success(), "git {args:?}: {said}");
    String::from_utf8_lossy(&done.stdout).into_owned()
}

pub fn seen_by_git(folder: &Path) -> String {
    let all = ["-c", "core.excludesFile=/dev/null", "status", "--porcelain"];
    git_in(folder, &[&all[..], &["--untracked-files=all"]].concat())
}

pub fn repository(at: &Path) {
    fs::create_dir_all(at).unwrap();
    git_in(at, &["init", "-q", "-b", "main"]);
    fs::write(at.join("a.txt"), "a\n").unwrap();
    git_in(at, &["add", "a.txt"]);
    git_in(at, &["commit", "-q", "-m", "first"]);
}

pub fn copy_of(project: &Path, copy: &Path, branch: &str) {
    let to = copy.display().to_string();
    git_in(project, &["worktree", "add", "-q", "-b", branch, &to]);
}

fn theirs_in(folder: &Path, text: &str) {
    fs::create_dir_all(folder.join(".claude")).unwrap();
    fs::write(folder.join(SETTINGS), text).unwrap();
}

#[test]
fn a_folder_that_only_an_old_note_of_git_calls_a_copy_is_left_alone() {
    let (_room, room) = room();
    let (home, project, place) = (
        room.join("home"),
        room.join("shop"),
        room.join("was-a-copy"),
    );
    repository(&project);
    copy_of(&project, &place, "old");
    fs::remove_dir_all(&place).unwrap();
    repository(&place);
    theirs_in(&place, MINE);
    let installer = installer(&home);
    installer.install(&project).unwrap();
    installer.install(&place).unwrap();
    let of_the_other = tree(&place);

    let steps = installer.would_remove(&project).unwrap();
    assert_eq!(
        steps.not_its_copies(),
        std::slice::from_ref(&place),
        "it is named"
    );
    let told = steps.told();
    let reached = told.iter().find(|step| step.path.starts_with(&place));
    assert_eq!(reached, None, "and no step goes into it");
    steps.are_done().unwrap();

    assert_eq!(tree(&place), of_the_other, "it is another project");
    assert_eq!(installer.health(&place), Health::Installed);
    assert!(!Installer::settings_path(&project).exists());
    installer.remove(&place).unwrap();
    let back = fs::read_to_string(place.join(SETTINGS)).unwrap();
    assert_eq!(back, MINE, "its own leave still knows what stood there");
}

#[test]
fn a_copy_that_git_knows_by_a_path_from_its_own_folder_is_left_too() {
    let (_room, room) = room();
    let (home, project, copy) = (room.join("home"), room.join("shop"), room.join("near"));
    repository(&project);
    copy_of(&project, &copy, "near");
    let note = project.join(".git/worktrees/near/gitdir");
    fs::write(&note, "../../../../near/.git\n").unwrap();
    fs::write(copy.join(".git"), "gitdir: ../shop/.git/worktrees/near\n").unwrap();
    assert_eq!(seen_by_git(&copy), "", "git follows both");
    let (before, of_the_copy) = (tree(&project), tree(&copy));
    let installer = installer(&home);
    installer.install(&project).unwrap();
    installer.install(&copy).unwrap();

    installer.remove(&project).unwrap();

    assert_eq!(tree(&copy), of_the_copy, "the copy is as it was");
    assert_eq!(tree(&project), before, "and so is the project");
}

#[test]
fn a_file_of_usta_that_comes_back_into_a_copy_brings_its_line_in_git() {
    let (_room, room) = room();
    let (home, project, copy) = (room.join("home"), room.join("shop"), room.join("slot-1"));
    repository(&project);
    copy_of(&project, &copy, "slot");
    let (before, of_the_copy) = (tree(&project), tree(&copy));
    let installer = installer(&home);
    installer.install(&project).unwrap();
    installer.install(&copy).unwrap();
    installer.remove(&project).unwrap();
    assert_eq!(tree(&project), before);

    assert_eq!(installer.mends(&copy).unwrap(), Health::Installed);

    assert_eq!(seen_by_git(&copy), "", "git does not see the file of Usta");
    assert!(installer.would_take_something(&project));
    installer.remove(&project).unwrap();
    assert_eq!(tree(&copy), of_the_copy, "the copy is as it was");
    assert_eq!(tree(&project), before, "and the line went with the file");
}

#[test]
fn a_copy_that_usta_enters_alone_hides_its_file_and_takes_the_line_when_it_leaves() {
    let (_room, room) = room();
    let (home, project, copy) = (room.join("home"), room.join("shop"), room.join("alone"));
    repository(&project);
    copy_of(&project, &copy, "alone");
    let (before, of_the_copy) = (tree(&project), tree(&copy));
    let installer = installer(&home);

    installer.install(&copy).unwrap();
    assert_eq!(seen_by_git(&copy), "");
    let line = fs::read_to_string(project.join(EXCLUDE)).unwrap();
    assert!(line.ends_with(".claude/settings.local.json\n"), "{line:?}");

    installer.remove(&copy).unwrap();
    assert_eq!(tree(&copy), of_the_copy);
    assert_eq!(tree(&project), before, "the main folder is as it was");
}

#[test]
fn a_project_and_its_copy_that_is_a_project_too_leave_at_once() {
    let (_room, room) = room();
    let (home, project, copy) = (room.join("home"), room.join("shop"), room.join("copy"));
    repository(&project);
    copy_of(&project, &copy, "one");
    let (before, of_the_copy) = (tree(&project), tree(&copy));
    let installer = installer(&home);
    for round in 0..60 {
        installer.install(&project).unwrap();
        installer.install(&copy).unwrap();
        let gate = std::sync::Barrier::new(2);
        let (of_the_project, of_its_copy) = std::thread::scope(|both| {
            let first = both.spawn(|| {
                gate.wait();
                installer.remove(&project)
            });
            let second = both.spawn(|| {
                gate.wait();
                installer.remove(&copy)
            });
            (first.join().unwrap(), second.join().unwrap())
        });
        of_the_project.unwrap_or_else(|error| panic!("round {round}, the project: {error}"));
        of_its_copy.unwrap_or_else(|error| panic!("round {round}, the copy: {error}"));
        assert_eq!(tree(&project), before, "round {round}");
        assert_eq!(tree(&copy), of_the_copy, "round {round}");
    }
}

#[test]
fn a_leave_that_failed_while_the_line_stays_for_a_copy_still_gives_the_file_back() {
    for theirs in [MINE, "{}"] {
        let (_room, room) = room();
        let (home, project, copy) = (room.join("home"), room.join("shop"), room.join("copy"));
        repository(&project);
        copy_of(&project, &copy, "one");
        theirs_in(&project, theirs);
        theirs_in(&copy, theirs);
        let installer = installer(&home);
        let before = tree(&project);
        installer.install(&project).unwrap();
        installer.install(&copy).unwrap();
        let folder = project.join(".claude");

        fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();
        let failed = installer.remove(&project);
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(failed.is_err(), "{theirs:?}");

        installer.remove(&project).unwrap();
        assert_eq!(
            tree(&project).get(SETTINGS),
            before.get(SETTINGS),
            "{theirs:?}"
        );
    }
}

#[test]
fn a_copy_that_is_a_project_of_its_own_is_left_to_its_own_leave() {
    let (_room, room) = room();
    let (home, project, copy) = (room.join("home"), room.join("shop"), room.join("copy"));
    repository(&project);
    copy_of(&project, &copy, "one");
    let (before, of_the_copy) = (tree(&project), tree(&copy));
    let installer = installer(&home);
    installer.install(&project).unwrap();
    installer.install(&copy).unwrap();
    let with_usta = tree(&copy);

    let steps = installer
        .would_remove_but(&project, std::slice::from_ref(&copy))
        .unwrap();
    assert_eq!(
        steps.copies().count(),
        0,
        "the copy is no part of this leave"
    );
    assert!(steps.keeps_its_own_line_in_git(), "said before the leave");
    steps.are_done().unwrap();
    assert_eq!(tree(&copy), with_usta, "Usta still stands in the copy");
    assert_eq!(seen_by_git(&copy), "", "and git does not see its file");
    assert!(!Installer::settings_path(&project).exists());

    installer.remove(&copy).unwrap();
    assert_eq!(tree(&copy), of_the_copy);
    assert_eq!(
        tree(&project),
        before,
        "the last one to leave takes the line"
    );
}

#[test]
fn a_copy_that_cannot_be_left_does_not_keep_usta_in_the_project() {
    let (_room, room) = room();
    let (home, project) = (room.join("home"), room.join("shop"));
    let (closed, open) = (room.join("a-closed"), room.join("b-open"));
    repository(&project);
    copy_of(&project, &closed, "a");
    copy_of(&project, &open, "b");
    let (before, of_the_open) = (tree(&project), tree(&open));
    let installer = installer(&home);
    for folder in [&project, &closed, &open] {
        installer.install(folder).unwrap();
    }
    fs::write(closed.join(".claude/mine.md"), "mine\n").unwrap();
    let of_the_closed = tree(&closed);
    let folder = closed.join(".claude");

    fs::set_permissions(&folder, fs::Permissions::from_mode(0o555)).unwrap();
    let failed = installer.remove(&project);
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();

    let said = failed.unwrap_err().to_string();
    assert!(
        said.contains("a-closed/.claude/settings.local.json"),
        "{said}"
    );
    assert!(
        !Installer::settings_path(&project).exists(),
        "the project is left"
    );
    assert_eq!(tree(&open), of_the_open, "and so is the other copy");
    assert_eq!(tree(&closed), of_the_closed, "the closed one is untouched");
    let seen = seen_by_git(&closed);
    assert!(
        !seen.contains("settings.local.json"),
        "still hidden from git: {seen}"
    );

    installer.remove(&project).unwrap();
    assert_eq!(tree(&project), before, "the next press takes the rest");
    let left: Vec<String> = tree(&closed).into_keys().collect();
    assert_eq!(left, [".claude", ".claude/mine.md", ".git", "a.txt"]);
}

#[test]
fn the_line_stays_while_the_file_of_a_copy_cannot_be_read() {
    let (_room, room) = room();
    let (home, project, copy) = (room.join("home"), room.join("shop"), room.join("copy"));
    repository(&project);
    copy_of(&project, &copy, "one");
    let before = tree(&project);
    let installer = installer(&home);
    installer.install(&project).unwrap();
    installer.install(&copy).unwrap();
    let in_the_copy = Installer::settings_path(&copy);

    fs::set_permissions(&in_the_copy, fs::Permissions::from_mode(0o000)).unwrap();
    let steps = installer.would_remove(&project).unwrap();
    assert!(steps.keeps_its_own_line_in_git(), "said before the leave");
    assert_eq!(
        steps.unread_copies(),
        std::slice::from_ref(&copy),
        "named before the leave"
    );
    steps.are_done().unwrap();
    fs::set_permissions(&in_the_copy, fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(seen_by_git(&copy), "", "the file is still hidden from git");

    installer.remove(&project).unwrap();
    assert!(!in_the_copy.exists());
    assert_eq!(tree(&project), before);
}

#[test]
fn the_copies_are_left_first_and_the_line_goes_last() {
    let (_room, room) = room();
    let (home, project, copy) = (room.join("home"), room.join("shop"), room.join("copy"));
    repository(&project);
    copy_of(&project, &copy, "one");
    let installer = installer(&home);
    installer.install(&project).unwrap();
    installer.install(&copy).unwrap();

    let steps = installer.would_remove(&project).unwrap();
    let told: Vec<PathBuf> = steps.told().into_iter().map(|step| step.path).collect();
    let at = |path: PathBuf| told.iter().position(|told| *told == path).unwrap();
    let of_the_copy = at(Installer::settings_path(&copy));
    let of_the_project = at(Installer::settings_path(&project));
    assert!(of_the_copy < of_the_project, "{told:?}");
    assert_eq!(told.last(), Some(&project.join(EXCLUDE)), "{told:?}");
}

#[test]
fn a_leave_holds_the_git_folder_of_the_repository_while_another_one_comes() {
    let (_room, room) = room();
    let (home, project, copy) = (room.join("home"), room.join("shop"), room.join("copy"));
    repository(&project);
    copy_of(&project, &copy, "one");
    let (before, of_the_copy) = (tree(&project), tree(&copy));
    let installer = installer(&home);
    installer.install(&project).unwrap();
    let ours = fs::read_to_string(Installer::settings_path(&project)).unwrap();
    let read_slowly = Installer::settings_path(&copy);
    fs::create_dir(copy.join(".claude")).unwrap();
    let made = Command::new("mkfifo").arg(&read_slowly).status().unwrap();
    assert!(made.success());

    let met = std::thread::scope(|both| {
        let of_the_project = both.spawn(|| installer.remove(&project));
        let mut read_by_the_leave = OpenOptions::new().write(true).open(&read_slowly).unwrap();
        let door = File::open(project.join(".git")).unwrap();
        let met = door.try_lock();
        let waits = matches!(met, Err(TryLockError::WouldBlock));
        let of_the_copy = waits.then(|| both.spawn(|| installer.remove(&copy)));
        read_by_the_leave.write_all(ours.as_bytes()).unwrap();
        drop(read_by_the_leave);
        of_the_project.join().unwrap().unwrap();
        let left = of_the_copy.map(|leave| leave.join().unwrap());
        left.transpose().unwrap();
        met
    });

    let waits = matches!(met, Err(TryLockError::WouldBlock));
    assert!(
        waits,
        "whoever comes while a leave looks and works waits: {met:?}"
    );
    assert_eq!(tree(&project), before);
    let left: Vec<String> = tree(&copy).into_keys().collect();
    let was: Vec<String> = of_the_copy
        .into_keys()
        .chain([
            ".claude".to_owned(),
            ".claude/settings.local.json".to_owned(),
        ])
        .collect();
    assert_eq!(
        left.len(),
        was.len(),
        "the unread empty settings stay without a record: {left:?}"
    );
}
