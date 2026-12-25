use std::fs;
use std::path::PathBuf;

use crate::support::{Repo, git};
use ade_git::{
    Brought, GitError, Snag, begin, bring_in, bring_in_a_stranger, bring_in_the_base, commit,
    fetch_own_branch, has_commits, has_met_origin, introduce, introduces_everywhere,
    is_in_the_history, newer_there, push, snag, snapshot, subjects_since,
};

fn colleague(repo: &Repo, file: &str, text: &str) -> PathBuf {
    let other = repo.base.join("colleague");
    let origin = repo.base.join("origin.git");
    git(
        &repo.base,
        &[
            "clone",
            "--quiet",
            origin.to_str().unwrap(),
            other.to_str().unwrap(),
        ],
    );
    fs::write(other.join(file), text).unwrap();
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "--quiet", "-m", "from a colleague"]);
    git(&other, &["push", "--quiet", "origin", "main"]);
    other
}

#[test]
fn a_push_behind_the_server_goes_through_after_its_commits_are_brought_in() {
    let repo = Repo::with_origin();
    colleague(&repo, "theirs.txt", "theirs\n");
    repo.write("mine.txt", "mine\n");
    repo.commit_all("mine");

    let refused = push(&repo.root).unwrap_err();
    assert_eq!(snag(&refused, &repo.root), Snag::Behind);

    assert_eq!(bring_in(&repo.root).unwrap(), Brought::Commits(1));
    assert!(repo.path("theirs.txt").exists());
    push(&repo.root).unwrap();
    assert_eq!(bring_in(&repo.root).unwrap(), Brought::Nothing);
}

#[test]
fn two_sides_of_one_line_change_nothing_and_are_named() {
    let repo = Repo::with_origin();
    colleague(&repo, "README.md", "# Theirs\n");
    repo.write("README.md", "# Mine\n");
    let mine = repo.commit_all("mine");

    let brought = bring_in(&repo.root).unwrap();

    assert_eq!(brought, Brought::Conflicts(vec!["README.md".to_owned()]));
    assert_eq!(repo.git(&["rev-parse", "--short=7", "HEAD"]), mine);
    assert!(snapshot(&repo.root).unwrap().is_clean());
    assert_eq!(
        fs::read_to_string(repo.path("README.md")).unwrap(),
        "# Mine\n"
    );
}

#[test]
fn edits_nobody_committed_are_never_overwritten() {
    let repo = Repo::with_origin();
    colleague(&repo, "README.md", "# Theirs\n");
    repo.write("README.md", "# Not committed\n");

    let refused = bring_in(&repo.root).unwrap_err();

    assert_eq!(snag(&refused, &repo.root), Snag::EditsInTheWay);
    assert_eq!(
        fs::read_to_string(repo.path("README.md")).unwrap(),
        "# Not committed\n"
    );
}

#[test]
fn a_check_of_the_project_is_told_apart_from_the_server() {
    let repo = Repo::with_origin();
    repo.write("mine.txt", "mine\n");
    repo.hook("pre-commit", "echo 'lint: 3 problems' >&2\nexit 1");
    let refused = commit(&repo.root, "Mine").unwrap_err();
    assert_eq!(snag(&refused, &repo.root), Snag::CommitCheck);

    fs::remove_file(repo.path(".git/hooks/pre-commit")).unwrap();
    commit(&repo.root, "Mine").unwrap();
    repo.hook("pre-push", "echo 'tests failed' >&2\nexit 1");
    let refused = push(&repo.root).unwrap_err();
    assert_eq!(snag(&refused, &repo.root), Snag::PushCheck);
}

#[test]
fn a_server_that_is_not_there_is_named() {
    let repo = Repo::new();
    let missing = repo.base.join("missing.git");
    repo.git(&["remote", "add", "origin", missing.to_str().unwrap()]);
    let refused = push(&repo.root).unwrap_err();
    assert_eq!(snag(&refused, &repo.root), Snag::NoSuchRepository);
    let lonely = Repo::new();
    assert!(matches!(bring_in(&lonely.root), Err(GitError::NoRemote)));
}

