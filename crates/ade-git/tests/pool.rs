#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::fs;
use std::path::Path;
use std::process::Command;

use ade_git::{GitError, Pool, cache_env, ignored_directories, snapshot};
use support::Repo;

fn project() -> Repo {
    let repo = Repo::new();
    repo.write(".gitignore", "target/\ncache/\n*.log\n");
    repo.write("src/lib.txt", "library\n");
    repo.commit_all("project");
    repo
}

fn pool(repo: &Repo, max_slots: u8) -> Pool {
    Pool::new(&repo.root, &repo.base.join("slots"), max_slots).unwrap()
}

fn volume(path: &Path) -> Option<(String, String)> {
    let output = Command::new("/bin/df").arg("-Y").arg(path).output().ok()?;
    let table = String::from_utf8_lossy(&output.stdout).into_owned();
    let mut fields = table.lines().nth(1)?.split_whitespace();
    Some((fields.next()?.to_owned(), fields.next()?.to_owned()))
}

fn clones_between(from: &Path, to: &Path) -> bool {
    match (volume(from), volume(to)) {
        (Some(from), Some(to)) => from == to && from.1 == "apfs",
        _ => false,
    }
}

#[test]
fn the_pool_home_is_named_after_the_project_and_stable() {
    let repo = project();
    let linked = repo.worktree("linked", "side");

    let first = pool(&repo, 2);
    let second = Pool::new(&linked, &repo.base.join("slots"), 9).unwrap();

    assert_eq!(first.home(), second.home());
    assert_eq!(first.home().parent().unwrap(), repo.base.join("slots"));
    let name = first.home().file_name().unwrap().to_str().unwrap();
    let (prefix, hash) = name.rsplit_once('-').unwrap();
    assert_eq!(prefix, "work");
    assert!(hash.len() == 8 && hash.chars().all(|letter| letter.is_ascii_hexdigit()));
    assert!(first.slots().unwrap().is_empty());
    assert!(Pool::new(&repo.base, &repo.base.join("slots"), 2).is_err());
}

#[test]
fn slots_are_created_in_order_until_the_pool_is_full() {
    let repo = project();
    let pool = pool(&repo, 2);

    let first = pool.acquire("session-a", "usta/a", "main", &[]).unwrap();
    let second = pool.acquire("session-b", "usta/b", "main", &[]).unwrap();
    let third = pool.acquire("session-c", "usta/c", "main", &[]);

    assert_eq!((first.index, second.index), (1, 2));
    assert_eq!(first.path, pool.home().join("slot-1"));
    assert_eq!(second.path, pool.home().join("slot-2"));
    assert_eq!(first.branch.as_deref(), Some("usta/a"));
    assert_eq!(first.holder.as_deref(), Some("session-a"));
    assert!(!first.dirty);
    assert_eq!(first.ahead, 0);
    assert!(matches!(third, Err(GitError::PoolFull)));
    assert_eq!(pool.slots().unwrap(), [first.clone(), second]);
    assert_eq!(
        fs::read_to_string(first.path.join("src/lib.txt")).unwrap(),
        "library\n"
    );
    assert_eq!(
        snapshot(&first.path).unwrap().branch.as_deref(),
        Some("usta/a")
    );
    let lease: String = fs::read_to_string(pool.home().join("slot-1.lease")).unwrap();
    assert!(
        lease.contains("\"holder\": \"session-a\"") && lease.contains("\"branch\": \"usta/a\"")
    );
    assert!(!repo.path("slot-1").exists());
    assert_eq!(
        snapshot(&repo.root).unwrap().branch.as_deref(),
        Some("main")
    );
}

#[test]
fn a_holder_gets_its_own_slot_back() {
    let repo = project();
    let pool = pool(&repo, 2);
    let first = pool.acquire("session-a", "usta/a", "main", &[]).unwrap();
    support::write(&first.path, "work in progress.txt", b"unsaved\n");

    let again = pool
        .acquire("session-a", "usta/other", "main", &[])
        .unwrap();

    assert_eq!(again.index, 1);
    assert_eq!(again.branch.as_deref(), Some("usta/a"));
    assert!(again.dirty);
    assert!(first.path.join("work in progress.txt").exists());
    assert_eq!(pool.slots().unwrap().len(), 1);
}

