#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "support/log.rs"]
mod log;
mod support;

use std::path::{Path, PathBuf};

use ade_git::{Distance, History, MOST_OPEN, NameKind, View};
use log::{Reading, Script, assert_told_of_its_branches, drawn_branches, look, read};
use support::{Repo, git, try_git, write};

const LONG_AGO: i64 = 1_600_000_000;

fn row(history: &History, subject: &str) -> usize {
    let mut commits = history.commits().iter();
    commits
        .position(|commit| commit.subject.as_ref() == subject)
        .unwrap_or_else(|| panic!("{subject} is not drawn"))
}

fn is_drawn(history: &History, subject: &str) -> bool {
    let mut commits = history.commits().iter();
    commits.any(|commit| commit.subject.as_ref() == subject)
}

fn commit_all(root: &Path, message: &str) {
    git(root, &["add", "-A"]);
    git(root, &["commit", "--quiet", "-m", message]);
}

fn worktree(repo: &Repo, branch: &str, from: &str) -> PathBuf {
    let folder = repo.base.join(branch.replace('/', "-"));
    let place = folder.to_str().unwrap();
    repo.git(&["worktree", "add", "--quiet", "-b", branch, place, from]);
    folder.canonicalize().unwrap()
}

fn busy() -> Repo {
    let repo = Repo::empty();
    let mut script = Script::new();
    let mut main = script.commit_at(LONG_AGO, "main", "root", &[]);
    for side in 0..6 {
        let from = main;
        main = script.commit("main", &format!("main {side}"), &[main]);
        let first = script.commit(&format!("side-{side}"), "leave", &[from]);
        script.commit(&format!("side-{side}"), &format!("tip {side}"), &[first]);
    }
    let old = script.commit_at(LONG_AGO + 60, "old", "old idea", &[1]);
    let done = script.commit("done", "done work", &[main]);
    main = script.commit("main", "merge done", &[main, done]);
    script.commit("main", "after", &[main]);
    assert!(old > 0);
    script.put_into(&repo.root);
    repo.git(&["reset", "--quiet", "--hard", "main"]);
    repo
}

#[test]
fn a_few_branches_are_drawn_and_both_views_are_what_git_tells() {
    let repo = busy();
    let few = look(&repo.root, View::default());
    assert_told_of_its_branches(&repo.root, &few);
    let expected = ["main", "side-3", "side-4", "side-5"].map(|name| format!("refs/heads/{name}"));
    assert_eq!(drawn_branches(&few), expected, "the newest beside mine");
    assert_eq!(few.folded(), 5, "side-0 to side-2, old and done");
    assert!(!is_drawn(&few, "old idea") && is_drawn(&few, "done work"));

    let every = read(&repo.root);
    log::assert_told(&repo.root, &every);
    assert!(is_drawn(&every, "old idea"));
    assert_eq!(every.folded(), 5, "the same row folds them again");
    assert!(every.shows_every_branch() && !few.shows_every_branch());
}

#[test]
fn a_branch_without_a_commit_of_today_stays_folded() {
    let repo = busy();
    let newest = read(&repo.root).commit(0).unwrap().seconds;
    let view = View {
        since: newest,
        ..View::default()
    };
    let few = look(&repo.root, view);
    assert_eq!(drawn_branches(&few), ["refs/heads/main"]);
    assert_eq!(few.folded(), 8);
    assert_told_of_its_branches(&repo.root, &few);
}

#[test]
fn the_branch_of_the_open_session_is_my_line_and_agents_stand_next_to_it() {
    let repo = busy();
    let (open, other) = (
        worktree(&repo, "usta/login", "side-0"),
        worktree(&repo, "usta/dark", "side-1"),
    );
    for (folder, subject) in [(&open, "sign in"), (&other, "a dark page")] {
        write(folder, "page.txt", subject.as_bytes());
        commit_all(folder, subject);
    }
    let view = View {
        open: Some(open),
        at_work: vec![other],
        ..View::default()
    };
    let few = look(&repo.root, view);
    assert_told_of_its_branches(&repo.root, &few);
    assert_eq!(few.here().unwrap().text, "usta/login");
    let (mine, agent, main) = (
        row(&few, "sign in"),
        row(&few, "a dark page"),
        row(&few, "after"),
    );
    assert_eq!(few.head(), few.commit(mine).map(|commit| commit.id));
    assert_eq!(few.lane(mine), 0);
    assert!(few.lane(agent) < 3 && few.lane(main) < 3);
    let branches = drawn_branches(&few);
    assert!(
        branches.contains(&"refs/heads/main".to_owned()),
        "the folder of the project"
    );
    assert_eq!(branches.len(), MOST_OPEN);

    let ends = few.own_part_ends(mine);
    assert_eq!(
        few.commit(ends).unwrap().subject.as_ref(),
        "root",
        "its own part ends where it left main"
    );
    assert_eq!(
        few.own_part_ends(main),
        main,
        "main without a server has no part of its own"
    );
}

