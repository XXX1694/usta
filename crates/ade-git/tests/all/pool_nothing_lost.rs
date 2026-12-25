use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::time::Duration;

use ade_git::{Checkpoints, Collected, Fate, GitError, Holders, OnlyHere, Pool, Slot};

use crate::support::{self, Repo};

const NOW: Duration = Duration::ZERO;

fn nobody() -> Holders {
    Holders::now(Vec::new())
}

fn project(ignored: &str) -> Repo {
    let repo = Repo::new();
    repo.write(".gitignore", ignored);
    repo.write("shared.txt", "base\n");
    repo.commit_all("project");
    repo
}

fn pool(repo: &Repo, most: u8) -> Pool {
    Pool::new(&repo.root, &repo.base.join("slots"), most).unwrap()
}

fn left(pool: &Pool) -> Slot {
    let slot = pool.acquire("session-a", "usta/a", "main", &[]).unwrap();
    pool.release(slot.index, "session-a").unwrap();
    slot
}

fn found(pool: &Pool) -> OnlyHere {
    pool.only_here(1, |_| {}).unwrap()
}

fn shown(pool: &Pool) -> Vec<String> {
    found(pool).found.into_iter().map(|own| own.path).collect()
}

fn read(root: &Path, path: &str) -> String {
    fs::read_to_string(root.join(path)).unwrap_or_else(|error| format!("lost: {error}"))
}

fn is_not_taken_again(repo: &Repo, pool: &Pool) {
    let next = pool.acquire("session-b", "usta/b", "main", &[]).unwrap();
    assert_eq!(next.index, 2, "another worktree, the first one stays");
    pool.release(2, "session-b").unwrap();
    let small = Pool::new(&repo.root, &repo.base.join("slots"), 1).unwrap();
    support::write(&next.path, "shared.txt", b"edited\n");
    let refused = small.acquire("session-c", "usta/c", "main", &[]);
    assert!(
        matches!(refused, Err(GitError::PoolKeeps)),
        "the person is told why none is free: {refused:?}"
    );
    let back = pool.reacquire(1, "session-d", "usta/b", "main");
    assert!(matches!(back, Err(GitError::SlotKeeps(1))), "{back:?}");
}

#[test]
fn a_worktree_whose_own_gitignore_hides_files_is_not_taken_again() {
    for place in ["", "web/"] {
        let repo = Repo::new();
        repo.write("shared.txt", "base\n");
        repo.commit_all("project");
        let pool = pool(&repo, 4);
        let slot = left(&pool);
        let (key, notes) = (format!("{place}.env"), format!("{place}data/notes.txt"));
        let hides = format!("{place}.gitignore");
        support::write(&slot.path, &hides, b".env\n/data/\n");
        support::write(&slot.path, &key, b"KEY=only here\n");
        support::write(&slot.path, &notes, b"an hour of work\n");

        is_not_taken_again(&repo, &pool);

        assert_eq!(read(&slot.path, &key), "KEY=only here\n");
        assert_eq!(read(&slot.path, &notes), "an hour of work\n");
    }
}

#[test]
fn a_new_gitignore_that_hides_only_a_build_holds_nothing_up() {
    let repo = project("*.log\n");
    let pool = pool(&repo, 4);
    let slot = left(&pool);
    support::write(&slot.path, "web/.gitignore", b"node_modules/\n");
    support::write(&slot.path, "web/node_modules/left/index.js", b"fetched\n");
    let next = pool.acquire("session-b", "usta/b", "main", &[]).unwrap();
    assert_eq!(next.index, 1);
}

#[test]
fn a_worktree_is_not_taken_again_where_the_next_branch_brings_the_same_file() {
    let repo = project("config/local.json\n");
    let pool = pool(&repo, 4);
    let slot = left(&pool);
    support::write(&slot.path, "config/local.json", b"my own key\n");
    repo.write(".gitignore", "*.log\n");
    repo.write("config/local.json", "from the team\n");
    repo.commit_all("the team keeps it now");

    is_not_taken_again(&repo, &pool);

    assert_eq!(read(&slot.path, "config/local.json"), "my own key\n");
}

#[test]
fn a_worktree_with_a_hidden_edit_is_not_taken_again_and_says_so() {
    for flag in ["--assume-unchanged", "--skip-worktree"] {
        let repo = project("*.log\n");
        let pool = pool(&repo, 4);
        let slot = left(&pool);
        assert!(!pool.slots().unwrap()[0].hides_edits);
        support::git(&slot.path, &["update-index", flag, "shared.txt"]);
        support::write(&slot.path, "shared.txt", b"my own port\n");

        is_not_taken_again(&repo, &pool);

        assert_eq!(read(&slot.path, "shared.txt"), "my own port\n", "{flag}");
        assert!(pool.slots().unwrap()[0].hides_edits, "{flag}");
    }
}