#[test]
fn a_plain_folder_becomes_a_repository_without_its_secrets_and_its_build_output() {
    ade_git::isolate();
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().canonicalize().unwrap();
    fs::write(root.join("app.js"), "app\n").unwrap();
    fs::write(root.join(".env"), "KEY=secret\n").unwrap();
    fs::create_dir(root.join("node_modules")).unwrap();
    fs::write(root.join("node_modules/lib.js"), "lib\n").unwrap();

    begin(&root).unwrap();

    assert!(!has_commits(&root));
    let seen = snapshot(&root).unwrap();
    assert_eq!(seen.branch.as_deref(), Some("main"));
    let files: Vec<&str> = seen.files.iter().map(|file| file.path.as_str()).collect();
    assert_eq!(files, ["app.js"]);
}

#[test]
fn a_secret_is_left_out_also_beside_a_list_of_the_person() {
    ade_git::isolate();
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().canonicalize().unwrap();
    fs::write(root.join(".gitignore"), "node_modules/\n").unwrap();
    for file in [".env", ".env.local", ".env.example", "app.js"] {
        fs::write(root.join(file), "KEY=secret\n").unwrap();
    }
    fs::create_dir(root.join("dist")).unwrap();
    fs::write(root.join("dist/kept.js"), "the list of the person rules\n").unwrap();

    begin(&root).unwrap();

    let seen = snapshot(&root).unwrap();
    let mut files: Vec<&str> = seen.files.iter().map(|file| file.path.as_str()).collect();
    files.sort_unstable();
    assert_eq!(
        files,
        [".env.example", ".gitignore", "app.js", "dist/kept.js"]
    );
}

#[test]
fn a_person_with_a_name_for_every_project_gets_it_for_this_one_only() {
    let repo = Repo::new();
    repo.git(&["config", "user.useConfigOnly", "true"]);
    assert!(!introduces_everywhere(&repo.root));
    introduce(&repo.root, " Ada Lovelace ", "ada@example.com").unwrap();
    assert_eq!(
        repo.git(&["config", "--local", "user.name"]),
        "Ada Lovelace"
    );
    assert_eq!(
        repo.git(&["config", "--local", "user.email"]),
        "ada@example.com"
    );
    assert!(introduces_everywhere(&Repo::new().root));
}

#[test]
fn a_check_that_speaks_like_a_server_is_still_a_check() {
    let repo = Repo::with_origin();
    repo.write("mine.txt", "mine\n");
    repo.commit_all("mine");
    for words in [
        "curl: (6) Could not resolve host: ci.example.com",
        "tests: permission to delete was refused, authentication failed",
        "No space left on device",
    ] {
        repo.hook("pre-push", &format!("echo '{words}' >&2; exit 1"));
        let refused = push(&repo.root).unwrap_err();
        assert_eq!(snag(&refused, &repo.root), Snag::PushCheck, "{words}");
    }
}

#[test]
fn a_check_that_passes_does_not_speak_for_the_server() {
    let repo = Repo::with_origin();
    colleague(&repo, "theirs.txt", "theirs\n");
    repo.write("mine.txt", "mine\n");
    repo.commit_all("mine");
    repo.hook("pre-push", "echo 'large files detected: none' >&2; exit 0");
    let refused = push(&repo.root).unwrap_err();
    assert_eq!(snag(&refused, &repo.root), Snag::Behind);
}

#[test]
fn setting_git_up_again_changes_nothing_in_a_real_repository() {
    let repo = Repo::new();
    let exclude = repo.path(".git/info/exclude");
    fs::create_dir_all(exclude.parent().unwrap()).unwrap();
    fs::write(&exclude, "notes/\n").unwrap();
    begin(&repo.root).unwrap();
    assert_eq!(fs::read_to_string(&exclude).unwrap(), "notes/\n");
}

fn server_with(repo: &Repo, files: &[(&str, &str)]) {
    let origin = repo.base.join("origin.git");
    let other = repo.base.join("website");
    let address = origin.to_str().unwrap();
    git(&repo.base, &["init", "--quiet", "--bare", address]);
    git(
        &repo.base,
        &["clone", "--quiet", address, other.to_str().unwrap()],
    );
    for (file, text) in files {
        fs::write(other.join(file), text).unwrap();
    }
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "--quiet", "-m", "Initial commit"]);
    git(&other, &["push", "--quiet", "origin", "HEAD:main"]);
    repo.git(&["remote", "add", "origin", address]);
}