#[test]
fn my_own_line_keeps_its_place_among_the_four() {
    let repo = Repo::empty();
    let mut script = Script::new();
    let root = script.commit("main", "root", &[]);
    for side in 0..6 {
        script.commit(&format!("side-{side}"), &format!("tip {side}"), &[root]);
    }
    script.put_into(&repo.root);
    repo.git(&["reset", "--quiet", "--hard", "main"]);
    let few = look(&repo.root, View::default());
    assert_told_of_its_branches(&repo.root, &few);
    assert_eq!(usize::from(few.width()), MOST_OPEN);
    assert_eq!(few.folded(), 3);
}

#[test]
fn an_agent_that_has_not_committed_costs_no_line() {
    let repo = busy();
    let folders: Vec<PathBuf> = (0..3)
        .map(|at| worktree(&repo, &format!("usta/new-{at}"), "main"))
        .collect();
    let view = View {
        at_work: folders,
        ..View::default()
    };
    let few = look(&repo.root, view);
    let at = few.place_of(few.head().unwrap()).unwrap();
    let names: Vec<&str> = few
        .names(at)
        .iter()
        .map(|name| name.text.as_str())
        .collect();
    assert_eq!(names, ["main", "usta/new-0", "usta/new-1", "usta/new-2"]);
    assert_eq!(few.own_part_ends(at), at);
    assert_eq!(drawn_branches(&few).len(), 3 + MOST_OPEN);
}

#[test]
fn a_project_in_a_part_of_a_repository_knows_its_branch() {
    let repo = busy();
    let slot = worktree(&repo, "usta/login", "side-0");
    for folder in [&slot, &repo.root] {
        write(folder, "app/page.txt", b"x\n");
    }
    let link = repo.base.join("link");
    std::os::unix::fs::symlink(&slot, &link).unwrap();
    let view = View {
        open: Some(slot.join("app")),
        at_work: vec![repo.root.join("app"), link.clone()],
        ..View::default()
    };
    let few = look(&repo.root, view);
    assert_eq!(few.branch(), Some("usta/login"));
    assert_eq!(few.home_of(&slot.join("app")), Some(slot.as_path()));
    assert_eq!(few.home_of(&link), Some(slot.as_path()));
    let root = repo.root.canonicalize().unwrap();
    assert_eq!(few.home_of(&repo.root.join("app")), Some(root.as_path()));
    assert_eq!(few.home_of(&repo.base), None);
}

#[test]
fn arrows_speak_of_the_copy_on_the_server_only() {
    let repo = Repo::with_origin();
    let slot = worktree(&repo, "usta/login", "origin/main");
    write(&slot, "login.txt", b"x\n");
    commit_all(&slot, "sign in");
    repo.git(&["branch", "--quiet", "--track", "local", "origin/main"]);
    let view = View {
        at_work: vec![slot.clone()],
        ..View::default()
    };
    let few = look(&repo.root, view.clone());
    let name = |history: &History, text: &str| {
        let mut names = (0..history.len()).flat_map(|at| history.names(at).to_vec());
        names.find(|name| name.text == text).unwrap()
    };
    let login = name(&few, "usta/login");
    assert_eq!(
        few.distance_of(&login),
        None,
        "it only left from the server's main"
    );
    assert_eq!(few.distance(), Some(Distance::default()));

    git(&slot, &["push", "--quiet", "origin", "usta/login"]);
    write(&slot, "login.txt", b"y\n");
    commit_all(&slot, "sign in again");
    git(
        &slot,
        &["commit", "--quiet", "--amend", "-m", "sign in, better"],
    );
    write(&slot, "login.txt", b"z\n");
    commit_all(&slot, "and again");
    let few = look(&repo.root, view);
    let login = name(&few, "usta/login");
    let two = Distance {
        ahead: 2,
        behind: 0,
    };
    assert_eq!(
        few.distance_of(&login),
        Some(two),
        "pushed without -u it still has a copy"
    );
    let servers = (0..few.len()).flat_map(|at| few.names(at).to_vec());
    let servers: Vec<String> = servers
        .filter(|name| name.kind == NameKind::Server)
        .map(|name| name.text)
        .collect();
    assert_eq!(servers, ["origin/main"], "only my own copy is named");
}

