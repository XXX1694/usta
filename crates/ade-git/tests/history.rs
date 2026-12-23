#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "support/log.rs"]
mod log;
mod support;

use std::path::{Path, PathBuf};
use std::time::Instant;

use ade_git::{CommitId, NameKind, View, read_log};
use log::{Reading, Script, assert_no_dot_under_a_line, assert_same, assert_told, read};
use support::{Repo, git, try_git};

fn usta() -> Option<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let shallow = try_git(&root, &["rev-parse", "--is-shallow-repository"]);
    let whole = shallow.status.success() && shallow.stdout.starts_with(b"false");
    whole.then(|| root.canonicalize().unwrap())
}

#[test]
fn the_history_of_usta_is_the_one_git_tells() {
    ade_git::isolate();
    let Some(root) = usta() else {
        eprintln!("skipped: this copy of the repository is not whole");
        return;
    };
    let names = || git(&root, &["for-each-ref"]) + &git(&root, &["worktree", "list"]);
    for _ in 0..5 {
        let before = names();
        let ours = read(&root);
        let theirs = log::told_by_git(&root);
        if names() != before {
            continue;
        }
        assert_eq!(log::drawn(&ours), theirs);
        assert_no_dot_under_a_line(&ours);
        assert!(ours.width() <= 16, "{} lanes", ours.width());
        eprintln!("{} commits in {} lanes", ours.len(), ours.width());
        return;
    }
    panic!("the names of the repository never stood still");
}

#[test]
fn a_straight_line_stays_in_the_first_lane() {
    let repo = Repo::new();
    repo.write("a.txt", "a\n");
    repo.commit_all("second");
    let ours = assert_same(&repo.root);
    assert_eq!(ours.width(), 1);
    assert_eq!(ours.commit(0).unwrap().subject.as_ref(), "second");
    assert_eq!(ours.commit(0).unwrap().author.as_ref(), "Usta");
    assert!(ours.is_whole());
}

#[test]
fn a_repository_without_commits_is_an_empty_history() {
    let repo = Repo::empty();
    let ours = read(&repo.root);
    assert!(ours.is_empty() && ours.is_whole());
    assert_eq!(ours.branch(), None);
    assert_eq!(ours.head(), None);
}

#[test]
fn a_folder_without_git_says_so() {
    ade_git::isolate();
    let folder = tempfile::tempdir().unwrap();
    let read = read_log(folder.path(), |_| ());
    assert!(matches!(
        read.map(|_| ()),
        Err(ade_git::GitError::NotARepository(_))
    ));
}

#[test]
fn one_commit_is_one_dot_without_lines() {
    let repo = Repo::new();
    let ours = assert_same(&repo.root);
    assert_eq!((ours.len(), ours.width()), (1, 1));
    assert!(ours.lines(0).is_empty());
}

#[test]
fn a_shallow_copy_ends_where_git_ends_it() {
    let repo = Repo::new();
    for number in 0..6 {
        repo.write("a.txt", &format!("{number}\n"));
        repo.commit_all(&format!("step {number}"));
    }
    let copy = repo.base.join("copy");
    let from = format!("file://{}", repo.root.display());
    let to = copy.to_str().unwrap();
    git(&repo.base, &["clone", "--quiet", "--depth=3", &from, to]);
    let ours = assert_same(&copy);
    assert_eq!(ours.len(), 3);
    assert!(ours.is_shallow());
}

#[test]
fn a_detached_head_is_still_where_i_am() {
    let repo = Repo::new();
    repo.write("a.txt", "a\n");
    repo.commit_all("second");
    repo.git(&["checkout", "--quiet", "--detach", "HEAD~1"]);
    let ours = assert_same(&repo.root);
    assert_eq!(ours.branch(), None);
    let here = ours.place_of(ours.head().unwrap()).unwrap();
    assert_eq!(here, 1);
    assert_eq!(ours.lane(here), 0, "the line I stand on is the first");
    assert_eq!(ours.lane(0), 1);
    let name = &ours.names(here)[0];
    assert_eq!((name.kind, name.here), (NameKind::Detached, true));
}

#[test]
fn a_merge_of_many_branches_reaches_every_parent() {
    let repo = Repo::empty();
    let mut script = Script::new();
    let root = script.commit("main", "root", &[]);
    let sides: Vec<usize> = (0..5)
        .map(|side| script.commit(&format!("side-{side}"), "side", &[root]))
        .collect();
    let base = script.commit("main", "base", &[root]);
    let mut parents = vec![base];
    parents.extend(&sides);
    script.commit("main", "octopus", &parents);
    script.put_into(&repo.root);
    let ours = assert_same(&repo.root);
    assert_eq!(ours.commit(0).unwrap().parents.len(), 6);
    assert_no_dot_under_a_line(&ours);
}

