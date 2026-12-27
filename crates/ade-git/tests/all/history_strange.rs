use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;

use crate::support::log::read;
use crate::support::{Repo, plain_git};
use ade_git::{commit_detail, find_commit};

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
