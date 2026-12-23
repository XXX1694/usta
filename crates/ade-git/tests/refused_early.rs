#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::time::SystemTime;

use ade_git::{Brought, Snag, bring_in, snag, under_way};
use support::{Repo, git, write};

fn a_colleague_pushes(repo: &Repo, files: &[(&str, &str)]) {
    let other = repo.base.join("colleague");
    let origin = repo.base.join("origin.git");
    let (origin, place) = (origin.to_str().unwrap(), other.to_str().unwrap());
    git(&repo.base, &["clone", "--quiet", origin, place]);
    for (file, text) in files {
        write(&other, file, text.as_bytes());
    }
    git(&other, &["add", "-A", "-f"]);
    git(&other, &["commit", "--quiet", "-m", "from a colleague"]);
    git(&other, &["push", "--quiet", "origin", "main"]);
}

fn shared() -> Repo {
    let repo = Repo::with_origin();
    repo.write("notes.txt", "one\n");
    repo.write("src/app.txt", "app\n");
    repo.commit_all("more");
    repo.git(&["push", "--quiet", "origin", "main"]);
    repo
}

fn both_worked() -> Repo {
    let repo = shared();
    a_colleague_pushes(
        &repo,
        &[("README.md", "# Theirs\n"), ("theirs.txt", "theirs\n")],
    );
    repo.write("mine.txt", "mine\n");
    repo.commit_all("mine");
    repo
}

fn prints(repo: &Repo) -> Vec<(String, u64, SystemTime)> {
    let files = repo.git(&["ls-files", "--cached", "--others"]);
    files
        .lines()
        .map(|file| {
            let found = fs::metadata(repo.path(file)).unwrap();
            (file.to_owned(), found.ino(), found.modified().unwrap())
        })
        .collect()
}

fn is_refused_untouched(repo: &Repo, what: &str) {
    let before = (prints(repo), repo.git(&["status", "--porcelain"]));
    let head = repo.git(&["rev-parse", "HEAD"]);
    let refused = bring_in(&repo.root).unwrap_err();
    assert_eq!(
        snag(&refused, &repo.root),
        Snag::EditsInTheWay,
        "{what}: {refused:?}"
    );
    let after = (prints(repo), repo.git(&["status", "--porcelain"]));
    assert_eq!(before, after, "{what}: no file was written again");
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), head);
    assert_eq!(under_way(&repo.root), None);
}

#[test]
fn a_merge_that_git_would_refuse_never_starts() {
    let repo = both_worked();
    repo.write("notes.txt", "staged\n");
    repo.git(&["add", "notes.txt"]);
    is_refused_untouched(&repo, "something is staged");

    let repo = both_worked();
    repo.write("agent.txt", "new\n");
    repo.git(&["add", "agent.txt"]);
    is_refused_untouched(&repo, "a new file is staged");

    let repo = both_worked();
    repo.write("README.md", "# Not committed\n");
    is_refused_untouched(&repo, "an edit in a file of the server");

    let repo = both_worked();
    repo.write("theirs.txt", "a new file of mine\n");
    is_refused_untouched(&repo, "a new file where the server brings one");
}

#[test]
fn an_edit_that_git_was_told_not_to_see_survives() {
    for flag in ["--assume-unchanged", "--skip-worktree"] {
        for both in [true, false] {
            let repo = match both {
                true => both_worked(),
                false => {
                    let repo = shared();
                    a_colleague_pushes(&repo, &[("README.md", "# Theirs\n")]);
                    repo
                }
            };
            repo.git(&["update-index", flag, "README.md"]);
            repo.write("README.md", "# Only here\n");
            is_refused_untouched(&repo, flag);
            assert_eq!(repo.read("README.md"), "# Only here\n");
        }
    }
}

#[test]
fn what_is_in_nobodys_way_holds_nothing_up() {
    let repo = both_worked();
    repo.write("notes.txt", "not committed\n");
    repo.write("draft.txt", "a new file\n");
    repo.git(&["update-index", "--assume-unchanged", "README.md"]);
    repo.git(&["update-index", "--assume-unchanged", "src/app.txt"]);
    repo.write("src/app.txt", "only here\n");
    assert_eq!(bring_in(&repo.root).unwrap(), Brought::Commits(1));
    assert_eq!(repo.read("README.md"), "# Theirs\n");
    assert_eq!(repo.read("notes.txt"), "not committed\n");
    assert_eq!(repo.read("draft.txt"), "a new file\n");
    assert_eq!(repo.read("src/app.txt"), "only here\n");

    let repo = shared();
    a_colleague_pushes(&repo, &[("README.md", "# Theirs\n")]);
    repo.write("notes.txt", "staged\n");
    repo.git(&["add", "notes.txt"]);
    assert_eq!(bring_in(&repo.root).unwrap(), Brought::Commits(1));
    assert_eq!(repo.git(&["status", "--porcelain"]), "M  notes.txt");
}

#[test]
fn a_staged_file_whose_name_meets_a_folder_is_not_deleted() {
    for (mine, theirs) in [("fresh", "fresh/n.txt"), ("fresh/n.txt", "fresh")] {
        for both in [false, true] {
            let repo = shared();
            a_colleague_pushes(&repo, &[(theirs, "theirs\n")]);
            if both {
                repo.write("mine.txt", "mine\n");
                repo.commit_all("mine");
            }
            repo.write(mine, "an hour of work\n");
            repo.git(&["add", mine]);
            is_refused_untouched(&repo, mine);
            assert_eq!(repo.read(mine), "an hour of work\n");

            fs::remove_file(repo.path(mine)).unwrap();
            is_refused_untouched_index(&repo, mine);
        }
    }
}

fn is_refused_untouched_index(repo: &Repo, mine: &str) {
    let refused = bring_in(&repo.root).unwrap_err();
    assert_eq!(snag(&refused, &repo.root), Snag::EditsInTheWay);
    assert_eq!(
        repo.git(&["show", &format!(":{mine}")]),
        "an hour of work",
        "it lives only in the index"
    );
}