#[test]
fn a_name_of_a_build_means_nothing_inside_a_folder_of_a_person() {
    for (own, ignored) in [
        ("data/out/results.csv", "/data/\n"),
        ("notes/build/plan.md", "/notes/\n"),
        ("research/vendor/prices.csv", "/research/\n"),
        ("books/target/2027.txt", "/books/\n"),
    ] {
        let repo = project(ignored);
        let pool = pool(&repo, 4);
        let slot = left(&pool);
        support::write(&slot.path, own, b"an hour of work\n");
        assert_eq!(shown(&pool), [own]);
        let collected = pool.collect(&nobody(), NOW).unwrap();
        assert_eq!(collected.kept_files, [1], "{own}");
        assert_eq!(read(&slot.path, own), "an hour of work\n");
    }
}

#[test]
fn what_is_moved_out_takes_every_folder_of_the_person_along() {
    let repo = project("/data/\n");
    let pool = pool(&repo, 4);
    let slot = left(&pool);
    support::write(&slot.path, "data/readme.txt", b"mine\n");
    support::write(&slot.path, "data/out/results.csv", b"mine\n");
    support::write(&slot.path, "data/tool/node_modules/x.js", b"fetched\n");
    let place = pool
        .remove(1, &nobody(), (&found(&pool), Fate::MovedOut))
        .unwrap()
        .unwrap();
    assert_eq!(read(&place, "data/readme.txt"), "mine\n");
    assert_eq!(read(&place, "data/out/results.csv"), "mine\n");
    assert!(!place.join("data/tool").exists());
}

#[test]
fn a_folder_that_lost_its_git_entry_is_shown_and_not_deleted() {
    let repo = project(".env*\n");
    let pool = pool(&repo, 4);
    let slot = left(&pool);
    support::write(&slot.path, ".env.local", b"KEY=only here\n");
    support::write(&slot.path, "notes.txt", b"an hour of work\n");
    fs::remove_file(slot.path.join(".git")).unwrap();

    let collected = pool.collect(&nobody(), NOW).unwrap();

    assert_eq!(
        collected,
        Collected {
            kept_files: vec![1],
            ..Collected::default()
        }
    );
    let seen = found(&pool);
    assert_eq!(shown(&pool), [".env.local", "notes.txt"]);
    let place = pool
        .remove(1, &nobody(), (&seen, Fate::MovedOut))
        .unwrap()
        .unwrap();
    assert_eq!(read(&place, "notes.txt"), "an hour of work\n");
    assert!(!slot.path.exists());
}

#[test]
fn a_folder_without_git_that_holds_only_what_the_project_has_goes() {
    let repo = project("*.log\n");
    let pool = pool(&repo, 4);
    let slot = left(&pool);
    fs::remove_file(slot.path.join(".git")).unwrap();
    assert_eq!(pool.collect(&nobody(), NOW).unwrap().removed, [1]);
    assert!(!slot.path.exists());
}

#[test]
fn out_and_vendor_are_a_build_only_beside_a_sign_of_their_tool() {
    for (folder, sign) in [
        ("vendor", "composer.json"),
        ("vendor", "go.mod"),
        ("vendor", "Gemfile"),
        ("out", "next.config.mjs"),
        ("out", "app.json"),
    ] {
        for is_there in [false, true] {
            let repo = project("vendor/\nout/\n");
            if is_there {
                repo.write(&format!("web/{sign}"), "{}\n");
            }
            repo.write("web/index.txt", "tracked\n");
            repo.commit_all("web");
            let pool = pool(&repo, 4);
            let slot = left(&pool);
            let own = format!("web/{folder}/report.pdf");
            support::write(&slot.path, &own, b"an hour of work\n");
            let seen = found(&pool);
            assert_eq!(seen.is_empty(), is_there, "{own} beside {sign}");
            let builds: &[String] = &[format!("web/{folder}")];
            assert_eq!(seen.builds == builds, is_there, "{:?}", seen.builds);
        }
    }
}

