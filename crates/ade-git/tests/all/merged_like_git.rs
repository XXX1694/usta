use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use ade_git::{Brought, GitError, Holders, MergeOutcome, Pool, bring_in, under_way};

use crate::own_process::ran_in_its_own_process;
use crate::support::{Repo, git, write};

const LOOKS: &str = concat!(
    "marks=$(cd \"$(git rev-parse --git-dir)\" && ls | grep -E '^MERGE_[HM]' | tr '\\n' ' ')\n",
    "echo \"$(basename \"$0\") [$*] $GIT_EDITOR $GIT_INDEX_FILE $marks",
    "$(git diff --cached --name-only | tr '\\n' ' ')$(ls | tr '\\n' ' ')\" >> \"$SEEN_BY_HOOKS\"\n",
);
const CHECKS: [&str; 3] = ["pre-merge-commit", "prepare-commit-msg", "commit-msg"];

fn side_by_side() -> Repo {
    let repo = Repo::with_origin();
    repo.git(&["config", "rerere.enabled", "true"]);
    repo.write("notes.txt", "one\n");
    repo.write("old.txt", "old\n");
    repo.commit_all("more");
    repo.git(&["push", "--quiet", "origin", "main"]);
    repo.git(&["checkout", "--quiet", "-b", "colleague"]);
    repo.write("README.md", "# Theirs\n");
    repo.write("в папке/новый файл.txt", "theirs\n");
    fs::remove_file(repo.path("old.txt")).unwrap();
    repo.commit_all("from a colleague");
    repo.git(&["push", "--quiet", "origin", "colleague:main"]);
    repo.git(&["checkout", "--quiet", "main"]);
    repo.write("mine.txt", "mine\n");
    repo.commit_all("mine");
    repo.git(&["fetch", "--quiet", "origin"]);
    repo
}

fn told(root: &Path) -> Vec<String> {
    let of_the_merge = ["log", "-1", "--format=%T%n%P%n%B"];
    let trace = ["reflog", "-1", "--format=%gs"];
    vec![
        git(root, &of_the_merge),
        git(root, &trace),
        git(root, &["rev-parse", "ORIG_HEAD"]),
        git(root, &["status", "--porcelain"]),
        git(root, &["branch", "--show-current"]),
    ]
}

fn merged_by_git(repo: &Repo, theirs: &str) -> Vec<String> {
    let head = repo.git(&["rev-parse", "HEAD"]);
    repo.git(&["merge", "--quiet", "--no-ff", "--no-edit", theirs]);
    let told = told(&repo.root);
    repo.git(&["reset", "--quiet", "--hard", &head]);
    told
}

#[test]
fn a_merge_is_the_one_git_would_make() {
    for hooks in [&[][..], &CHECKS] {
        let repo = side_by_side();
        for hook in hooks {
            repo.hook(hook, "exit 0");
        }
        let mut by_git = merged_by_git(&repo, "refs/remotes/origin/main");
        assert_eq!(bring_in(&repo.root).unwrap(), Brought::Commits(1));
        let mut by_usta = told(&repo.root);
        if hooks.is_empty() {
            assert_eq!(
                by_usta.remove(1),
                "merge refs/remotes/origin/main: Fast-forward"
            );
            by_git.remove(1);
        }
        assert_eq!(by_usta, by_git, "{hooks:?}");
        assert_eq!(under_way(&repo.root), None);
        assert!(!repo.path(".git/MERGE_MSG").exists());
        assert_eq!(repo.read("в папке/новый файл.txt"), "theirs\n");
        assert!(!repo.path("old.txt").exists());
    }
}

#[test]
fn a_worktree_merged_into_the_project_is_the_one_git_would_make() {
    for hooks in [&[][..], &CHECKS] {
        let repo = Repo::new();
        let pool = Pool::new(&repo.root, &repo.base.join("slots"), 2).unwrap();
        let slot = pool.acquire("a", "usta/a", "main", &[]).unwrap();
        write(&slot.path, "feature.txt", b"feature\n");
        git(&slot.path, &["add", "-A"]);
        git(&slot.path, &["commit", "--quiet", "-m", "Add the feature"]);
        for hook in hooks {
            repo.hook(hook, "exit 0");
        }
        let by_git = merged_by_git(&repo, "usta/a");
        assert!(matches!(
            pool.merge(1, "main").unwrap(),
            MergeOutcome::Merged { .. }
        ));
        assert_eq!(told(&repo.root)[0], by_git[0], "{hooks:?}");
        assert!(by_git[0].ends_with("Merge branch 'usta/a'"), "{by_git:?}");
        pool.release(1, "a").unwrap();
        assert_eq!(
            pool.collect(&Holders::now(Vec::new()), std::time::Duration::ZERO)
                .unwrap()
                .removed,
            [1]
        );
    }
}

