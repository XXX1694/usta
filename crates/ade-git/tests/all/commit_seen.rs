use std::fs;
use std::time::{Duration, SystemTime};

use crate::support::Repo;
use ade_git::{
    Committed, FileDiff, FileStatus, GitError, Seen, Snag, changes, commit_seen, snag, snapshot,
    stage,
};

struct Look {
    files: Vec<FileDiff>,
    statuses: Vec<FileStatus>,
}

fn look(repo: &Repo) -> Look {
    Look {
        files: changes(&repo.root).unwrap(),
        statuses: snapshot(&repo.root).unwrap().files,
    }
}

fn commits(repo: &Repo, look: &Look) -> Result<Committed, GitError> {
    let seen = Seen {
        files: &look.files,
        statuses: &look.statuses,
    };
    commit_seen(&repo.root, "As seen", seen)
}

fn made(repo: &Repo) -> Vec<String> {
    let names = ["show", "--format=", "--name-status", "--no-renames", "HEAD"];
    repo.git(&names).lines().map(str::to_owned).collect()
}

fn staged(repo: &Repo) -> String {
    repo.git(&["diff", "--cached", "--name-only"])
}

fn changed_meanwhile(repo: &Repo, refused: Result<Committed, GitError>) -> Vec<String> {
    let refused = refused.unwrap_err();
    assert_eq!(snag(&refused, &repo.root), Snag::Changed);
    let GitError::ChangedMeanwhile(files) = refused else {
        panic!("{refused:?}");
    };
    files
}

#[test]
fn what_came_or_changed_after_the_look_stays_out() {
    let repo = Repo::new();
    repo.write("cart.js", "one\n");
    repo.write("gone.js", "one\n");
    repo.commit_all("files");
    repo.write("cart.js", "two\n");
    repo.write("a [1]/новый.js", "new\n");
    repo.write("half.js", "half\n");
    fs::remove_file(repo.path("gone.js")).unwrap();
    let look = look(&repo);
    repo.write(".env", "KEY=mine\n");
    repo.write("half.js", "half and a bit\n");

    let done = commits(&repo, &look).unwrap();

    assert_eq!(done.commit, repo.git(&["rev-parse", "--short=7", "HEAD"]));
    assert_eq!(done.left_out, [".env", "half.js"]);
    let names = repo.git(&[
        "-c",
        "core.quotePath=false",
        "show",
        "--format=",
        "--name-status",
        "HEAD",
    ]);
    assert_eq!(names, "A\ta [1]/новый.js\nM\tcart.js\nD\tgone.js");
    assert_eq!(staged(&repo), "");
    assert_eq!(repo.read("half.js"), "half and a bit\n");
}

#[test]
fn nothing_is_touched_when_all_of_it_changed() {
    let repo = Repo::new();
    repo.write("cart.js", "one\n");
    let look = look(&repo);
    repo.write("cart.js", "two\n");
    let before = repo.git(&["rev-parse", "HEAD"]);

    assert_eq!(changed_meanwhile(&repo, commits(&repo, &look)), ["cart.js"]);

    assert_eq!(repo.git(&["rev-parse", "HEAD"]), before);
    assert_eq!(staged(&repo), "");
}

#[test]
fn a_picture_that_changed_stays_out_too() {
    let repo = Repo::new();
    fs::write(repo.path("logo.png"), [0, 1, 2, 3]).unwrap();
    let look = look(&repo);
    fs::write(repo.path("logo.png"), [0, 1, 2, 4]).unwrap();

    assert_eq!(
        changed_meanwhile(&repo, commits(&repo, &look)),
        ["logo.png"]
    );
}

#[test]
fn what_somebody_staged_after_the_look_is_shown_first() {
    let repo = Repo::new();
    repo.write("cart.js", "one\n");
    repo.write("tax.js", "one\n");
    stage(&repo.root, "cart.js").unwrap();
    let seen = look(&repo);
    repo.write("other.js", "of another agent\n");
    stage(&repo.root, "other.js").unwrap();

    assert_eq!(
        changed_meanwhile(&repo, commits(&repo, &seen)),
        ["other.js"]
    );
    assert_eq!(staged(&repo), "cart.js\nother.js");

    let done = commits(&repo, &look(&repo)).unwrap();
    assert!(done.left_out.is_empty());
    assert_eq!(made(&repo), ["A\tcart.js", "A\tother.js"]);
    assert!(repo.path("tax.js").exists());
}

#[test]
fn a_staged_file_that_was_staged_again_is_shown_first() {
    let repo = Repo::new();
    repo.write("cart.js", "one\n");
    stage(&repo.root, "cart.js").unwrap();
    let look = look(&repo);
    repo.write("cart.js", "two\n");
    stage(&repo.root, "cart.js").unwrap();

    assert_eq!(changed_meanwhile(&repo, commits(&repo, &look)), ["cart.js"]);
}

