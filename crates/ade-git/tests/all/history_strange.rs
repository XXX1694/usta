use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;

use crate::support::log::read;
use crate::support::{Repo, git, plain_git};
use ade_git::{ChangeKind, commit_detail, find_commit};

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

#[test]
fn a_file_that_is_not_on_this_mac_is_named_and_the_others_are_shown() {
    let repo = Repo::with_origin();
    repo.write("here.txt", "one\n");
    repo.write("away.txt", "far\n");
    repo.commit_all("two files");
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
    let here = git(&repo.root, &["rev-parse", "HEAD:here.txt"]);
    git(&partial, &["cat-file", "-p", &here]);
    let id = find_commit(&partial, "HEAD").unwrap();
    let told = commit_detail(&partial, id).unwrap();
    let files: Vec<(&str, ChangeKind, bool, u32)> = told
        .files
        .iter()
        .map(|file| (file.path.as_str(), file.kind, file.not_here, file.added))
        .collect();
    assert_eq!(
        files,
        [
            ("away.txt", ChangeKind::Added, true, 0),
            ("here.txt", ChangeKind::Added, false, 1),
        ]
    );
}