#[test]
fn a_repository_with_work_inside_a_build_holds_the_worktree() {
    let repo = project("node_modules/\nbuild/\n");
    let pool = pool(&repo, 4);
    let slot = left(&pool);
    let fork = slot.path.join("node_modules/@team/fork");
    fs::create_dir_all(&fork).unwrap();
    support::git(&fork, &["init", "--quiet"]);
    support::write(&fork, "work.txt", b"not committed\n");
    support::write(&slot.path, "node_modules/left/index.js", b"fetched\n");
    support::write(&slot.path, "build/app", b"made\n");

    let seen = found(&pool);
    assert_eq!(shown(&pool), ["node_modules/@team/fork"]);
    assert_eq!(seen.builds, ["build", "node_modules"]);
    assert_eq!(pool.collect(&nobody(), NOW).unwrap().kept_files, [1]);

    support::git(&fork, &["add", "-A"]);
    support::git(&fork, &["commit", "--quiet", "-m", "only here"]);
    assert_eq!(shown(&pool), ["node_modules/@team/fork"], "nobody has it");

    let far = repo.base.join("far.git");
    let bare = ["clone", "--quiet", "--bare", fork.to_str().unwrap()];
    support::git(&repo.base, &[&bare[..], &[far.to_str().unwrap()]].concat());
    fs::remove_dir_all(&fork).unwrap();
    let clone = ["clone", "--quiet", far.to_str().unwrap()];
    support::git(
        &repo.base,
        &[&clone[..], &[fork.to_str().unwrap()]].concat(),
    );
    assert!(found(&pool).is_empty(), "a fetched one is fetched again");
}

#[test]
fn a_repository_of_a_person_moves_whole_with_its_builds() {
    let repo = project("/data/\n");
    let pool = pool(&repo, 4);
    let slot = left(&pool);
    let nested = slot.path.join("data/tool");
    fs::create_dir_all(&nested).unwrap();
    support::git(&nested, &["init", "--quiet"]);
    support::write(&nested, "build/plan.md", b"tracked in there\n");
    support::write(&nested, "node_modules/x.js", b"tracked too\n");
    support::git(&nested, &["add", "-A"]);
    support::git(&nested, &["commit", "--quiet", "-m", "everything"]);
    let place = pool
        .remove(1, &nobody(), (&found(&pool), Fate::MovedOut))
        .unwrap()
        .unwrap();
    let moved = place.join("data/tool");
    assert_eq!(support::git(&moved, &["status", "--porcelain"]), "");
    assert_eq!(read(&moved, "build/plan.md"), "tracked in there\n");
    assert_eq!(read(&moved, "node_modules/x.js"), "tracked too\n");
}

#[test]
fn a_folder_nobody_can_read_belongs_to_somebody() {
    let repo = project("/data/\n");
    let pool = pool(&repo, 4);
    let slot = left(&pool);
    support::write(&slot.path, "data/closed/key.txt", b"mine\n");
    let closed = slot.path.join("data/closed");
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o000)).unwrap();
    let listed = shown(&pool);
    let collected = pool.collect(&nobody(), NOW);
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(listed, ["data/closed"]);
    assert_eq!(collected.unwrap().kept_files, [1]);
    assert_eq!(read(&closed, "key.txt"), "mine\n");
}

#[test]
fn the_points_to_go_back_to_outlive_the_worktree() {
    let repo = project("*.log\n");
    let pool = pool(&repo, 4);
    let slot = left(&pool);
    support::write(&slot.path, "draft.txt", b"an hour of work\n");
    let points = Checkpoints::of(&slot.path, "session-a").unwrap();
    let point = points.take("Before the change").unwrap();
    drop(points);
    fs::remove_file(slot.path.join("draft.txt")).unwrap();

    assert_eq!(pool.collect(&nobody(), NOW).unwrap().removed, [1]);

    let kept = Checkpoints::of(&repo.root, "session-a").unwrap();
    let listed = kept.list().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, point.id);
    assert!(support::files_of_point(&repo, "session-a", &point.id).contains("draft.txt"));
    kept.take("The project goes on").unwrap();
    assert_eq!(kept.list().unwrap().len(), 2);
}

fn fetched(repo: &Repo, from: &Repo, place: &Path, options: &[&str]) {
    fs::create_dir_all(place.parent().unwrap()).unwrap();
    let ends = [from.root.to_str().unwrap(), place.to_str().unwrap()];
    let clone = [&["clone", "--quiet"], options, &ends].concat();
    support::git(&repo.base, &clone);
}

