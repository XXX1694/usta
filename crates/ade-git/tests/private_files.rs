#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs;

use ade_git::{GitError, Snag, bring_in, bring_in_a_stranger, snag};
use support::{Repo, git, write};

fn a_colleague_pushes(repo: &Repo, files: &[&str]) {
    let other = repo.base.join("colleague");
    let origin = repo.base.join("origin.git");
    let (origin, place) = (origin.to_str().unwrap(), other.to_str().unwrap());
    git(&repo.base, &["clone", "--quiet", origin, place]);
    for file in files {
        write(&other, file, b"theirs\n");
    }
    git(&other, &["add", "-A", "-f"]);
    git(&other, &["commit", "--quiet", "-m", "from a colleague"]);
    git(&other, &["push", "--quiet", "origin", "main"]);
}

fn hides(repo: &Repo, patterns: &str) {
    let exclude = repo.path(".git/info/exclude");
    fs::create_dir_all(exclude.parent().unwrap()).unwrap();
    fs::write(exclude, patterns).unwrap();
}

#[test]
fn a_file_kept_to_oneself_is_not_overwritten() {
    for (private, theirs) in [
        (".env.development", ".env.development"),
        ("cache", "cache/list.txt"),
        ("local/notes.txt", "local"),
    ] {
        for commits_too in [false, true] {
            let repo = Repo::with_origin();
            a_colleague_pushes(&repo, &[theirs]);
            hides(&repo, ".env.*\ncache\nlocal\n");
            repo.write(private, "my own key\n");
            if commits_too {
                repo.write("mine.txt", "mine\n");
                repo.commit_all("mine");
            }
            let head = repo.git(&["rev-parse", "HEAD"]);

            let refused = bring_in(&repo.root).unwrap_err();

            assert_eq!(repo.read(private), "my own key\n", "{private}");
            assert_eq!(repo.git(&["rev-parse", "HEAD"]), head);
            assert_eq!(snag(&refused, &repo.root), Snag::PrivateInTheWay);
            let GitError::InTheWay(files) = &refused else {
                panic!("{refused:?}");
            };
            assert_eq!(files, &[private.to_owned()]);

            fs::rename(repo.path(private), repo.base.join("kept")).unwrap();
            bring_in(&repo.root).unwrap();
            assert_eq!(repo.read(theirs), "theirs\n");
        }
    }
}

#[test]
fn other_hidden_files_are_in_nobodys_way() {
    let repo = Repo::with_origin();
    a_colleague_pushes(&repo, &["src/new.txt"]);
    hides(&repo, ".env.*\nbuild/\n");
    repo.write(".env.local", "my own key\n");
    repo.write("build/out.bin", "built\n");
    repo.write("src/.env.local", "another\n");
    bring_in(&repo.root).unwrap();
    assert_eq!(repo.read("src/new.txt"), "theirs\n");
    assert_eq!(repo.read(".env.local"), "my own key\n");
}

#[test]
fn a_new_name_in_other_letters_is_no_private_file() {
    let repo = Repo::with_origin();
    let other = repo.base.join("colleague");
    a_colleague_pushes(&repo, &["other.txt"]);
    git(&other, &["mv", "README.md", "Readme.md"]);
    git(&other, &["commit", "--quiet", "-m", "other letters"]);
    git(&other, &["push", "--quiet", "origin", "main"]);
    bring_in(&repo.root).unwrap();
    assert!(repo.git(&["ls-files"]).contains("Readme.md"));
}

#[test]
fn a_stranger_does_not_overwrite_it_either() {
    let repo = Repo::empty();
    repo.write("app.js", "app\n");
    repo.commit_all("mine");
    let origin = repo.base.join("origin.git");
    let address = origin.to_str().unwrap();
    git(&repo.base, &["init", "--quiet", "--bare", address]);
    let web = repo.base.join("web");
    git(
        &repo.base,
        &["clone", "--quiet", address, web.to_str().unwrap()],
    );
    write(&web, "LICENSE", b"MIT\n");
    git(&web, &["add", "-A"]);
    git(&web, &["commit", "--quiet", "-m", "Initial commit"]);
    git(&web, &["push", "--quiet", "origin", "HEAD:main"]);
    repo.git(&["remote", "add", "origin", address]);
    hides(&repo, "LICENSE\n");
    repo.write("LICENSE", "my own draft\n");
    assert!(bring_in_a_stranger(&repo.root).is_err());
    assert_eq!(repo.read("LICENSE"), "my own draft\n");
}

#[test]
fn a_private_file_in_other_letters_is_the_same_file() {
    for (private, theirs) in [
        (".env.local", ".ENV.local"),
        ("Config/keys.env.txt", "config/KEYS.env.txt"),
    ] {
        let repo = Repo::with_origin();
        let probe = repo.base.join("Probe");
        fs::write(&probe, "").unwrap();
        if !repo.base.join("probe").exists() {
            return;
        }
        a_colleague_pushes(&repo, &[theirs]);
        hides(&repo, ".env.*\nConfig/\n");
        repo.write(private, "my own key\n");
        let refused = bring_in(&repo.root).unwrap_err();
        assert_eq!(repo.read(private), "my own key\n");
        let GitError::InTheWay(files) = &refused else {
            panic!("{refused:?}");
        };
        assert_eq!(files, &[private.to_owned()]);
    }
}
