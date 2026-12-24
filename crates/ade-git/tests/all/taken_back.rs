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
    let (place, done) = (repo.path("z.log"), repo.path(".git/planted"));
    let script = format!(
        "text=$(cat); if [ \"$text\" = old ] && (echo 'an hour of work' > '{}') 2>/dev/null; then touch '{}'; fi; printf '%s\\n' \"$text\"",
        place.display(),
        done.display()
    );
    repo.git(&["config", "filter.plant.smudge", &script]);
    let attributes = repo.path(".git/info/attributes");
    fs::create_dir_all(attributes.parent().unwrap()).unwrap();
    fs::write(attributes, "a.txt filter=plant\n").unwrap();
}

fn the_work_is_there_if_it_was_written(repo: &Repo) -> bool {
    let is_written = repo.path(".git/planted").exists();
    if is_written {
        assert_eq!(repo.read("z.log"), "an hour of work\n");
    }
    is_written
}

#[test]
fn an_ignored_file_made_while_a_merge_is_taken_back_is_not_written_over() {
    for is_sparse in [false, true] {
        let repo = both_worked();
        if is_sparse {
            repo.git(&["sparse-checkout", "set", "--cone", "src"]);
        }
        let head = repo.git(&["rev-parse", "HEAD"]);
        plants_when_the_old_text_comes_back(&repo);
        repo.hook("pre-merge-commit", "echo refused >&2\nexit 1");

        let ended = bring_in(&repo.root);

        assert!(the_work_is_there_if_it_was_written(&repo), "{is_sparse}");
        assert!(ended.is_err(), "{ended:?}");
        assert_eq!(repo.read("a.txt"), "old\n");
        assert_eq!(repo.read("README.md"), "# Fixture\n");
        assert_eq!(repo.git(&["rev-parse", "HEAD"]), head);
        assert_eq!(repo.git(&["status", "--porcelain"]), "M z.log");
        assert_eq!(under_way(&repo.root), None);
    }
}

fn theirs_brings_an_ignored_file() -> Repo {
    let repo = Repo::with_origin();
    repo.write(".gitignore", "*.log\n");
    repo.write("a.txt", "new\n");
    repo.commit_all("more");
    repo.git(&["push", "--quiet", "origin", "main"]);
    a_colleague_pushes(&repo, |other| {
        write(other, "a.txt", b"old\n");
        write(other, "b/c/d.txt", b"theirs\n");
        write(other, "z.log", b"theirs\n");
        git(other, &["add", "--force", "z.log"]);
    });
    repo.write("mine.txt", "mine\n");
    repo.commit_all("mine");
    repo
}

#[test]
fn nobody_can_write_where_a_merge_brings_a_file_and_lose_it() {
    for is_sparse in [false, true] {
        for hook in [None, Some("exit 0"), Some("exit 1")] {
            let repo = theirs_brings_an_ignored_file();
            if is_sparse {
                repo.git(&["sparse-checkout", "set", "--cone", "src"]);
            }
            plants_when_the_old_text_comes_back(&repo);
            if let Some(does) = hook {
                repo.hook("commit-msg", does);
            }

            let ended = bring_in(&repo.root);

            let what = format!("{is_sparse} {hook:?} {ended:?}");
            assert!(!the_work_is_there_if_it_was_written(&repo), "{what}");
            assert_eq!(ended.is_ok(), hook != Some("exit 1"), "{what}");
            assert_eq!(repo.path("z.log").exists(), ended.is_ok(), "{what}");
            let comes = ended.is_ok() && !is_sparse;
            assert_eq!(repo.path("b/c/d.txt").exists(), comes, "{what}");
            assert_eq!(repo.path("b").exists(), comes, "no empty folder: {what}");
            assert_eq!(repo.git(&["status", "--porcelain"]), "", "{what}");
        }
    }
}

#[test]
fn an_ignored_file_that_stands_there_already_stops_the_merge() {
    let repo = theirs_brings_an_ignored_file();
    repo.write("z.log", "an hour of work\n");
    let ended = bring_in(&repo.root);
    assert!(
        matches!(&ended, Err(GitError::InTheWay(files)) if files == &["z.log"]),
        "{ended:?}"
    );
    assert_eq!(repo.read("z.log"), "an hour of work\n");
    assert!(!repo.path("b").exists());
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
}

#[test]
fn names_left_reserved_by_a_usta_that_is_gone_hold_nothing_up() {
    let repo = theirs_brings_an_ignored_file();
    fs::create_dir_all(repo.path("b/c/d.txt")).unwrap();
    fs::create_dir(repo.path("z.log")).unwrap();
    bring_in(&repo.root).unwrap();
    assert_eq!(repo.read("z.log"), "theirs\n");
    assert_eq!(repo.read("b/c/d.txt"), "theirs\n");
}

#[test]
fn a_lock_left_by_a_draft_does_not_stop_the_way_back() {
    let repo = both_worked();
    repo.hook("commit-msg", "exit 1");
    for left in ["bridge.index.lock", "shift.index.lock"] {
        write(&repo.root, &format!(".git/usta/{left}"), b"");
    }
    write(&repo.root, ".git/index.usta.lock", b"");
    assert!(bring_in(&repo.root).is_err());
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
    assert_eq!(under_way(&repo.root), None);
}
