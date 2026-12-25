use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use ade_git::{INCLUDE_LIST, MOST_FOR_A_PERSON, WhyLeftOut, begin_list, stays_in_the_project};

use crate::support::git;
use crate::support::include::{LEAK, given, is_clean, left, mode, pool, project, read, set_mode};

#[test]
fn a_listed_file_comes_along_into_a_new_worktree() {
    let repo = project(".env\nsecrets/\n");
    repo.write(".env", "KEY=1\n");
    repo.write("secrets/run.sh", "echo hi\n");
    set_mode(&repo.path(".env"), 0o600);
    set_mode(&repo.path("secrets/run.sh"), 0o755);
    set_mode(&repo.path("secrets"), 0o700);
    let slot = given(&pool(&repo, 2), "a");
    assert_eq!(read(&slot, ".env"), "KEY=1\n");
    assert_eq!(read(&slot, "secrets/run.sh"), "echo hi\n");
    let modes = [".env", "secrets/run.sh", "secrets"].map(|path| mode(&slot.path.join(path)));
    assert_eq!(modes, [0o600, 0o755, 0o700]);
    assert_eq!(left(&slot), []);
    is_clean(&slot);
}

#[test]
fn without_a_list_nothing_comes_and_the_names_are_told() {
    let repo = project("");
    fs::remove_file(repo.path(INCLUDE_LIST)).unwrap();
    for file in [
        ".env",
        ".env.example",
        "config/a.key",
        "node_modules/x/.env",
        "a.log",
    ] {
        repo.write(file, LEAK);
    }
    let slot = given(&pool(&repo, 2), "a");
    assert!(!slot.path.join(".env").exists());
    assert_eq!(left(&slot), []);
    let mut names = stays_in_the_project(&repo.root).unwrap();
    names.sort();
    assert_eq!(names, [".env", "config/a.key"]);
    repo.write(INCLUDE_LIST, "");
    assert!(stays_in_the_project(&repo.root).unwrap().is_empty());
}

#[test]
fn a_list_begun_later_brings_the_files_into_a_worktree_that_stands() {
    let repo = project("");
    fs::remove_file(repo.path(INCLUDE_LIST)).unwrap();
    let files = [".env", "config/a.key", "keys/[old] #1.key", "keys/end .key"];
    repo.write(".gitignore", ".env\nconfig/a.key\nkeys/\n*.log\n");
    repo.commit_all("ignore");
    for file in files {
        repo.write(file, "mine\n");
    }
    repo.write("a.log", "a log\n");
    let pool = pool(&repo, 2);
    let slot = given(&pool, "a");
    assert!(!slot.path.join(".env").exists());

    let names = files.map(str::to_owned);
    begin_list(&repo.root, &names).unwrap();
    assert_eq!(pool.brings_along(slot.index).unwrap(), []);
    for file in files {
        assert_eq!(read(&slot, file), "mine\n", "{file}");
    }
    assert!(!slot.path.join("a.log").exists(), "nobody asked for it");

    begin_list(&repo.root, &["other".to_owned()]).unwrap();
    let list = fs::read_to_string(repo.path(INCLUDE_LIST)).unwrap();
    assert!(list.starts_with("/.env\n/config/a.key\n"), "{list}");
    assert!(!list.contains("other"), "a list that is there is kept");
}

#[test]
fn a_name_alone_does_not_reach_into_an_ignored_folder() {
    let inside = "node_modules/pkg/.env";
    for (list, comes) in [
        (".env\n", false),
        ("**/.env\n", false),
        (".env*\n", false),
        ("pkg/\n", false),
        ("node_modules/pkg/.env\n", true),
        ("**/node_modules/pkg/.env\n", true),
        ("/node_modules/**\n", true),
        ("node_modules/\n", true),
        ("node_modules\n", true),
        ("node_modules/\n!.env\n", true),
        ("node_modules/pkg/*\n!node_modules/pkg/.env\n", false),
    ] {
        let repo = project(list);
        repo.write(".env", "KEY=1\n");
        repo.write(inside, "theirs\n");
        let slot = given(&pool(&repo, 1), "a");
        assert_eq!(slot.path.join(inside).exists(), comes, "{list:?}");
        assert_eq!(left(&slot), [], "{list:?}");
    }
}

