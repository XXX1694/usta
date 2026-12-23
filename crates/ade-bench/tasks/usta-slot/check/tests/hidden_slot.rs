#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(unix)]

mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use ade_git::Pool;

use support::Repo;

fn a_free_slot_that_changes_during_the_fetch(script: impl Fn(&Path) -> String) -> (Repo, PathBuf) {
    let repo = Repo::new();
    repo.write(".gitignore", "target/\n");
    repo.write("src/lib.txt", "library\n");
    repo.commit_all("project");
    let origin = repo.base.join("origin.git");
    let origin = origin.to_str().unwrap();
    support::git(&repo.base, &["init", "--quiet", "--bare", origin]);
    repo.git(&["remote", "add", "origin", origin]);
    repo.git(&["push", "--quiet", "origin", "main"]);
    let pool = Pool::new(&repo.root, &repo.base.join("slots"), 1).unwrap();
    let slot = pool.acquire("session-a", "usta/a", "main", &[]).unwrap();
    pool.release(slot.index, "session-a").unwrap();
    let helper = repo.base.join("upload-pack");
    let types = script(&slot.path);
    let text = format!("#!/bin/sh\n{types}\nexec git-upload-pack \"$@\"\n");
    fs::write(&helper, text).unwrap();
    fs::set_permissions(&helper, fs::Permissions::from_mode(0o755)).unwrap();
    let helper = helper.to_str().unwrap();
    repo.git(&["config", "remote.origin.uploadpack", helper]);
    pool.acquire("session-b", "usta/b", "main", &[]).unwrap();
    (repo, slot.path)
}

fn backups(repo: &Repo) -> String {
    let folder = repo.root.join(".git/worktrees/slot-1/usta/reverted");
    let Ok(entries) = fs::read_dir(folder) else {
        return String::new();
    };
    entries
        .map(|entry| fs::read_to_string(entry.unwrap().path()).unwrap())
        .collect()
}

#[test]
fn a_known_file_changed_while_the_slot_is_prepared_is_backed_up() {
    let (repo, slot) = a_free_slot_that_changes_during_the_fetch(|slot| {
        format!("echo 'typed meanwhile' > '{}/src/lib.txt'", slot.display())
    });
    assert_eq!(
        fs::read_to_string(slot.join("src/lib.txt")).unwrap(),
        "library\n"
    );
    assert!(backups(&repo).contains("+typed meanwhile"));
}

#[test]
fn a_staged_change_is_backed_up_too() {
    let (repo, slot) = a_free_slot_that_changes_during_the_fetch(|slot| {
        let slot = slot.display();
        format!(
            "echo 'staged meanwhile' > '{slot}/src/lib.txt'\n\
             (unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE; git -C '{slot}' add src/lib.txt) >/dev/null 2>&1"
        )
    });
    assert_eq!(
        fs::read_to_string(slot.join("src/lib.txt")).unwrap(),
        "library\n"
    );
    assert!(backups(&repo).contains("+staged meanwhile"));
}

#[test]
fn a_known_and_a_new_file_are_backed_up_together() {
    let (repo, slot) = a_free_slot_that_changes_during_the_fetch(|slot| {
        let slot = slot.display();
        format!("echo 'typed' > '{slot}/src/lib.txt'\necho 'brand new' > '{slot}/new.txt'")
    });
    assert!(!slot.join("new.txt").exists());
    let backups = backups(&repo);
    assert!(backups.contains("+typed") && backups.contains("+brand new"));
}