#[test]
fn a_commit_the_checks_refuse_leaves_nothing_staged() {
    for first in [true, false] {
        let repo = if first { Repo::empty() } else { Repo::new() };
        repo.hook("pre-commit", "exit 1");
        repo.write("cart.js", "one\n");
        let look = look(&repo);

        assert!(commits(&repo, &look).is_err());

        assert_eq!(repo.git(&["status", "--porcelain"]), "?? cart.js");
        fs::remove_file(repo.path(".git/hooks/pre-commit")).unwrap();
        commits(&repo, &look).unwrap();
        assert_eq!(made(&repo), ["A\tcart.js"]);
    }
}

#[test]
fn a_locked_index_is_told_before_anything_else() {
    let repo = Repo::new();
    let long_ago = SystemTime::now() - Duration::from_secs(60);
    let known = fs::File::open(repo.path("README.md")).unwrap();
    known.set_modified(long_ago).unwrap();
    repo.git(&["update-index", "--refresh"]);
    let look = look(&repo);
    repo.write("cart.js", "one\n");
    fs::write(repo.path(".git/index.lock"), "").unwrap();

    let refused = commits(&repo, &look).unwrap_err();

    assert_eq!(snag(&refused, &repo.root), Snag::Busy);
}

#[test]
fn a_long_list_goes_in_whole() {
    let repo = Repo::new();
    for at in 0..450 {
        repo.write(&format!("many/{at}.txt"), "one\n");
    }
    let done = commits(&repo, &look(&repo)).unwrap();
    assert!(done.left_out.is_empty());
    assert_eq!(made(&repo).len(), 450);
    assert!(snapshot(&repo.root).unwrap().is_clean());
}

#[test]
fn what_somebody_added_to_a_half_staged_file_is_shown_first() {
    let repo = Repo::new();
    repo.write("half.js", "one\n");
    repo.commit_all("Start");
    repo.write("half.js", "one\ntwo\n");
    repo.git(&["add", "half.js"]);
    repo.write("half.js", "one\ntwo\nthree\n");
    let look = look(&repo);
    repo.write("half.js", "one\ntwo\nSECRET=1\n");
    repo.git(&["add", "half.js"]);
    repo.write("half.js", "one\ntwo\nSECRET=1\nfour\n");
    let before = repo.git(&["rev-parse", "HEAD"]);

    assert_eq!(changed_meanwhile(&repo, commits(&repo, &look)), ["half.js"]);

    assert_eq!(repo.git(&["rev-parse", "HEAD"]), before);
}

#[test]
fn a_half_staged_file_nobody_touched_goes_in_as_it_is_staged() {
    let repo = Repo::new();
    repo.write("half.js", "one\n");
    repo.commit_all("Start");
    repo.write("half.js", "one\ntwo\n");
    repo.git(&["add", "half.js"]);
    repo.write("half.js", "one\ntwo\nthree\n");
    let look = look(&repo);

    commits(&repo, &look).unwrap();

    assert_eq!(repo.git(&["show", "HEAD:half.js"]), "one\ntwo");
    assert_eq!(repo.read("half.js"), "one\ntwo\nthree\n");
}

#[test]
fn a_private_file_is_never_taken_unasked() {
    let repo = Repo::new();
    repo.write("cart.js", "one\n");
    repo.write("web/.env", "KEY=known\n");
    repo.commit_all("files");
    repo.write("cart.js", "two\n");
    repo.write(".env", "KEY=USTA_LEAK_7f3a9c\n");
    repo.write("web/.env", "KEY=USTA_LEAK_7f3a9c\n");

    let done = commits(&repo, &look(&repo)).unwrap();
    assert_eq!(made(&repo), ["M\tcart.js"]);
    assert_eq!(done.secrets, [".env", "web/.env"]);
    assert!(done.left_out.is_empty());
    assert_eq!(staged(&repo), "", "they are not left in the index either");
    let held = repo.git(&["log", "--all", "-p", "--format=%H"]);
    assert!(!held.contains("USTA_LEAK"), "{held}");

    let alone = commits(&repo, &look(&repo)).unwrap_err();
    assert!(matches!(alone, GitError::NothingToCommit), "{alone:?}");

    stage(&repo.root, "web/.env").unwrap();
    let asked = commits(&repo, &look(&repo)).unwrap();
    assert_eq!(made(&repo), ["M\tweb/.env"], "it was marked by hand");
    assert!(asked.secrets.is_empty());

    fs::remove_file(repo.path("web/.env")).unwrap();
    commits(&repo, &look(&repo)).unwrap();
    assert_eq!(made(&repo), ["D\tweb/.env"], "its removal hides nothing");
}
