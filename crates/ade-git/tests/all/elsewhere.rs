use std::path::Path;

use ade_core::time;
use ade_git::{GitError, Snapshot, look, snapshot};
use chrono::{DateTime, Utc};

use crate::support::{Repo, git};

const MENU: &str = "menu.js";

fn with_an_edit() -> (Repo, Snapshot) {
    let repo = Repo::new();
    repo.write(MENU, "tea: 700\n");
    repo.commit_all("menu");
    repo.write(MENU, "tea: 700\ncappuccino: 1100\n");
    let seen = snapshot(&repo.root).unwrap();
    assert_eq!(seen.files.len(), 1, "the edit is in sight");
    (repo, seen)
}

fn gone_without_a_commit(repo: &Repo, seen: &Snapshot) -> Snapshot {
    let now = snapshot(&repo.root).unwrap();
    assert!(now.is_clean(), "the edit is out of sight");
    assert_eq!(
        (&now.head, now.committed_at),
        (&seen.head, seen.committed_at)
    );
    now
}

#[test]
fn an_edit_thrown_away_went_nowhere() {
    for undo in [
        &["checkout", "--quiet", "--", MENU][..],
        &["restore", MENU],
        &["reset", "--quiet", "--hard"],
    ] {
        let (repo, seen) = with_an_edit();
        repo.git(undo);
        let now = gone_without_a_commit(&repo, &seen);
        assert!(
            now.elsewhere.took_nothing_since(&seen.elsewhere),
            "{undo:?}"
        );
    }
}

#[test]
fn a_branch_that_was_only_looked_at_took_nothing() {
    let (repo, seen) = with_an_edit();
    repo.git(&["checkout", "--quiet", "-b", "aside"]);
    repo.git(&["checkout", "--quiet", "main"]);
    repo.git(&["checkout", "--quiet", "--", MENU]);
    let now = gone_without_a_commit(&repo, &seen);
    assert!(now.elsewhere.took_nothing_since(&seen.elsewhere));
}

#[test]
fn an_edit_put_into_the_stash_is_known_to_be_there() {
    let (repo, seen) = with_an_edit();
    assert_eq!(seen.elsewhere.stash, None);
    repo.git(&["stash", "--quiet"]);
    let now = gone_without_a_commit(&repo, &seen);
    assert_eq!(
        now.elsewhere.stash,
        Some(repo.git(&["rev-parse", "refs/stash"]))
    );
    assert!(!now.elsewhere.took_nothing_since(&seen.elsewhere));

    repo.write(MENU, "tea: 750\n");
    let again = snapshot(&repo.root).unwrap();
    repo.git(&["stash", "--quiet"]);
    let now = gone_without_a_commit(&repo, &seen);
    assert!(
        !now.elsewhere.took_nothing_since(&again.elsewhere),
        "a second one"
    );
}

#[test]
fn an_edit_committed_on_another_branch_is_known_to_have_left() {
    let (repo, seen) = with_an_edit();
    repo.git(&["checkout", "--quiet", "-b", "aside"]);
    repo.git(&["commit", "--quiet", "--all", "--message", "a cappuccino"]);
    repo.git(&["checkout", "--quiet", "main"]);
    let now = gone_without_a_commit(&repo, &seen);
    assert_eq!(now.elsewhere.stash, None);
    assert!(!now.elsewhere.took_nothing_since(&seen.elsewhere));
}

#[test]
fn where_the_way_of_head_is_not_written_nothing_is_said() {
    let (repo, _) = with_an_edit();
    std::fs::remove_dir_all(repo.root.join(".git/logs")).unwrap();
    repo.git(&["config", "core.logAllRefUpdates", "false"]);
    let seen = snapshot(&repo.root).unwrap();
    assert_eq!(seen.elsewhere.head_went, None);
    repo.git(&["checkout", "--quiet", "--", MENU]);
    let now = gone_without_a_commit(&repo, &seen);
    assert!(!now.elsewhere.took_nothing_since(&seen.elsewhere));
}