#[test]
fn a_fork_is_found_in_a_build_at_every_depth() {
    let repo = project("/data/\n");
    let pool = pool(&repo, 4);
    let slot = left(&pool);
    let fork = slot.path.join("data/site/node_modules/@team/fork");
    fs::create_dir_all(&fork).unwrap();
    support::git(&fork, &["init", "--quiet"]);
    support::write(&fork, "work.txt", b"not committed\n");
    support::write(&slot.path, "data/site/node_modules/x.js", b"fetched\n");

    assert_eq!(shown(&pool), ["data/site/node_modules/@team/fork"]);
    assert_eq!(pool.collect(&nobody(), NOW).unwrap().kept_files, [1]);
    let seen = found(&pool);
    let place = pool
        .remove(1, &nobody(), (&seen, Fate::MovedOut))
        .unwrap()
        .unwrap();
    let moved = place.join("data/site/node_modules/@team/fork");
    assert_eq!(read(&moved, "work.txt"), "not committed\n");
    assert!(!place.join("data/site/node_modules/x.js").exists());
}

#[test]
fn a_repository_fetched_at_a_tag_is_nobodys_work() {
    let library = Repo::new();
    library.git(&["checkout", "--quiet", "-b", "release"]);
    library.write("release.txt", "1\n");
    library.commit_all("release");
    library.git(&["tag", "v1"]);
    library.git(&["checkout", "--quiet", "main"]);
    library.git(&["branch", "--quiet", "-D", "release"]);
    for folder in [".terraform/modules/net", ".build/checkouts/lib"] {
        let repo = project(".terraform/\n.build/\n");
        let pool = pool(&repo, 4);
        let slot = left(&pool);
        let place = slot.path.join(folder);
        fetched(&repo, &library, &place, &["--branch", "v1"]);
        assert!(found(&pool).is_empty(), "{folder}: {:?}", found(&pool));
        assert_eq!(pool.collect(&nobody(), NOW).unwrap().removed, [1]);
    }
}

#[test]
fn work_on_another_branch_of_a_fork_counts_too() {
    let library = Repo::new();
    let repo = project("node_modules/\n");
    let pool = pool(&repo, 4);
    let slot = left(&pool);
    let fork = slot.path.join("node_modules/fork");
    fetched(&repo, &library, &fork, &[]);
    assert!(found(&pool).is_empty());
    support::git(&fork, &["checkout", "--quiet", "-b", "aside"]);
    support::write(&fork, "work.txt", b"an hour of work\n");
    support::git(&fork, &["add", "-A"]);
    support::git(&fork, &["commit", "--quiet", "-m", "only here"]);
    support::git(&fork, &["checkout", "--quiet", "main"]);
    assert_eq!(shown(&pool), ["node_modules/fork"]);
}

#[test]
fn a_tag_a_person_made_does_not_make_his_commit_known_elsewhere() {
    let library = Repo::new();
    let repo = project("node_modules/\n");
    let pool = pool(&repo, 4);
    let slot = left(&pool);
    let fork = slot.path.join("node_modules/fork");
    fetched(&repo, &library, &fork, &[]);
    support::write(&fork, "work.txt", b"an hour of work\n");
    support::git(&fork, &["add", "-A"]);
    support::git(&fork, &["commit", "--quiet", "-m", "only here"]);
    support::git(&fork, &["tag", "mine-1"]);
    assert_eq!(shown(&pool), ["node_modules/fork"]);
}

#[test]
fn a_session_comes_back_to_its_own_hidden_edit() {
    let repo = project("*.log\n");
    let pool = pool(&repo, 4);
    let slot = pool.acquire("session-a", "usta/a", "main", &[]).unwrap();
    support::git(
        &slot.path,
        &["update-index", "--skip-worktree", "shared.txt"],
    );
    support::write(&slot.path, "shared.txt", b"my own port\n");

    assert_eq!(pool.settle(&nobody()).unwrap(), Vec::<u8>::new());

    let back = pool.reacquire(1, "session-a", "usta/a", "main").unwrap();
    assert_eq!(back.holder.as_deref(), Some("session-a"));
    assert_eq!(read(&slot.path, "shared.txt"), "my own port\n");
    assert_eq!(pool.collect(&nobody(), NOW).unwrap().kept_dirty, [1]);
}

#[test]
fn a_copy_with_a_loose_env_is_not_reused() {
    let repo = project("target/\n");
    let pool = pool(&repo, 4);
    let slot = left(&pool);
    support::write(&slot.path, ".env", b"KEY=USTA_LEAK_7f3a9c\n");
    is_not_taken_again(&repo, &pool);
    assert_eq!(read(&slot.path, ".env"), "KEY=USTA_LEAK_7f3a9c\n");
}
