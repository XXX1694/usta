use std::fs;
use std::os::unix::fs::symlink;

use ade_git::{INCLUDE_LIST, WhyLeftOut};

use crate::support::include::{
    LEAK, given, given_again, is_clean, left, mode, nobody_since_long, pool, project, read,
    set_mode,
};
use crate::support::{self};

#[test]
fn a_worktree_given_out_again_gets_them_too() {
    let repo = project(".env\n");
    repo.write(".env", "KEY=1\n");
    let pool = pool(&repo, 1);
    let first = given(&pool, "a");
    repo.write(".env", "KEY=2\n");
    set_mode(&repo.path(".env"), 0o600);
    let second = given_again(&pool, &first, "b");
    assert_eq!(read(&second, ".env"), "KEY=2\n");
    assert_eq!(mode(&second.path.join(".env")), 0o600);
    assert_eq!(left(&second), []);
    is_clean(&second);

    fs::remove_file(second.path.join(".env")).unwrap();
    pool.release(second.index, "b").unwrap();
    let back = pool.reacquire(second.index, "b", "usta/b", "main").unwrap();
    assert_eq!(read(&back, ".env"), "KEY=2\n");
}

#[test]
fn a_build_folder_that_is_gone_is_brought_again() {
    let repo = project("");
    repo.write("node_modules/pkg/index.js", "one\n");
    let pool = pool(&repo, 1);
    let seed = ["node_modules".to_owned()];
    let first = pool.acquire("a", "usta/a", "main", &seed).unwrap();
    let there = "node_modules/pkg/index.js";
    if !first.path.join(there).exists() {
        return;
    }
    support::write(&first.path, "node_modules/pkg/index.js", b"patched\n");
    pool.release(1, "a").unwrap();
    let second = pool.acquire("b", "usta/b", "main", &seed).unwrap();
    assert_eq!(read(&second, there), "patched\n", "what stands is left");
    fs::remove_dir_all(second.path.join("node_modules")).unwrap();
    pool.release(1, "b").unwrap();
    let third = pool.acquire("c", "usta/c", "main", &seed).unwrap();
    assert_eq!(read(&third, there), "one\n");
    pool.release(1, "c").unwrap();
    assert_eq!(nobody_since_long(&pool).removed, [1]);
}

#[test]
fn a_file_changed_in_the_worktree_is_left_alone_and_named() {
    let repo = project(".env\nsecrets/\n");
    repo.write(".env", "KEY=1\n");
    repo.write("secrets/token", "one\n");
    let pool = pool(&repo, 1);
    let first = given(&pool, "a");
    support::write(&first.path, ".env", b"KEY=agent\n");
    repo.write(".env", "KEY=2\n");
    repo.write("secrets/token", "two\n");
    let second = given_again(&pool, &first, "b");
    assert_eq!(read(&second, ".env"), "KEY=agent\n");
    assert_eq!(read(&second, "secrets/token"), "two\n");
    assert_eq!(left(&second), [(".env", WhyLeftOut::Changed)]);

    repo.write(".env", "KEY=agent\n");
    let third = given_again(&pool, &second, "c");
    assert_eq!(left(&third), [], "now it is the same");
}

#[test]
fn a_file_that_stood_there_before_us_is_not_written_over() {
    let repo = project(".env\nvault/\n");
    repo.write("vault/token", "one\n");
    let pool = pool(&repo, 1);
    let first = given(&pool, "a");
    support::write(&first.path, ".env", b"KEY=agent\n");
    fs::remove_dir_all(first.path.join("vault")).unwrap();
    symlink(&repo.base, first.path.join("vault")).unwrap();
    repo.write(".env", "KEY=1\n");
    let second = given_again(&pool, &first, "b");
    assert_eq!(read(&second, ".env"), "KEY=agent\n");
    assert!(
        !repo.base.join("token").exists(),
        "nothing goes through a link"
    );
    assert_eq!(
        left(&second),
        [
            (".env", WhyLeftOut::Stands),
            ("vault/token", WhyLeftOut::Stands)
        ]
    );
}

#[test]
fn our_untouched_file_goes_when_the_project_has_it_no_more() {
    let files = [".env", "config/a.key", "secrets/deep/token"];
    for is_unlisted in [false, true] {
        let repo = project(".env\n*.key\nsecrets/\n");
        for file in files {
            repo.write(file, "KEY=1\n");
        }
        let pool = pool(&repo, 1);
        let first = given(&pool, "a");
        support::write(&first.path, "secrets/deep/token", b"KEY=2\n");
        if is_unlisted {
            repo.write(INCLUDE_LIST, "# nothing\n");
        } else {
            for file in files {
                fs::remove_file(repo.path(file)).unwrap();
            }
        }
        let second = given_again(&pool, &first, "b");
        assert!(!second.path.join(".env").exists(), "{is_unlisted}");
        assert!(!second.path.join("config").exists(), "no empty folder");
        assert_eq!(read(&second, "secrets/deep/token"), "KEY=2\n");
        assert_eq!(left(&second), [("secrets/deep/token", WhyLeftOut::Changed)]);
    }
}

#[test]
fn a_file_the_branch_has_itself_is_no_longer_ours() {
    let repo = project(".env\n");
    repo.write(".env", "KEY=1\n");
    let pool = pool(&repo, 1);
    let first = given(&pool, "a");
    repo.git(&["checkout", "--quiet", "-b", "with"]);
    repo.git(&["add", "--force", ".env"]);
    repo.git(&["commit", "--quiet", "-m", "the key"]);
    repo.git(&["checkout", "--quiet", "main"]);
    pool.release(first.index, "a").unwrap();
    let second = pool.acquire("b", "usta/b", "with", &[]).unwrap();
    assert_eq!(read(&second, ".env"), "KEY=1\n");
    assert_eq!(left(&second), []);
    is_clean(&second);
}

#[test]
fn an_untouched_file_we_brought_does_not_hold_the_worktree() {
    for is_changed in [false, true] {
        let repo = project(".env\n");
        repo.write(".env", "KEY=1\n");
        let pool = pool(&repo, 1);
        let slot = given(&pool, "a");
        repo.write(".env", "KEY=2\n");
        if is_changed {
            support::write(&slot.path, ".env", b"KEY=3\n");
        }
        pool.release(slot.index, "a").unwrap();
        let collected = nobody_since_long(&pool);
        assert_eq!(collected.removed.is_empty(), is_changed);
        assert_eq!(collected.kept_files.is_empty(), !is_changed);
    }
}

#[test]
fn the_record_holds_no_value_and_an_old_one_is_read() {
    let repo = project(".env\n");
    repo.write(".env", LEAK);
    let pool = pool(&repo, 1);
    let first = given(&pool, "a");
    let record = pool.home().join("slot-1.brought.json");
    let told = fs::read_to_string(&record).unwrap();
    assert!(told.contains(".env") && !told.contains(LEAK), "{told}");
    assert_eq!(mode(&record), 0o600);
    assert!(!pool.home().join("slot-1.coming").exists());

    fs::write(&record, r#"{"folders":[]}"#).unwrap();
    let second = given_again(&pool, &first, "b");
    assert_eq!(left(&second), [], "the same as in the project");
    assert_eq!(read(&second, ".env"), LEAK);
}
