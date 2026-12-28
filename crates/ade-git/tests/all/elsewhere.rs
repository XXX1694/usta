use std::path::Path;

use ade_git::{GitError, Snapshot, look, snapshot};

use crate::support::Repo;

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
    let (steady, ()) = look(&repo.root, |_| Ok(())).unwrap();
    assert_eq!(steady.elsewhere, now.elsewhere, "nothing moved now");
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
