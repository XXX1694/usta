use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use super::{Own, a_look_at_the_index, folder_in, stranger_in};

const SAID_ELSEWHERE: [&str; 3] = ["\"usta/", "join(\"usta\")", "= \"usta\""];
const HERE: &str = "own.rs";
const ONLY_TESTS: &str = "tests.rs";

fn sources(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, found);
        } else if path.extension().is_some_and(|ending| ending == "rs") {
            found.push(path);
        }
    }
}

fn a_git_folder() -> (tempfile::TempDir, PathBuf) {
    let room = tempfile::tempdir().unwrap();
    let git_dir = room.path().join("git");
    fs::create_dir_all(folder_in(&git_dir)).unwrap();
    (room, git_dir)
}

#[test]
fn the_folder_of_usta_in_a_git_folder_is_named_in_one_place() {
    let mut files = Vec::new();
    sources(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    assert!(files.len() > 100, "{}", files.len());
    let mut named = Vec::new();
    for file in files {
        let name = file.file_name().unwrap();
        if name == HERE || name == ONLY_TESTS {
            continue;
        }
        let source = fs::read_to_string(&file).unwrap();
        let written = source.split("#[cfg(test)]").next().unwrap();
        let said = SAID_ELSEWHERE
            .iter()
            .filter(|said| written.contains(**said));
        named.extend(said.map(|said| format!("{}: {said}", file.display())));
    }
    assert!(
        named.is_empty(),
        "a name inside .git/usta is written without own.rs, so a leave would not know it: \
         {named:#?}"
    );
}

#[test]
fn every_name_usta_writes_there_is_known_as_its_own() {
    let (_room, git_dir) = a_git_folder();
    for known in Own::ALL {
        let place = known.within(&git_dir);
        match known.is_a_folder() {
            true => fs::create_dir(&place).unwrap(),
            false => fs::write(&place, "").unwrap(),
        }
    }
    let look = a_look_at_the_index(&git_dir, 4120, 7);
    let bridge = Own::BridgeOfTheWayBack.within(&git_dir);
    for index in [&look, &bridge] {
        fs::write(index, "").unwrap();
        fs::write(index.with_extension("index.lock"), "").unwrap();
    }

    assert_eq!(stranger_in(&git_dir).unwrap(), None);
}

#[test]
fn what_usta_never_wrote_there_is_a_stranger() {
    for (name, is_a_folder) in [
        ("photos", true),
        ("notes.txt", false),
        (".DS_Store", false),
        ("looked-.index", false),
        ("looked-12-3.index.orig", false),
        ("back.mark.lock", false),
        ("checkpoints.lock", true),
        ("reverted", false),
    ] {
        let (_room, git_dir) = a_git_folder();
        fs::create_dir(Own::Points.within(&git_dir)).unwrap();
        let place = folder_in(&git_dir).join(name);
        match is_a_folder {
            true => fs::create_dir(&place).unwrap(),
            false => fs::write(&place, "theirs").unwrap(),
        }

        assert_eq!(stranger_in(&git_dir).unwrap(), Some(place), "{name}");
    }
}

#[test]
fn a_link_by_a_name_of_usta_is_a_stranger() {
    let (room, git_dir) = a_git_folder();
    let theirs = room.path().join("theirs");
    fs::create_dir(&theirs).unwrap();
    let link = Own::ThrownAway.within(&git_dir);
    symlink(&theirs, &link).unwrap();

    assert_eq!(stranger_in(&git_dir).unwrap(), Some(link));
}