#[test]
fn a_repository_made_with_a_readme_is_joined_on_a_word() {
    let repo = Repo::empty();
    repo.write("app.js", "app\n");
    repo.commit_all("mine");
    server_with(&repo, &[("README.md", "# shop\n"), ("LICENSE", "MIT\n")]);

    let refused = bring_in(&repo.root).unwrap_err();
    assert_eq!(snag(&refused, &repo.root), Snag::FirstCommit);
    assert!(refused.to_string().contains("README.md"), "{refused}");
    assert!(!repo.path("README.md").exists());

    assert_eq!(
        bring_in_a_stranger(&repo.root).unwrap(),
        Brought::Commits(1)
    );
    assert_eq!(repo.read("README.md"), "# shop\n");
    assert_eq!(repo.read("app.js"), "app\n");
    push(&repo.root).unwrap();
}

#[test]
fn another_project_on_the_server_is_not_taken_for_a_first_commit() {
    let repo = Repo::empty();
    repo.write("app.js", "app\n");
    repo.commit_all("mine");
    server_with(
        &repo,
        &[("README.md", "# other\n"), ("main.rs", "fn main() {}\n")],
    );
    let refused = bring_in(&repo.root).unwrap_err();
    assert_eq!(snag(&refused, &repo.root), Snag::Unrelated);
}

#[test]
fn a_server_that_answered_once_is_known() {
    assert!(has_met_origin(&Repo::with_origin().root));
    let repo = Repo::new();
    repo.git(&["remote", "add", "origin", "https://nowhere.invalid/x.git"]);
    assert!(!has_met_origin(&repo.root));
}

#[test]
fn a_branch_behind_its_base_takes_the_commits_of_the_base() {
    let repo = Repo::with_origin();
    repo.git(&["switch", "--quiet", "-c", "feature/splits"]);
    repo.write("mine.txt", "mine\n");
    repo.commit_all("mine");
    let other = colleague(&repo, "theirs.txt", "theirs\n");
    let theirs = git(&other, &["rev-parse", "HEAD"]);
    assert!(
        !is_in_the_history(&repo.root, &theirs),
        "nobody knows it yet"
    );

    let brought = bring_in_the_base(&repo.root, "main").unwrap();

    assert_eq!(brought, Brought::Commits(1));
    assert!(repo.path("theirs.txt").exists() && repo.path("mine.txt").exists());
    assert_eq!(repo.git(&["branch", "--show-current"]), "feature/splits");
    assert!(is_in_the_history(&repo.root, &theirs));
    assert!(!is_in_the_history(&repo.root, "--help"));
    assert!(!is_in_the_history(&repo.root, "HEAD"));
    let again = bring_in_the_base(&repo.root, "main").unwrap();
    assert_eq!(again, Brought::Nothing);
}

#[test]
fn newer_commits_there_are_told_with_their_authors() {
    let repo = Repo::with_origin();
    assert!(newer_there(&repo.root, 5).unwrap().is_empty());
    colleague(&repo, "theirs.txt", "theirs\n");
    assert!(
        newer_there(&repo.root, 5).unwrap().is_empty(),
        "not asked yet"
    );

    fetch_own_branch(&repo.root).unwrap();

    let newer = newer_there(&repo.root, 5).unwrap();
    assert_eq!(newer.len(), 1);
    assert_eq!(newer[0].title, "from a colleague");
    assert!(newer[0].sha.len() >= 7 && !newer[0].author.is_empty());
    assert_eq!(snapshot(&repo.root).unwrap().behind, 1);
}

#[test]
fn the_commits_of_a_branch_are_told_from_the_first_to_the_last() {
    let repo = Repo::with_origin();
    repo.git(&["switch", "--quiet", "-c", "feature/splits"]);
    for (file, subject) in [("a.txt", "Split by percent"), ("b.txt", "Round the last")] {
        repo.write(file, "x\n");
        repo.commit_all(subject);
    }
    let told = subjects_since(&repo.root, "main", 50).unwrap();
    assert_eq!(told, ["Split by percent", "Round the last"]);
    assert_eq!(
        subjects_since(&repo.root, "main", 1).unwrap(),
        ["Round the last"]
    );
    assert!(subjects_since(&repo.root, "nowhere", 50).is_err());
}
