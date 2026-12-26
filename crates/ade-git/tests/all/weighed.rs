use std::fs;

use ade_git::{ChangeKind, Weighed, between, head_now, weighed_since};

use crate::support::{self, Repo};

fn one(path: &str, added: u32, removed: u32, was_there: bool) -> Weighed {
    Weighed {
        path: path.to_owned(),
        added,
        removed,
        was_there,
    }
}

#[test]
fn committed_uncommitted_and_new_files_are_weighed_against_the_base() {
    let repo = Repo::new();
    repo.write("tests/total.rs", "one\ntwo\nthree\n");
    repo.write("keep.txt", "keep\n");
    repo.write("goes.txt", "goes\n");
    repo.write(".gitignore", "build/\n");
    repo.commit_all("project");
    let base = repo.git(&["rev-parse", "HEAD"]);
    let copy = repo.worktree("copy", "task/a");
    support::write(&copy, "committed.txt", b"a\nb\n");
    support::git(&copy, &["add", "-A"]);
    support::git(&copy, &["commit", "--quiet", "-m", "own"]);
    support::write(&copy, "tests/total.rs", b"one\nthree\n");
    support::write(&copy, "new.txt", b"x\ny\nz\n");
    support::write(&copy, "build/out.o", b"built\n");
    fs::remove_file(copy.join("goes.txt")).unwrap();
    let expected = [
        one("committed.txt", 2, 0, false),
        one("goes.txt", 0, 1, true),
        one("new.txt", 3, 0, false),
        one("tests/total.rs", 0, 1, true),
    ];
    assert_eq!(weighed_since(&copy, &base).unwrap(), expected);
}

#[test]
fn two_copies_are_compared_with_each_other_and_not_with_the_base() {
    let repo = Repo::new();
    repo.write("shared.txt", "one\ntwo\n");
    repo.commit_all("project");
    let base = repo.git(&["rev-parse", "HEAD"]);
    let (first, second) = (
        repo.worktree("first", "task/a"),
        repo.worktree("second", "task/b"),
    );
    for copy in [&first, &second] {
        support::write(copy, "same.txt", b"the same\n");
    }
    support::write(&first, "shared.txt", b"one\ntwo\nthree\n");
    support::write(&second, "only.txt", b"here\n");
    let found = between(&first, &second, &base).unwrap();
    let told: Vec<_> = found
        .iter()
        .map(|file| (file.path.as_str(), file.kind, file.added, file.removed))
        .collect();
    let expected = [
        ("only.txt", ChangeKind::Added, 1, 0),
        ("shared.txt", ChangeKind::Modified, 0, 1),
    ];
    assert_eq!(told, expected);
}

#[test]
fn where_a_project_stands_is_told_with_what_is_not_committed() {
    assert_eq!(head_now(&Repo::empty().root).unwrap(), None);
    let repo = Repo::new();
    repo.write("README.md", "changed\n");
    repo.write("new.txt", "new\n");
    repo.write(".claude/settings.local.json", "{}\n");
    let found = head_now(&repo.root).unwrap().unwrap();
    assert_eq!(found.commit, repo.git(&["rev-parse", "HEAD"]));
    assert_eq!(found.branch.as_deref(), Some("main"));
    assert_eq!(found.not_committed, 2);
}