#[test]
fn a_look_during_which_a_stash_was_made_does_not_say_where_the_edit_went() {
    let (repo, seen) = with_an_edit();
    let stashes = |_: &Path| {
        repo.git(&["stash", "--quiet"]);
        Ok(())
    };
    let (unsteady, ()) = look(&repo.root, stashes).unwrap();
    let unsteady = unsteady.elsewhere;
    assert_eq!(unsteady.head_went, None, "the stash came during the look");
    assert!(!unsteady.took_nothing_since(&seen.elsewhere));

    let now = gone_without_a_commit(&repo, &seen);
    assert!(
        !now.elsewhere.took_nothing_since(&unsteady),
        "an edit seen in that look is not said to be thrown away later"
    );
    let made_at = stash_made_at(&repo);
    time::hold(at(made_at + 10));
    let (steady, ()) = look(&repo.root, |_| Ok(())).unwrap();
    assert_eq!(steady.elsewhere, now.elsewhere, "nothing moved now");
}

fn stash_made_at(repo: &Repo) -> i64 {
    let id = repo.git(&["rev-parse", "refs/stash"]);
    repo.git(&["log", "-1", "--format=%ct", &id])
        .trim()
        .parse()
        .unwrap()
}

fn at(seconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(seconds, 0).unwrap()
}

#[test]
fn a_look_while_the_stash_is_young_does_not_say_where_the_edit_went() {
    let (repo, seen) = with_an_edit();
    repo.git(&["stash", "--quiet"]);
    let made_at = stash_made_at(&repo);
    time::hold(at(made_at));
    let (unsteady, ()) = look(&repo.root, |_| Ok(())).unwrap();
    assert_eq!(
        unsteady.elsewhere.head_went, None,
        "a stash made a moment ago may still be mid-flight"
    );
    assert!(!unsteady.elsewhere.took_nothing_since(&seen.elsewhere));

    time::hold(at(made_at - 30));
    let (skewed, ()) = look(&repo.root, |_| Ok(())).unwrap();
    assert_eq!(
        skewed.elsewhere.head_went, None,
        "a clock behind the stash commit still treats it as young"
    );

    time::hold(at(made_at + 1));
    let (still_young, ()) = look(&repo.root, |_| Ok(())).unwrap();
    assert_eq!(
        still_young.elsewhere.head_went, None,
        "young means strictly under two seconds from the stash committer time"
    );

    time::hold(at(made_at + 2));
    let (steady, ()) = look(&repo.root, |_| Ok(())).unwrap();
    assert!(steady.elsewhere.head_went.is_some());
    assert_eq!(
        steady.elsewhere.stash,
        Some(repo.git(&["rev-parse", "refs/stash"]))
    );
    assert!(
        !steady.elsewhere.took_nothing_since(&seen.elsewhere),
        "the stash is still there"
    );
}

#[test]
fn a_stash_that_gave_an_edit_back_is_known_to_hold_it_since_the_edit() {
    let (repo, seen) = with_an_edit();
    assert!(!seen.elsewhere.holds_since(MENU, 0), "there is no stash");
    repo.git(&["stash", "--quiet"]);
    repo.git(&["stash", "apply", "--quiet"]);
    let made_at = stash_made_at(&repo);
    time::hold(at(made_at + 10));
    let (given_back, ()) = look(&repo.root, |_| Ok(())).unwrap();
    assert_eq!(given_back.files.len(), 1, "the edit is in sight again");

    repo.git(&["checkout", "--quiet", "--", MENU]);
    let (now, ()) = look(&repo.root, |_| Ok(())).unwrap();
    assert!(now.is_clean(), "the edit is out of sight");
    assert!(
        now.elsewhere.took_nothing_since(&given_back.elsewhere),
        "nothing took it in this look"
    );
    let kept = repo.git(&["stash", "show", "-p"]);
    assert!(kept.contains("cappuccino"), "and a copy lies in the stash");
    let stash = &now.elsewhere;
    assert_eq!(stash.stash_holds, [MENU]);
    assert!(stash.holds_since(MENU, made_at - 60), "an edit made before");
    assert!(stash.holds_since(MENU, made_at), "or in the same second");
    assert!(!stash.holds_since(MENU, made_at + 1), "not one made after");
    assert!(
        !stash.holds_since("notes.md", made_at - 60),
        "no other file"
    );

    repo.git(&["stash", "drop", "--quiet"]);
    let (emptied, ()) = look(&repo.root, |_| Ok(())).unwrap();
    assert!(!emptied.elsewhere.holds_since(MENU, made_at - 60));
}