#[test]
fn branches_merged_into_each_other_keep_their_lines() {
    let repo = Repo::empty();
    let mut script = Script::new();
    let root = script.commit("main", "root", &[]);
    let (mut one, mut other) = (
        script.commit("main", "one", &[root]),
        script.commit("other", "other", &[root]),
    );
    for _ in 0..6 {
        let left = script.commit("main", "cross", &[one, other]);
        let right = script.commit("other", "cross back", &[other, one]);
        (one, other) = (left, right);
    }
    script.put_into(&repo.root);
    let ours = assert_same(&repo.root);
    assert_no_dot_under_a_line(&ours);
}

#[test]
fn a_branch_that_took_my_commits_is_reached_from_my_own_lane() {
    let repo = Repo::empty();
    let mut script = Script::new();
    let root = script.commit("main", "root", &[]);
    let other = script.commit("other", "other", &[root]);
    let mine = script.commit("main", "mine", &[root]);
    let other = script.commit("other", "take mine", &[other, mine]);
    let other = script.commit("other", "go on", &[other]);
    script.commit("other", "take mine again", &[other, mine]);
    script.put_into(&repo.root);
    let ours = assert_same(&repo.root);
    assert_eq!(ours.width(), 2);
    assert_no_dot_under_a_line(&ours);
}

#[test]
fn dozens_of_branches_from_one_commit_stand_side_by_side() {
    let repo = Repo::empty();
    let mut script = Script::new();
    let root = script.commit("main", "root", &[]);
    let base = script.commit("main", "base", &[root]);
    for side in 0..30 {
        let first = script.commit(&format!("side-{side}"), "first", &[base]);
        script.commit(&format!("side-{side}"), "second", &[first]);
    }
    script.put_into(&repo.root);
    let ours = assert_same(&repo.root);
    assert_no_dot_under_a_line(&ours);
    assert!(
        ours.width() <= 5,
        "a branch joins a line that already leads to its parent: {}",
        ours.width()
    );
}

#[test]
fn a_clock_that_was_wrong_keeps_children_above_parents() {
    let repo = Repo::empty();
    let mut script = Script::new();
    let root = script.commit_at(5_000, "main", "root", &[]);
    let late = script.commit_at(9_000, "main", "from the future", &[root]);
    let early = script.commit_at(1_000, "main", "from the past", &[late]);
    let side = script.commit_at(2_000, "side", "side", &[root]);
    script.commit_at(3_000, "main", "merge", &[early, side]);
    script.put_into(&repo.root);
    assert_same(&repo.root);
}

#[test]
fn commits_of_one_second_come_in_the_order_of_git() {
    let repo = Repo::empty();
    let mut script = Script::new();
    let root = script.commit_at(1_000, "main", "root", &[]);
    let mut merged = vec![script.commit_at(1_000, "main", "base", &[root])];
    for side in 0..8 {
        let first = script.commit_at(1_000, &format!("s{side}"), "first", &[root]);
        merged.push(script.commit_at(1_000, &format!("s{side}"), "second", &[first]));
    }
    script.commit_at(1_000, "main", "merge", &merged);
    script.put_into(&repo.root);
    assert_same(&repo.root);
}

#[test]
fn names_that_never_end_and_other_alphabets_survive() {
    let repo = Repo::new();
    let long = format!("feature/{}", "очень-длинное-имя-".repeat(6));
    let long = long.trim_end_matches('-');
    repo.git(&["branch", long]);
    repo.write("a.txt", "a\n");
    repo.commit_all(&"Слово ".repeat(400));
    let ours = assert_same(&repo.root);
    let names: Vec<&str> = ours
        .names(1)
        .iter()
        .map(|name| name.text.as_str())
        .collect();
    assert_eq!(names, [long]);
    assert!(ours.commit(0).unwrap().subject.starts_with("Слово Слово"));
}

#[test]
fn a_subject_over_several_lines_is_one_line() {
    let repo = Repo::new();
    repo.write("a.txt", "a\n");
    repo.commit_all("first half\nsecond half\n\nThe body.");
    let ours = read(&repo.root);
    let subject = ours.commit(0).unwrap().subject.clone();
    assert_eq!(subject.as_ref(), "first half second half");
}

