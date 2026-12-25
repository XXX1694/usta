#![allow(clippy::unwrap_used, clippy::expect_used)]
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::thread;

use ade_project::safe::{replace, replace_as};

fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

fn settings(folder: &Path, mode: u32) -> PathBuf {
    let file = folder.join("settings.local.json");
    fs::write(&file, "{\"env\":{\"TOKEN\":\"old\"}}").unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(mode)).unwrap();
    file
}

fn keeps(wanted: u32) {
    let folder = tempfile::tempdir().unwrap();
    let file = settings(folder.path(), wanted);
    replace(&file, "new").unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "new");
    assert_eq!(mode(&file), wanted, "{:o}", mode(&file));
}

#[test]
fn a_file_only_its_owner_reads_stays_so() {
    keeps(0o600);
}

#[test]
fn a_file_a_group_writes_stays_so_whatever_is_usual_for_new_files() {
    keeps(0o664);
}

#[test]
fn a_script_can_still_be_started() {
    keeps(0o755);
}

#[test]
fn a_file_that_was_read_only_stays_so() {
    keeps(0o400);
}

#[test]
fn permissions_the_caller_names_win() {
    let folder = tempfile::tempdir().unwrap();
    let file = settings(folder.path(), 0o644);
    replace_as(&file, b"new", Some(0o600)).unwrap();
    assert_eq!(mode(&file), 0o600);
}

#[test]
fn a_new_file_is_like_any_new_file() {
    let folder = tempfile::tempdir().unwrap();
    let usual = folder.path().join("usual");
    fs::write(&usual, "x").unwrap();
    let file = folder.path().join("fresh.json");
    replace(&file, "new").unwrap();
    assert_eq!(mode(&file), mode(&usual));
}

#[test]
fn the_new_text_is_never_open_to_more_people_than_the_old_one() {
    let folder = tempfile::tempdir().unwrap();
    let file = settings(folder.path(), 0o600);
    let text = "secret ".repeat(6_000_000);
    let done = Arc::new(AtomicBool::new(false));
    let open = Arc::new(AtomicU32::new(0));
    let watcher = thread::spawn({
        let (folder, done, open) = (folder.path().to_path_buf(), done.clone(), open.clone());
        move || {
            while !done.load(Ordering::Relaxed) {
                for entry in fs::read_dir(&folder).unwrap().flatten() {
                    let Ok(found) = entry.metadata() else {
                        continue;
                    };
                    let others = found.permissions().mode() & 0o077;
                    if found.len() > 0 && others != 0 {
                        open.fetch_or(others, Ordering::Relaxed);
                    }
                }
            }
        }
    });
    for _ in 0..5 {
        replace(&file, &text).unwrap();
    }
    done.store(true, Ordering::Relaxed);
    watcher.join().unwrap();
    assert_eq!(open.load(Ordering::Relaxed), 0, "the copy was open");
}

#[test]
fn when_it_does_not_work_out_no_copy_is_left_behind() {
    let folder = tempfile::tempdir().unwrap();
    let place = folder.path().join("settings.local.json");
    fs::create_dir_all(place.join("inside")).unwrap();
    assert!(replace(&place, "new").is_err());
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
    assert!(place.join("inside").is_dir());
}