#[test]
fn the_top_of_the_stash_tells_which_files_it_holds_in_every_copy() {
    let (repo, _) = with_an_edit();
    repo.write("notes/new.md", "a cappuccino\n");
    repo.write("kitchen/list.md", "milk\n");
    repo.git(&["add", "kitchen/list.md"]);
    repo.git(&["stash", "push", "--quiet", "--include-untracked"]);
    let whole = snapshot(&repo.root).unwrap().elsewhere;
    assert_eq!(
        whole.stash_holds,
        ["kitchen/list.md", MENU, "notes/new.md"],
        "an edit, a staged new file and one git did not know"
    );

    let copy = repo.base.join("copy");
    let place = copy.to_str().unwrap();
    repo.git(&["worktree", "add", "--quiet", "-b", "copy", place]);
    std::fs::write(copy.join("other.txt"), "aside\n").unwrap();
    git(
        &copy,
        &["stash", "push", "--quiet", "-u", "--", "other.txt"],
    );
    let here = snapshot(&repo.root).unwrap().elsewhere;
    assert_eq!(here.stash_holds, ["other.txt"], "the stash of all copies");
    assert!(
        !here.holds_since(MENU, 0),
        "the top one does not hold the menu"
    );
    let there = snapshot(&copy).unwrap().elsewhere;
    assert_eq!(
        (there.stash, there.stash_holds),
        (here.stash, here.stash_holds)
    );
}

#[test]
fn a_young_stash_is_known_by_its_commit_even_when_refs_are_packed() {
    let (repo, _) = with_an_edit();
    repo.git(&["stash", "--quiet"]);
    let made_at = stash_made_at(&repo);
    repo.git(&["pack-refs", "--all"]);
    assert!(
        !repo.root.join(".git/refs/stash").exists(),
        "the stash lives in packed-refs only"
    );
    time::hold(at(made_at + 1));
    let (unsteady, ()) = look(&repo.root, |_| Ok(())).unwrap();
    assert_eq!(unsteady.elsewhere.head_went, None);
    time::hold(at(made_at + 2));
    let (steady, ()) = look(&repo.root, |_| Ok(())).unwrap();
    assert!(steady.elsewhere.head_went.is_some());
    assert!(steady.elsewhere.stash.is_some());
}

#[test]
fn a_look_while_git_writes_the_files_does_not_say_where_the_edit_went() {
    let (repo, seen) = with_an_edit();
    let lock = repo.root.join(".git/index.lock");
    let begins = |_: &Path| std::fs::write(&lock, "").map_err(GitError::from);
    let (unsteady, ()) = look(&repo.root, begins).unwrap();
    let unsteady = unsteady.elsewhere;
    assert_eq!(
        unsteady.head_went, None,
        "git is in the middle of a command"
    );
    assert_eq!(unsteady.stash, seen.elsewhere.stash);

    std::fs::remove_file(&lock).unwrap();
    let (steady, ()) = look(&repo.root, |_| Ok(())).unwrap();
    assert_eq!(steady.elsewhere, seen.elsewhere);
    assert!(steady.elsewhere.took_nothing_since(&seen.elsewhere));
}

#[test]
fn a_look_during_which_head_moved_does_not_say_where_the_edit_went() {
    let (repo, seen) = with_an_edit();
    let commits = |_: &Path| {
        repo.git(&["commit", "--quiet", "--allow-empty", "-m", "meanwhile"]);
        Ok(())
    };
    let (unsteady, ()) = look(&repo.root, commits).unwrap();
    assert_eq!(unsteady.elsewhere.head_went, None, "HEAD went on meanwhile");
    assert_eq!(unsteady.elsewhere.stash, seen.elsewhere.stash);
}

#[test]
fn a_copy_is_unsteady_by_its_own_lock_and_not_by_that_of_the_main_folder() {
    let (repo, _) = with_an_edit();
    let copy = repo.base.join("copy");
    let place = copy.to_str().unwrap();
    repo.git(&["worktree", "add", "--quiet", "-b", "copy", place]);
    let steady = snapshot(&copy).unwrap().elsewhere;
    assert!(steady.head_went.is_some());

    let of_the_main = repo.root.join(".git/index.lock");
    std::fs::write(&of_the_main, "").unwrap();
    let (seen, ()) = look(&copy, |_| Ok(())).unwrap();
    assert_eq!(seen.elsewhere, steady, "git writes in another folder");

    let own = repo.root.join(".git/worktrees/copy/index.lock");
    std::fs::write(&own, "").unwrap();
    let (seen, ()) = look(&copy, |_| Ok(())).unwrap();
    assert_eq!(seen.elsewhere.head_went, None, "git writes in this copy");
}