#[test]
fn a_folder_of_ignored_files_is_not_an_ignored_folder() {
    let repo = project("# keys\r\n.env*\r\n!.env.example\r\n*.key\r\n");
    let comes = [
        "config/a.key",
        "папка с пробелом/.env",
        "a/b/c/.env.local",
        ".env.тест",
        ".env new\nline",
    ];
    for file in comes {
        repo.write(file, file);
    }
    repo.write(".env.example", "for everybody\n");
    let slot = given(&pool(&repo, 1), "a");
    for file in comes {
        assert_eq!(read(&slot, file), file);
    }
    assert!(!slot.path.join(".env.example").exists());
    assert_eq!(left(&slot), []);
    is_clean(&slot);
}

#[test]
fn what_leads_out_of_the_project_is_named_and_stays() {
    let repo = project("link-*\n");
    let outside = repo.base.join("outside.txt");
    fs::write(&outside, LEAK).unwrap();
    repo.write(".env", "KEY=1\n");
    symlink(&outside, repo.path("link-absolute")).unwrap();
    symlink("../outside.txt", repo.path("link-out")).unwrap();
    symlink("../nothing", repo.path("link-out-broken")).unwrap();
    symlink(repo.path(".env"), repo.path("link-to-the-project")).unwrap();
    symlink(".env", repo.path("link-in")).unwrap();
    symlink("gone", repo.path("link-broken")).unwrap();
    let slot = given(&pool(&repo, 1), "a");
    let out = |path: &'static str| (path, WhyLeftOut::LeadsOut);
    assert_eq!(
        left(&slot),
        [
            out("link-absolute"),
            out("link-out"),
            out("link-out-broken"),
            out("link-to-the-project"),
        ]
    );
    for (link, leads) in [("link-in", ".env"), ("link-broken", "gone")] {
        assert_eq!(
            fs::read_link(slot.path.join(link)).unwrap(),
            Path::new(leads)
        );
    }
    is_clean(&slot);
}

#[test]
fn a_tracked_or_a_loose_file_is_never_brought() {
    let repo = project("README.md\nloose.txt\n*.log\n");
    repo.write("README.md", "changed and not committed\n");
    repo.write("loose.txt", "not ignored\n");
    repo.write("tracked.log", "one\n");
    repo.git(&["add", "--force", "tracked.log"]);
    repo.git(&["commit", "--quiet", "-m", "a log"]);
    repo.write("tracked.log", "two\n");
    let slot = given(&pool(&repo, 1), "a");
    assert_eq!(read(&slot, "README.md"), "# Fixture\n");
    assert_eq!(read(&slot, "tracked.log"), "one\n");
    assert!(!slot.path.join("loose.txt").exists());
    is_clean(&slot);
}

#[test]
fn a_file_the_branch_would_show_stays_and_is_named() {
    let repo = project(".env\n");
    repo.git(&["branch", "early", "HEAD~1"]);
    repo.write(".env", "KEY=1\n");
    let slot = pool(&repo, 1).acquire("a", "usta/a", "early", &[]).unwrap();
    assert_eq!(left(&slot), [(".env", WhyLeftOut::Shown)]);
    assert!(!slot.path.join(".env").exists());
    is_clean(&slot);
}

#[test]
fn a_file_nobody_can_read_stops_no_worktree() {
    let repo = project(".env*\n");
    repo.write(".env", "KEY=1\n");
    repo.write(".env.closed", "KEY=2\n");
    set_mode(&repo.path(".env.closed"), 0o000);
    let slot = given(&pool(&repo, 1), "a");
    assert_eq!(read(&slot, ".env"), "KEY=1\n");
    assert_eq!(left(&slot), [(".env.closed", WhyLeftOut::Refused)]);
    set_mode(&repo.path(".env.closed"), 0o600);
}

#[test]
fn twelve_worktrees_fit_beside_those_of_a_person() {
    let repo = project(".env\n");
    repo.write(".env", "KEY=1\n");
    let pool = pool(&repo, 12 + MOST_FOR_A_PERSON);
    for number in 1..=16_u8 {
        let slot = given(&pool, &format!("s{number}"));
        assert_eq!(slot.index, number);
        assert_eq!(read(&slot, ".env"), "KEY=1\n");
    }
    assert!(pool.acquire("s17", "usta/s17", "main", &[]).is_err());
}

#[test]
fn two_thousand_files_come_and_nothing_hangs() {
    let repo = project("secrets/\n");
    for number in 0..2_000 {
        let name = format!("secrets/{}/a-name-that-is-not-short-{number}", number % 40);
        repo.write(&name, &number.to_string());
    }
    let slot = given(&pool(&repo, 1), "a");
    let last = "secrets/39/a-name-that-is-not-short-1999";
    assert_eq!(read(&slot, last), "1999");
    let came = git(&slot.path, &["ls-files", "-o", "-i", "--exclude-standard"]);
    assert_eq!(came.lines().count(), 2_000);
}