#[test]
fn a_released_slot_is_recycled_with_its_caches_but_without_its_leftovers() {
    let repo = project();
    let pool = pool(&repo, 2);
    let first = pool.acquire("session-a", "usta/a", "main", &[]).unwrap();
    support::write(
        &first.path,
        "target/warm/cache.bin",
        b"expensive build output",
    );
    support::write(&first.path, "debug.log", b"ignored log\n");
    support::write(&first.path, "leftover.txt", b"forgotten\n");
    support::write(&first.path, "tmp/deep/leftover.txt", b"forgotten too\n");
    assert!(!pool.recyclable(1, "main").unwrap());

    assert!(!pool.release(1, "someone-else").unwrap());
    assert!(pool.release(1, "session-a").unwrap());
    assert!(pool.recyclable(1, "main").unwrap());
    assert_eq!(pool.slots().unwrap()[0].holder, None);
    repo.write("src/new.txt", "arrived on main meanwhile\n");
    repo.commit_all("main moves on");
    let reused = pool.acquire("session-b", "usta/b", "main", &[]).unwrap();

    assert_eq!((reused.index, &reused.path), (1, &first.path));
    assert_eq!(reused.branch.as_deref(), Some("usta/b"));
    assert_eq!(reused.holder.as_deref(), Some("session-b"));
    assert!(!reused.dirty);
    assert_eq!(pool.slots().unwrap().len(), 1);
    assert_eq!(
        fs::read(first.path.join("target/warm/cache.bin")).unwrap(),
        b"expensive build output"
    );
    assert!(first.path.join("debug.log").exists());
    assert!(!first.path.join("leftover.txt").exists());
    assert!(!first.path.join("tmp").exists());
    assert!(first.path.join("src/new.txt").exists());
    let shelf = repo.path(".git/worktrees/slot-1/usta/reverted");
    let saved: Vec<_> = fs::read_dir(shelf)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(saved.len(), 1);
    support::git(&first.path, &["apply", saved[0].to_str().unwrap()]);
    assert_eq!(
        fs::read_to_string(first.path.join("tmp/deep/leftover.txt")).unwrap(),
        "forgotten too\n"
    );
}

#[test]
fn slots_with_edits_or_unmerged_commits_are_not_recycled() {
    let repo = project();
    let pool = pool(&repo, 3);
    let edited = pool.acquire("session-a", "usta/a", "main", &[]).unwrap();
    let ahead = pool.acquire("session-b", "usta/b", "main", &[]).unwrap();
    support::write(&edited.path, "src/lib.txt", b"edited library\n");
    support::write(&ahead.path, "src/feature.txt", b"feature\n");
    support::git(&ahead.path, &["add", "-A"]);
    support::git(&ahead.path, &["commit", "--quiet", "-m", "feature"]);
    pool.release(1, "session-a").unwrap();
    pool.release(2, "session-b").unwrap();

    assert!(!pool.recyclable(1, "main").unwrap());
    assert!(!pool.recyclable(2, "main").unwrap());
    let listed = pool.slots().unwrap();
    assert_eq!((listed[0].dirty, listed[0].ahead), (true, 0));
    assert_eq!((listed[1].dirty, listed[1].ahead), (false, 1));
    let third = pool.acquire("session-c", "usta/c", "main", &[]).unwrap();

    assert_eq!(third.index, 3);
    assert_eq!(
        fs::read_to_string(edited.path.join("src/lib.txt")).unwrap(),
        "edited library\n"
    );
    assert!(matches!(
        pool.acquire("session-d", "usta/d", "main", &[]),
        Err(GitError::PoolFull)
    ));
    assert!(pool.recyclable(2, "usta/b").unwrap());
    assert!(matches!(
        pool.recyclable(4, "main"),
        Err(GitError::NoSuchSlot(4))
    ));
    assert!(matches!(
        pool.release(4, "session-a"),
        Err(GitError::NoSuchSlot(4))
    ));
}

#[test]
fn an_existing_branch_is_checked_out_as_it_is() {
    let repo = project();
    repo.git(&["switch", "--quiet", "-c", "resumed"]);
    repo.write("src/resumed.txt", "earlier work\n");
    repo.commit_all("earlier work");
    repo.git(&["switch", "--quiet", "main"]);
    let pool = pool(&repo, 1);

    let created = pool.acquire("session-a", "resumed", "main", &[]).unwrap();
    assert_eq!(
        (created.branch.as_deref(), created.ahead),
        (Some("resumed"), 1)
    );
    support::git(&created.path, &["switch", "--quiet", "--detach", "main"]);
    pool.release(1, "session-a").unwrap();
    let recycled = pool.acquire("session-b", "resumed", "main", &[]).unwrap();

    assert_eq!((recycled.index, recycled.ahead), (1, 1));
    assert_eq!(recycled.branch.as_deref(), Some("resumed"));
    assert!(recycled.path.join("src/resumed.txt").exists());
}

#[test]
fn unusable_branch_names_are_refused_before_anything_is_created() {
    let repo = project();
    let pool = pool(&repo, 2);

    for name in ["", "-b", "two..dots", "with space", "@{-1}", "ends.lock"] {
        assert!(
            matches!(
                pool.acquire("session-a", name, "main", &[]),
                Err(GitError::InvalidName(_))
            ),
            "{name}"
        );
    }
    assert!(matches!(
        pool.acquire("session-a", "fine", "--upload-pack=x", &[]),
        Err(GitError::InvalidName(_))
    ));
    assert!(
        pool.acquire("session-a", "fine", "no-such-base", &[])
            .is_err()
    );
    assert!(pool.slots().unwrap().is_empty());
    assert!(!pool.home().join("slot-1").exists());
}