#[test]
fn a_rebase_and_a_forced_push_leave_a_true_tree() {
    let repo = Repo::with_origin();
    let slot = worktree(&repo, "usta/login", "main");
    for (file, subject) in [("one.txt", "first try"), ("two.txt", "second try")] {
        write(&slot, file, b"x\n");
        commit_all(&slot, subject);
    }
    git(&slot, &["push", "--quiet", "origin", "usta/login"]);
    repo.write("main.txt", "x\n");
    repo.commit_all("main went on");
    let view = View {
        open: Some(slot.clone()),
        ..View::default()
    };
    let before = look(&repo.root, view);
    let first = row(&before, "first try");
    let old = before.commit(first).unwrap().id;

    git(&slot, &["rebase", "--quiet", "main"]);
    let rebased = before.after(&repo.root).unwrap();
    assert_told_of_its_branches(&repo.root, &rebased);
    let apart = Distance {
        ahead: 3,
        behind: 2,
    };
    assert_eq!(rebased.distance(), Some(apart));
    assert!(rebased.place_of(old).is_some(), "the server still has it");
    assert_eq!(rebased.lane(row(&rebased, "main went on")), 0);

    git(
        &slot,
        &["push", "--quiet", "--force", "origin", "usta/login"],
    );
    let pushed = rebased.after(&repo.root).unwrap();
    assert_told_of_its_branches(&repo.root, &pushed);
    assert_eq!(pushed.distance(), Some(Distance::default()));
    assert!(pushed.place_of(old).is_none(), "nobody has it any more");
    assert_eq!(pushed.width(), 1);
}

#[test]
fn usta_itself_is_drawn_as_git_tells_it() {
    ade_git::isolate();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let shallow = try_git(&root, &["rev-parse", "--is-shallow-repository"]);
    if !shallow.stdout.starts_with(b"false") {
        eprintln!("skipped: this copy of the repository is not whole");
        return;
    }
    let root = root.canonicalize().unwrap();
    let names = || git(&root, &["for-each-ref"]) + &git(&root, &["worktree", "list"]);
    for _ in 0..5 {
        let before = names();
        let few = look(&root, View::default());
        let branches = drawn_branches(&few);
        let which: Vec<&str> = branches.iter().map(String::as_str).collect();
        let theirs = log::told_about(&root, &which);
        if names() != before {
            continue;
        }
        assert_eq!(log::drawn(&few), theirs);
        let wide = |rows: usize| {
            let lines = (0..rows.min(few.len())).flat_map(|at| few.lines(at));
            lines.map(|line| line.lane + 1).max().unwrap_or(1)
        };
        eprintln!(
            "{} commits of {branches:?}, {} folded; lanes {} {} {}",
            few.len(),
            few.folded(),
            wide(20),
            wide(60),
            few.width()
        );
        return;
    }
    panic!("the names of the repository never stood still");
}

#[test]
fn another_choice_lays_the_lanes_anew_and_the_same_one_keeps_them() {
    let repo = busy();
    let slot = worktree(&repo, "usta/login", "side-4");
    let first = look(&repo.root, View::default());
    let view = View {
        open: Some(slot),
        ..View::default()
    };
    let opened = Reading::of(first.log.clone(), view.clone(), Some(&first));
    assert_eq!(opened.lane(row(&opened, "tip 4")), 0);
    let again = Reading::of(first.log.clone(), view, Some(&opened));
    let lanes = |told: &History| (0..told.len()).map(|at| told.lane(at)).collect::<Vec<_>>();
    assert_eq!(lanes(&again), lanes(&opened));
}

#[test]
fn neighbours_that_meet_in_another_view_do_not_share_a_colour() {
    let repo = Repo::empty();
    let mut script = Script::new();
    let root = script.commit("main", "root", &[]);
    for side in 0..3 {
        script.commit(&format!("side-{side}"), &format!("tip {side}"), &[root]);
    }
    script.put_into(&repo.root);
    repo.git(&["reset", "--quiet", "--hard", "main"]);
    let slot = repo.base.join("slot");
    let place = slot.to_str().unwrap();
    repo.git(&["worktree", "add", "--quiet", place, "side-1"]);
    let first = look(&repo.root, View::default());
    let tint = |told: &History, subject: &str| told.tint(row(told, subject));
    assert_eq!(
        tint(&first, "tip 0"),
        tint(&first, "tip 2"),
        "side-1 is between them"
    );
    let view = View {
        open: Some(slot.canonicalize().unwrap()),
        ..View::default()
    };
    let opened = Reading::of(first.log.clone(), view, Some(&first));
    assert_eq!(opened.lane(row(&opened, "tip 1")), 0);
    assert_ne!(
        tint(&opened, "tip 0"),
        tint(&opened, "tip 2"),
        "now they are neighbours"
    );
}
