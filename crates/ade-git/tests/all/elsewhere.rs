use ade_git::{Snapshot, snapshot};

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