#[test]
fn ignored_folders_of_the_main_worktree_seed_a_new_slot() {
    let repo = project();
    repo.write("target/debug/artifact.bin", "compiled");
    repo.write("cache/index", "cached");
    repo.write("debug.log", "a file, not a folder");
    repo.write("docs/guide.txt", "untracked but not ignored\n");
    let pool = pool(&repo, 1);
    let seed: Vec<String> = [
        "target",
        "missing",
        "../outside",
        "src",
        "docs",
        "debug.log",
        "/etc",
    ]
    .map(str::to_owned)
    .to_vec();

    let slot = pool.acquire("session-a", "usta/a", "main", &seed).unwrap();

    assert!(!slot.path.join("cache").exists());
    assert!(!slot.path.join("docs").exists());
    assert!(!slot.path.join("debug.log").exists());
    assert!(!slot.dirty);
    if clones_between(&repo.root, pool.home()) {
        assert_eq!(
            fs::read_to_string(slot.path.join("target/debug/artifact.bin")).unwrap(),
            "compiled"
        );
    } else {
        assert!(!slot.path.join("target").exists());
    }
    assert_eq!(repo.read("target/debug/artifact.bin"), "compiled");
}

#[test]
fn ignored_top_level_folders_are_listed_for_seeding() {
    let repo = project();
    repo.write("target/debug/artifact.bin", "compiled");
    repo.write("cache/index", "cached");
    repo.write("src/target/nested.bin", "nested");
    repo.write("debug.log", "a file");
    repo.write("docs/guide.txt", "not ignored\n");

    assert_eq!(
        ignored_directories(&repo.root).unwrap(),
        ["cache", "target"]
    );
}

#[test]
fn usage_grows_with_what_is_written_into_a_slot() {
    let repo = project();
    let pool = pool(&repo, 1);
    let slot = pool.acquire("session-a", "usta/a", "main", &[]).unwrap();
    let before = pool.usage(1).unwrap();

    support::write(&slot.path, "target/big.bin", &vec![7u8; 1024 * 1024]);

    let after = pool.usage(1).unwrap();
    assert!(before > 0);
    assert!(after >= before + 1024 * 1024, "{before} -> {after}");
    assert!(matches!(pool.usage(2), Err(GitError::NoSuchSlot(2))));
}

#[test]
fn shared_package_caches_point_at_the_environment_or_the_user_home() {
    let home = Path::new("/Users/someone");

    let env = cache_env(home);

    let names: Vec<_> = env.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["PUB_CACHE", "GRADLE_USER_HOME"]);
    for ((name, value), folder) in env.iter().zip([".pub-cache", ".gradle"]) {
        let expected = std::env::var(name)
            .ok()
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| format!("/Users/someone/{folder}"));
        assert_eq!(value, &expected);
    }
}

#[cfg(unix)]
#[test]
fn an_edit_made_while_a_free_slot_is_recycled_is_backed_up() {
    use std::os::unix::fs::PermissionsExt;

    let repo = project();
    let origin = repo.base.join("origin.git");
    let origin = origin.to_str().unwrap();
    support::git(&repo.base, &["init", "--quiet", "--bare", origin]);
    repo.git(&["remote", "add", "origin", origin]);
    repo.git(&["push", "--quiet", "origin", "main"]);
    let pool = pool(&repo, 1);
    let slot = pool.acquire("session-a", "usta/a", "main", &[]).unwrap();
    pool.release(slot.index, "session-a").unwrap();
    let edited = slot.path.join("src/lib.txt");
    let script = repo.base.join("upload-pack");
    fs::write(
        &script,
        format!(
            "#!/bin/sh\necho 'typed during the fetch' > '{}'\nexec git-upload-pack \"$@\"\n",
            edited.display()
        ),
    )
    .unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    repo.git(&[
        "config",
        "remote.origin.uploadpack",
        script.to_str().unwrap(),
    ]);

    pool.acquire("session-b", "usta/b", "main", &[]).unwrap();

    assert_eq!(fs::read_to_string(&edited).unwrap(), "library\n");
    let backups = repo.root.join(".git/worktrees/slot-1/usta/reverted");
    let patches: Vec<String> = fs::read_dir(backups)
        .expect("a backup folder")
        .map(|entry| fs::read_to_string(entry.unwrap().path()).unwrap())
        .collect();
    assert_eq!(patches.len(), 1);
    assert!(
        patches[0].contains("+typed during the fetch"),
        "{}",
        patches[0]
    );
}