fn seen_by_hooks(repo: &Repo) -> (PathBuf, Vec<String>) {
    let seen = repo.base.join("seen");
    let lines = fs::read_to_string(&seen).unwrap_or_default();
    fs::remove_file(&seen).ok();
    (seen, lines.lines().map(str::to_owned).collect())
}

#[test]
fn the_checks_of_a_project_see_what_git_would_show_them() {
    let repo = side_by_side();
    let (seen, _) = seen_by_hooks(&repo);
    let looks = LOOKS.replace("$SEEN_BY_HOOKS", seen.to_str().unwrap());
    for hook in CHECKS {
        repo.hook(hook, &looks);
    }
    merged_by_git(&repo, "refs/remotes/origin/main");
    let (_, by_git) = seen_by_hooks(&repo);
    bring_in(&repo.root).unwrap();
    let (_, by_usta) = seen_by_hooks(&repo);
    assert_eq!(by_git.len(), 3, "{by_git:?}");
    assert_eq!(by_usta, by_git);
    assert!(by_usta[0].contains("mine.txt"), "{by_usta:?}");
}

#[test]
fn a_check_may_write_the_message_and_an_empty_one_makes_no_merge() {
    let repo = side_by_side();
    repo.hook("prepare-commit-msg", "echo 'Prepared   ' > \"$1\"");
    repo.hook("commit-msg", "echo 'Ticket: 7' >> \"$1\"\necho >> \"$1\"");
    assert_eq!(bring_in(&repo.root).unwrap(), Brought::Commits(1));
    assert_eq!(
        repo.git(&["log", "-1", "--format=%B"]),
        "Prepared\nTicket: 7"
    );

    let repo = side_by_side();
    let head = repo.git(&["rev-parse", "HEAD"]);
    repo.hook("commit-msg", ": > \"$1\"");
    let ended = bring_in(&repo.root);
    assert!(matches!(ended, Err(GitError::EmptyMessage)), "{ended:?}");
    assert_eq!(repo.git(&["rev-parse", "HEAD"]), head);
    assert_eq!(repo.git(&["status", "--porcelain"]), "");
    assert_eq!(under_way(&repo.root), None);
}

#[test]
fn the_checks_run_in_a_worktree_too() {
    let repo = side_by_side();
    let folder = repo.worktree("beside", "beside");
    repo.git(&["push", "--quiet", "origin", "main:beside"]);
    git(&folder, &["reset", "--quiet", "--hard", "HEAD~1"]);
    write(&folder, "own.txt", b"own\n");
    git(&folder, &["add", "-A"]);
    git(&folder, &["commit", "--quiet", "-m", "own"]);
    let ran = repo.base.join("ran");
    repo.hook(
        "pre-merge-commit",
        &format!("pwd > '{}'; test -f mine.txt", ran.display()),
    );
    assert_eq!(bring_in(&folder).unwrap(), Brought::Commits(1));
    assert_eq!(
        fs::read_to_string(ran).unwrap().trim(),
        folder.to_str().unwrap()
    );
    let parents = git(&folder, &["log", "-1", "--format=%P"]);
    assert_eq!(parents.split(' ').count(), 2);
    assert_eq!(git(&folder, &["status", "--porcelain"]), "");
}

