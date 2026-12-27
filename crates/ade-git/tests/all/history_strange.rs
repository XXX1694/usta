use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use crate::support::log::read;
use crate::support::{Repo, git, lines, plain_git};
use ade_git::{ChangeKind, FileDiff, GitError, commit_detail, find_commit};

const PRIVET: &[u8] = b"\xcf\xf0\xe8\xe2\xe5\xf2";
const MIR: &[u8] = b"\xec\xe8\xf0";
const ANYA: &[u8] = b"\xc0\xed\xff";

fn commit_in_windows_1251(repo: &Repo) {
    repo.git(&["config", "i18n.commitEncoding", "windows-1251"]);
    repo.write("a.txt", "a\n");
    repo.git(&["add", "-A"]);
    let message = repo.base.join("message");
    fs::write(&message, [PRIVET, b"\n\n", MIR, b"\n"].concat()).unwrap();
    let made = plain_git(
        &repo.root,
        &["commit", "--quiet", "-F", message.to_str().unwrap()],
    )
    .env("GIT_AUTHOR_NAME", OsStr::from_bytes(ANYA))
    .status()
    .unwrap();
    assert!(made.success());
}

#[test]
fn a_commit_in_another_alphabet_reads_as_it_was_written() {
    let repo = Repo::new();
    commit_in_windows_1251(&repo);
    let ours = read(&repo.root);
    let newest = ours.commit(0).unwrap();
    assert_eq!(newest.subject.as_ref(), "Привет");
    assert_eq!(newest.author.as_ref(), "Аня");
    let id = find_commit(&repo.root, "HEAD").unwrap();
    let told = commit_detail(&repo.root, id).unwrap();
    assert_eq!(
        (told.subject.as_str(), told.body.as_str()),
        ("Привет", "мир")
    );
    assert_eq!(told.author, "Аня");
    assert_eq!(ours.commit(1).unwrap().author.as_ref(), "Usta");
}

fn partial_copy_of(repo: &Repo) -> PathBuf {
    repo.git(&["push", "--quiet"]);
    let origin = repo.base.join("origin.git");
    git(&origin, &["config", "uploadpack.allowFilter", "true"]);
    let partial = repo.base.join("partial");
    let from = format!("file://{}", origin.display());
    git(
        &repo.base,
        &[
            "clone",
            "--quiet",
            "--filter=blob:none",
            "--no-checkout",
            &from,
            partial.to_str().unwrap(),
        ],
    );
    partial
}

fn files_of_the_newest(root: &Path) -> Vec<(String, ChangeKind, bool, u32)> {
    let id = find_commit(root, "HEAD").unwrap();
    let told = commit_detail(root, id).unwrap();
    let named = |file: &FileDiff| (file.path.clone(), file.kind, file.not_here, file.added);
    told.files.iter().map(named).collect()
}

#[test]
fn a_file_that_is_not_on_this_mac_is_named_and_the_others_are_shown() {
    let repo = Repo::with_origin();
    repo.write("here.txt", "one\n");
    repo.write("away.txt", "far\n");
    repo.commit_all("two files");
    let partial = partial_copy_of(&repo);
    let here = git(&repo.root, &["rev-parse", "HEAD:here.txt"]);
    git(&partial, &["cat-file", "-p", &here]);
    assert_eq!(
        files_of_the_newest(&partial),
        [
            ("away.txt".to_owned(), ChangeKind::Added, true, 0),
            ("here.txt".to_owned(), ChangeKind::Added, false, 1),
        ]
    );
}

#[test]
fn a_move_is_still_a_move_where_the_moved_text_cannot_be_read() {
    let repo = Repo::with_origin();
    repo.write("still.txt", &lines(40));
    repo.write("edited.txt", &lines(60));
    repo.commit_all("two files");
    repo.git(&["mv", "still.txt", "moved.txt"]);
    repo.git(&["mv", "edited.txt", "rewritten.txt"]);
    repo.write("rewritten.txt", &lines(61));
    repo.commit_all("both move, one changes");
    let partial = partial_copy_of(&repo);
    let found = files_of_the_newest(&partial);
    let kinds: Vec<(&str, ChangeKind)> = found
        .iter()
        .map(|(path, kind, ..)| (path.as_str(), *kind))
        .collect();
    assert_eq!(
        kinds,
        [
            ("edited.txt", ChangeKind::Deleted),
            ("moved.txt", ChangeKind::Renamed),
            ("rewritten.txt", ChangeKind::Added),
        ]
    );
    assert!(found.iter().all(|(_, _, not_here, _)| *not_here));
}

#[test]
fn a_lost_object_of_a_whole_repository_is_a_fault_and_not_a_download() {
    let repo = Repo::new();
    repo.write("kept.txt", "kept\n");
    repo.commit_all("one file");
    let blob = repo.git(&["rev-parse", "HEAD:kept.txt"]);
    let (folder, file) = blob.split_at(2);
    fs::remove_file(repo.path(".git/objects").join(folder).join(file)).unwrap();
    let id = find_commit(&repo.root, "HEAD").unwrap();
    assert!(matches!(
        commit_detail(&repo.root, id),
        Err(GitError::Read(_))
    ));
}