#[test]
fn a_new_commit_moves_no_line_that_is_already_drawn() {
    let repo = Repo::empty();
    let mut script = Script::new();
    let mut main = script.commit("main", "root", &[]);
    let mut living = Vec::new();
    for side in 0..6 {
        main = script.commit("main", "main", &[main]);
        let tip = script.commit(&format!("side-{side}"), "side", &[main]);
        living.push(script.commit(&format!("side-{side}"), "side again", &[tip]));
    }
    main = script.commit("main", "merge", &[main, living[2]]);
    script.commit("main", "after", &[main]);
    script.put_into(&repo.root);
    let mut before = read(&repo.root);
    let mut minutes = 0;
    for (branch, from) in [
        ("side-1", "side-1"),
        ("main", "main"),
        ("fresh", "main~3"),
        ("side-4", "side-4"),
        ("fresh", "fresh"),
    ] {
        minutes += 1;
        let made = log::commit_later(&repo.root, from, minutes);
        repo.git(&["update-ref", &format!("refs/heads/{branch}"), &made]);
        let after = before.after(&repo.root).unwrap();
        assert_told(&repo.root, &after);
        let own = repo.git(&["rev-list", "--first-parent", &made]);
        let born = from != branch;
        assert_eq!(
            after.place_of(CommitId::parse(&made).unwrap()),
            Some(0),
            "what is new comes first"
        );
        for commit in before.commits() {
            let (was, is) = (before.place_of(commit.id), after.place_of(commit.id));
            assert_eq!(
                was.map(|at| at + 1),
                is,
                "{branch}: the rows only move down"
            );
            let stays = before.lane(was.unwrap()) == after.lane(is.unwrap());
            assert!(
                stays || born || own.contains(&commit.id.to_string()),
                "{branch}: {} is not of the branch that grew and changed its lane",
                commit.subject
            );
            assert_eq!(
                before.tint(was.unwrap()),
                after.tint(is.unwrap()),
                "{branch}: {} keeps its colour",
                commit.subject
            );
        }
        before = after;
    }
    assert!(before.after(&repo.root).is_none());
}

#[test]
fn a_branch_that_is_born_stands_next_to_my_line() {
    let repo = Repo::empty();
    let mut script = Script::new();
    let root = script.commit("main", "root", &[]);
    for side in 0..9 {
        let first = script.commit(&format!("side-{side}"), "side", &[root]);
        script.commit(&format!("side-{side}"), "side again", &[first]);
    }
    script.commit("main", "main", &[root]);
    script.put_into(&repo.root);
    let mut before = read(&repo.root);
    for (minutes, branch) in ["login", "dark"].into_iter().enumerate() {
        let minutes = i64::try_from(minutes).unwrap() + 1;
        let made = log::commit_later(&repo.root, "main", minutes);
        repo.git(&["update-ref", &format!("refs/heads/{branch}"), &made]);
        let after = before.after(&repo.root).unwrap();
        assert_told(&repo.root, &after);
        assert_eq!(after.lane(0), 1, "{branch} is the newest");
        before = after;
    }
    assert_ne!(before.lane(0), before.lane(1), "each has a line of its own");
}

#[test]
fn a_history_rewritten_in_the_terminal_is_read_again() {
    let repo = Repo::with_origin();
    for number in 0..4 {
        repo.write(&format!("{number}.txt"), "x\n");
        repo.commit_all(&format!("step {number}"));
    }
    let before = read(&repo.root);
    repo.git(&["commit", "--quiet", "--amend", "-m", "step 3, better"]);
    let amended = before.after(&repo.root).unwrap();
    assert_told(&repo.root, &amended);
    assert_eq!(amended.len(), before.len());

    repo.git(&["reset", "--quiet", "--hard", "HEAD~2"]);
    repo.write("other.txt", "x\n");
    repo.commit_all("another way");
    let reset = amended.after(&repo.root).unwrap();
    assert_told(&repo.root, &reset);
    assert_eq!(reset.len(), before.len() - 1);
}

#[test]
fn fifty_thousand_commits_come_in_parts() {
    let repo = Repo::empty();
    let mut script = Script::new();
    let mut main = script.commit("main", "root", &[]);
    let mut sides: Vec<usize> = Vec::new();
    for number in 1..50_000usize {
        let slot = number % 23;
        let branch = format!("side-{}", slot % 7);
        match slot {
            0..7 if number % 3 == 0 && !sides.is_empty() => {
                let tip = sides.remove(number % sides.len());
                main = script.commit("main", "merge a side", &[main, tip]);
            }
            0..7 if sides.len() < 9 => sides.push(script.commit(&branch, "leave", &[main])),
            7..15 if !sides.is_empty() => {
                let at = number % sides.len();
                sides[at] = script.commit(&branch, "work on a side", &[sides[at]]);
            }
            _ => main = script.commit("main", "work", &[main]),
        }
    }
    script.put_into(&repo.root);

    let began = Instant::now();
    let mut first = None;
    let every = View::of_every_branch;
    let whole = read_log(&repo.root, |part| {
        let part = Reading::of(part, every(), None);
        first = Some((began.elapsed(), part));
    });
    let (soon, part) = first.expect("a long history comes in parts");
    let whole = Reading::of(whole.unwrap(), every(), Some(&part));
    let all = began.elapsed();
    eprintln!(
        "first {} rows after {soon:?}, {} rows in {} lanes after {all:?}",
        part.len(),
        whole.len(),
        whole.width()
    );
    assert!(!part.is_whole() && whole.is_whole());
    for at in 0..part.len() / 2 {
        assert_eq!(part.commit(at), whole.commit(at), "row {at} stays");
        assert_eq!(part.lane(at), whole.lane(at), "the lane of row {at} stays");
    }
    assert_told(&repo.root, &whole);
    assert_no_dot_under_a_line(&whole);
}