#[test]
fn files_that_git_keeps_in_another_form_come_and_go_whole() {
    for refuses in [false, true] {
        let repo = side_by_side();
        repo.git(&["config", "filter.turned.clean", "tr a-z A-Z"]);
        repo.git(&["config", "filter.turned.smudge", "tr A-Z a-z"]);
        repo.git(&["config", "filter.turned.required", "true"]);
        repo.write(".gitattributes", "*.big filter=turned\n");
        repo.write("gone.big", "goes with the merge\n");
        repo.commit_all("filtered");
        repo.git(&["push", "--quiet", "--force", "origin", "main"]);
        repo.git(&["checkout", "--quiet", "-B", "colleague"]);
        repo.write("came.big", "comes with the merge\n");
        fs::remove_file(repo.path("gone.big")).unwrap();
        repo.commit_all("from a colleague");
        repo.git(&["push", "--quiet", "origin", "colleague:main"]);
        repo.git(&["checkout", "--quiet", "main"]);
        repo.write("more.txt", "more\n");
        repo.commit_all("more");
        repo.hook("commit-msg", if refuses { "exit 1" } else { "exit 0" });

        assert_eq!(bring_in(&repo.root).is_err(), refuses);

        let (stays, is_not_there) = match refuses {
            true => ("gone.big", "came.big"),
            false => ("came.big", "gone.big"),
        };
        assert!(repo.read(stays).ends_with(" with the merge\n"));
        assert!(
            repo.git(&["show", &format!(":{stays}")])
                .ends_with("THE MERGE")
        );
        assert!(!repo.path(is_not_there).exists());
        assert_eq!(repo.git(&["status", "--porcelain"]), "");
    }
}

#[test]
fn what_a_person_does_not_check_out_does_not_come_with_a_merge() {
    for (hook, is_made) in [
        (None, true),
        (Some("exit 0"), true),
        (Some("exit 1"), false),
    ] {
        let repo = side_by_side();
        repo.git(&["checkout", "--quiet", "colleague"]);
        repo.write("huge/pictures.bin", "far away\n");
        repo.commit_all("huge");
        repo.git(&["push", "--quiet", "origin", "colleague:main"]);
        repo.git(&["checkout", "--quiet", "main"]);
        repo.git(&["sparse-checkout", "set", "--cone", "src"]);
        if let Some(does) = hook {
            repo.hook("commit-msg", does);
        }
        assert_eq!(bring_in(&repo.root).is_ok(), is_made, "{hook:?}");
        assert!(!repo.path("huge").exists(), "{hook:?}");
        assert_eq!(repo.git(&["status", "--porcelain"]), "", "{hook:?}");
    }
}

#[test]
fn a_merge_is_signed_when_the_person_signs() {
    if ran_in_its_own_process() {
        return;
    }
    unsafe {
        std::env::set_var("GIT_CONFIG_GLOBAL", "/dev/null");
        std::env::set_var("GIT_CONFIG_NOSYSTEM", "1");
    }
    for hook in [None, Some("commit-msg")] {
        let place = tempfile::tempdir().unwrap();
        let base = place.path().canonicalize().unwrap();
        let key = base.join("key");
        let made = Command::new("/usr/bin/ssh-keygen")
            .args(["-q", "-t", "ed25519", "-N", "", "-f"])
            .arg(&key)
            .status();
        assert!(made.unwrap().success());
        let root = base.join("work");
        fs::create_dir(&root).unwrap();
        git(&root, &["init", "--quiet"]);
        for (name, value) in [
            ("user.name", "Usta"),
            ("user.email", "usta@example.invalid"),
            ("gpg.format", "ssh"),
            ("user.signingKey", key.to_str().unwrap()),
            ("commit.gpgSign", "true"),
        ] {
            git(&root, &["config", name, value]);
        }
        write(&root, "one.txt", b"one\n");
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "--quiet", "-m", "one"]);
        let pool = Pool::new(&root, &base.join("slots"), 1).unwrap();
        let slot = pool.acquire("a", "usta/a", "main", &[]).unwrap();
        write(&slot.path, "two.txt", b"two\n");
        git(&slot.path, &["add", "-A"]);
        git(&slot.path, &["commit", "--quiet", "-m", "two"]);
        if let Some(hook) = hook {
            crate::script::script(&root.join(".git/hooks").join(hook), "#!/bin/sh\nexit 0\n");
        }
        pool.merge(1, "main").unwrap();
        let merge = git(&root, &["cat-file", "commit", "HEAD"]);
        assert!(merge.contains("BEGIN SSH SIGNATURE"), "{hook:?}: {merge}");
        assert_eq!(merge.matches("\nparent ").count(), 2, "{merge}");
    }
}
