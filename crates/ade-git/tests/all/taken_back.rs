use std::fs;
use std::path::Path;

use ade_git::{GitError, bring_in, under_way};

use crate::support::{Repo, git, write};

const PUTS_BACK: &str = "git restore --source=HEAD --staged --worktree -- .";

fn a_colleague_pushes(repo: &Repo, change: impl FnOnce(&Path)) {
    let other = repo.base.join("colleague");
    let origin = repo.base.join("origin.git");
    let (origin, place) = (origin.to_str().unwrap(), other.to_str().unwrap());
    git(&repo.base, &["clone", "--quiet", origin, place]);
    change(&other);
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "--quiet", "-m", "from a colleague"]);
    git(&other, &["push", "--quiet", "origin", "main"]);
}

fn both_worked() -> Repo {
    let repo = Repo::with_origin();
    repo.write(".gitignore", "*.log\n");
    repo.write("a.txt", "old\n");
    repo.write("z.log", "tracked although it is ignored\n");
    repo.git(&["add", "--force", "z.log"]);
    repo.commit_all("more");
    repo.git(&["push", "--quiet", "origin", "main"]);
    a_colleague_pushes(&repo, |other| {
        write(other, "README.md", b"# Theirs\n");
        write(other, "a.txt", b"new\n");
        fs::remove_file(other.join("z.log")).unwrap();
    });
    repo.write("mine.txt", "mine\n");
    repo.commit_all("mine");
    repo
}

#[test]
fn a_merge_whose_files_somebody_put_back_in_the_last_moment_is_not_made() {
    for hook in ["pre-merge-commit", "prepare-commit-msg", "commit-msg"] {
        let repo = both_worked();
        let head = repo.git(&["rev-parse", "HEAD"]);
        repo.hook(hook, PUTS_BACK);

        let ended = bring_in(&repo.root);

        assert_eq!(
            repo.git(&["rev-parse", "HEAD"]),
            head,
            "{hook}: the next commit would take the work of the colleague out again"
        );
        assert!(
            matches!(ended, Err(GitError::Disturbed)),
            "{hook}: {ended:?}"
        );
        assert_eq!(repo.git(&["status", "--porcelain"]), "", "{hook}");
        assert_eq!(under_way(&repo.root), None, "{hook}");
    }
}

fn plants_when_the_old_text_comes_back(repo: &Repo) {
    let place = repo.path("z.log");
    let script = format!(
        "text=$(cat); case \"$text\" in old) printf 'an hour of work\\n' > '{}';; esac; printf '%s\\n' \"$text\"",
        place.display()
    );
    repo.git(&["config", "filter.plant.smudge", &script]);
    let attributes = repo.path(".git/info/attributes");
    fs::create_dir_all(attributes.parent().unwrap()).unwrap();
    fs::write(attributes, "a.txt filter=plant\n").unwrap();
}

#[test]
fn an_ignored_file_made_while_a_merge_is_taken_back_is_not_written_over() {
    let repo = both_worked();
    let head = repo.git(&["rev-parse", "HEAD"]);
    plants_when_the_old_text_comes_back(&repo);
    repo.hook("pre-merge-commit", "echo refused >&2\nexit 1");

    let ended = bring_in(&repo.root);

    assert_eq!(repo.read("z.log"), "an hour of work\n");
    assert!(ended.is_err(), "{ended:?}");
    assert_eq!(repo.read("a.txt"), "old\n");
    assert_eq!(repo.read("README.md"), "# Fixture\n");
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), head);
    assert_eq!(repo.git(&["status", "--porcelain"]), "M z.log");
    assert_eq!(under_way(&repo.root), None);
}

#[test]
fn an_ignored_file_made_while_a_merge_comes_in_is_not_written_over() {
    let repo = Repo::with_origin();
    repo.write(".gitignore", "*.log\n");
    repo.write("a.txt", "new\n");
    repo.commit_all("more");
    repo.git(&["push", "--quiet", "origin", "main"]);
    a_colleague_pushes(&repo, |other| {
        write(other, "a.txt", b"old\n");
        write(other, "b.txt", b"theirs\n");
        write(other, "z.log", b"theirs\n");
        git(other, &["add", "--force", "z.log"]);
    });
    repo.write("mine.txt", "mine\n");
    repo.commit_all("mine");
    plants_when_the_old_text_comes_back(&repo);
    repo.hook("pre-merge-commit", "exit 0");

    let ended = bring_in(&repo.root);

    assert_eq!(repo.read("z.log"), "an hour of work\n");
    assert!(
        matches!(&ended, Err(GitError::InTheWay(files)) if files == &["z.log"]),
        "{ended:?}"
    );
    assert_eq!(repo.read("a.txt"), "new\n");
    assert!(!repo.path("b.txt").exists());
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
    assert_eq!(under_way(&repo.root), None);
}
