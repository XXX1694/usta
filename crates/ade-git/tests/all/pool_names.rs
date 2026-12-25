use crate::support::Repo;
use ade_git::{Pool, Slot};

fn pool(repo: &Repo) -> Pool {
    Pool::new(&repo.root, &repo.base.join("slots"), 2).unwrap()
}

fn somebody_takes(repo: &Repo, branch: &str) -> String {
    repo.git(&["switch", "--quiet", "-c", branch]);
    repo.write("somebody.txt", "of somebody else\n");
    let made = repo.commit_all("somebody");
    repo.git(&["switch", "--quiet", "main"]);
    made
}

fn new(pool: &Pool, holder: &str) -> Slot {
    pool.acquire_new(holder, "task/dec-24", ("main", None), &[])
        .unwrap()
}

#[test]
fn a_name_of_usta_never_lands_on_a_branch_of_somebody() {
    let repo = Repo::new();
    let pool = pool(&repo);
    let taken = somebody_takes(&repo, "task/dec-24");

    let first = new(&pool, "session-a");
    let second = new(&pool, "session-b");

    assert_eq!(first.branch.as_deref(), Some("task/dec-24-2"));
    assert_eq!(second.branch.as_deref(), Some("task/dec-24-3"));
    assert!(!first.path.join("somebody.txt").exists());
    let tip = repo.git(&["rev-parse", "--short=7", "task/dec-24"]);
    assert_eq!(tip, taken);
}

#[test]
fn a_worktree_used_again_gets_a_new_branch_too() {
    let repo = Repo::new();
    let pool = pool(&repo);
    let first = new(&pool, "session-a");
    pool.release(first.index, "session-a").unwrap();
    let taken = somebody_takes(&repo, "task/dec-24-2");

    let again = new(&pool, "session-b");

    assert_eq!(again.path, first.path);
    assert_eq!(again.branch.as_deref(), Some("task/dec-24-3"));
    assert!(!again.path.join("somebody.txt").exists());
    assert_eq!(
        repo.git(&["rev-parse", "--short=7", "task/dec-24-2"]),
        taken
    );
}

#[test]
fn a_name_the_person_wrote_opens_the_branch_that_is_there() {
    let repo = Repo::new();
    somebody_takes(&repo, "feature");
    let slot = pool(&repo)
        .acquire("session-a", "feature", "main", &[])
        .unwrap();
    assert_eq!(slot.branch.as_deref(), Some("feature"));
    assert!(slot.path.join("somebody.txt").exists());
}

#[test]
fn a_copy_with_a_loose_env_is_not_reused() {
    let repo = Repo::new();
    repo.write("shared.txt", "base\n");
    repo.commit_all("project");
    let pool = Pool::new(&repo.root, &repo.base.join("slots"), 4).unwrap();
    let slot = pool.acquire("session-a", "usta/a", "main", &[]).unwrap();
    pool.release(slot.index, "session-a").unwrap();
    let env = slot.path.join(".env");
    std::fs::write(&env, "KEY=USTA_LEAK_7f3a9c\n").unwrap();

    let next = pool.acquire("session-b", "usta/b", "main", &[]).unwrap();
    assert_ne!(next.index, slot.index);
    let kept = std::fs::read_to_string(&env).unwrap();
    assert_eq!(kept, "KEY=USTA_LEAK_7f3a9c\n");
}
