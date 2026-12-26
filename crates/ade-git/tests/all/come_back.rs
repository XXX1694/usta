use std::fs;
use std::path::Path;

use ade_git::{Checkpoints, Retired, StaysFor};

use crate::retire::{LOSER, Lost, an_hour_of_work, everything_in};
use crate::support;

#[test]
fn a_return_that_broke_off_is_finished_and_never_taken_for_a_whole_one() {
    let lost = Lost::after(an_hour_of_work);
    let before = everything_in(&lost.slot.path);
    let kept = lost.is_kept();
    assert_eq!(lost.retires(&kept), Retired::Left);
    let branch = kept.branch.as_deref().unwrap();
    let begun = lost.pool.acquire(LOSER, branch, &lost.base, &[]).unwrap();
    support::write(&begun.path, "shared.txt", b"half of it\n");
    let may_go = || lost.pool.needs_no_keepsake(LOSER, &kept).unwrap();
    let is_kept = || Checkpoints::has_keepsake(&lost.repo.root, LOSER, &kept.point).unwrap();
    assert!(!may_go() && is_kept(), "nothing but it has the edits");
    let back = lost.brings_back(&kept);
    assert_eq!(back, begun.path, "no second copy");
    assert_eq!(everything_in(&back), before);
    assert!(may_go() && !is_kept());
}

#[test]
fn what_somebody_wrote_into_a_half_returned_copy_can_be_brought_back() {
    let lost = Lost::after(an_hour_of_work);
    let kept = lost.is_kept();
    assert_eq!(lost.retires(&kept), Retired::Left);
    let branch = kept.branch.as_deref().unwrap();
    let begun = lost.pool.acquire(LOSER, branch, &lost.base, &[]).unwrap();
    support::write(&begun.path, "by hand.txt", b"mine\n");
    lost.brings_back(&kept);
    let points = Checkpoints::of(&begun.path, LOSER).unwrap();
    let saved = points.list().unwrap();
    let is_before = |point: &&ade_core::Checkpoint| point.note.starts_with("Before");
    let saved = saved
        .iter()
        .find(is_before)
        .expect("a point before the return");
    points.go_back(&saved.id).unwrap();
    let mine = fs::read_to_string(begun.path.join("by hand.txt")).unwrap();
    assert_eq!(mine, "mine\n");
}

#[test]
fn a_branch_of_the_person_is_no_branch_of_a_variant() {
    let lost = Lost::after(|_| {});
    lost.repo.git(&["branch", "feature-x"]);
    let own = lost.is_kept();
    assert!(own.made_its_branch, "{:?} was made for it", own.branch);
    support::git(&lost.slot.path, &["switch", "--quiet", "feature-x"]);
    support::write(&lost.slot.path, "new.txt", b"new\n");
    let kept = lost.is_kept();
    assert_eq!(kept.branch.as_deref(), Some("feature-x"));
    assert!(!kept.made_its_branch);
    assert_eq!(lost.retires(&kept), Retired::Left);
    lost.brings_back(&kept);
    let again = lost.is_kept();
    assert!(!again.made_its_branch, "nor after it came back");
}

#[test]
fn a_copy_that_stays_keeps_what_it_was_given() {
    let lost = Lost::after(|_| {});
    lost.repo.write("keys.db", "KEY=1\n");
    lost.repo.write(".worktreeinclude", "keys.db\n");
    let left_out = lost.pool.brings_along(lost.slot.index).unwrap();
    assert!(left_out.is_empty(), "{left_out:?}");
    assert!(lost.slot.path.join("keys.db").is_file());
    let kept = lost.is_kept();
    support::write(&lost.slot.path, "notes.db", b"only here\n");
    let own = StaysFor::OwnFiles(vec!["notes.db".to_owned()]);
    lost.stays_for(&kept, own);
    let keys = fs::read_to_string(lost.slot.path.join("keys.db")).unwrap();
    assert_eq!(keys, "KEY=1\n");
}

fn commits(copy: &Path, file: &str, text: &str) {
    support::write(copy, file, text.as_bytes());
    support::git(copy, &["add", "-A"]);
    support::git(copy, &["commit", "--quiet", "-m", file]);
}

fn off_its_branch(copy: &Path) {
    support::git(copy, &["switch", "--quiet", "--detach"]);
    an_hour_of_work(copy);
}

fn stops_at_a_conflict(copy: &Path, rebase: &[&str]) {
    let stopped = support::try_git(copy, rebase);
    assert!(!stopped.status.success(), "it stops at a conflict");
}

fn begins_theirs(copy: &Path) {
    support::git(copy, &["switch", "--quiet", "-c", "theirs"]);
    commits(copy, "shared.txt", "theirs\n");
    support::git(copy, &["switch", "--quiet", "task/a"]);
}

fn halfway_through_a_rebase(copy: &Path) {
    begins_theirs(copy);
    commits(copy, "shared.txt", "mine\n");
    stops_at_a_conflict(copy, &["rebase", "theirs"]);
    support::write(copy, "new.txt", b"new\n");
}

fn halfway_with_edits_put_aside(copy: &Path) {
    begins_theirs(copy);
    commits(copy, "own.txt", "own\n");
    commits(copy, "shared.txt", "mine\n");
    support::write(copy, "goes.txt", b"put aside\n");
    stops_at_a_conflict(copy, &["rebase", "--autostash", "theirs"]);
}

fn halfway_through_a_bisect(copy: &Path) {
    for step in ["one", "two", "three", "four"] {
        commits(copy, "step.txt", step);
    }
    support::git(copy, &["bisect", "start", "HEAD", "HEAD~4"]);
    support::write(copy, "shared.txt", b"changed\n");
}

#[test]
fn a_copy_off_its_branch_comes_back_byte_for_byte() {
    let ways: [fn(&Path); 3] = [
        off_its_branch,
        halfway_through_a_rebase,
        halfway_through_a_bisect,
    ];
    for work in ways {
        let lost = Lost::after(work);
        let before = everything_in(&lost.slot.path);
        let kept = lost.is_kept();
        assert_eq!(kept.branch, None);
        assert_eq!(lost.retires(&kept), Retired::Left);
        let back = lost.brings_back(&kept);
        assert_eq!(everything_in(&back), before);
        let head = support::git(&back, &["rev-parse", "HEAD"]);
        assert_eq!(Some(head), kept.head);
        assert!(lost.pool.needs_no_keepsake(LOSER, &kept).unwrap());
        let again = lost.is_kept();
        assert_eq!(again.branch.as_deref(), Some("task/kept"));
        assert!(again.made_its_branch);
    }
}

#[test]
fn edits_come_back_even_when_the_commit_they_stood_on_is_gone() {
    let lost = Lost::after(|copy| {
        support::git(copy, &["switch", "--quiet", "-c", "aside"]);
        commits(copy, "aside.txt", "aside\n");
        support::git(copy, &["switch", "--quiet", "--detach"]);
        support::write(copy, "shared.txt", b"changed\n");
    });
    let before = everything_in(&lost.slot.path);
    let kept = lost.is_kept();
    assert_eq!(lost.retires(&kept), Retired::Left);
    lost.repo.git(&["branch", "--quiet", "-D", "aside"]);
    lost.repo
        .git(&["reflog", "expire", "--expire=now", "--all"]);
    lost.repo.git(&["gc", "--quiet", "--prune=now"]);
    assert_eq!(everything_in(&lost.brings_back(&kept)), before);
}

#[test]
fn edits_a_rebase_put_aside_keep_the_copy_and_leave_on_a_branch() {
    let lost = Lost::after(halfway_with_edits_put_aside);
    let kept = lost.is_kept();
    lost.stays_for(&kept, StaysFor::LooseCommits);
    let before = everything_in(&lost.slot.path);
    let kept = lost
        .pool
        .takes_away(lost.slot.index, LOSER, &lost.base, |_| {})
        .unwrap();
    assert!(!lost.slot.path.exists());
    assert_eq!(kept.branch.as_deref(), Some("task/kept"));
    let aside = lost.repo.git(&["show", "task/kept-2:goes.txt"]);
    assert_eq!(aside, "put aside");
    assert_eq!(everything_in(&lost.brings_back(&kept)), before);
}

#[test]
fn commits_a_bisect_began_from_keep_the_copy() {
    let lost = Lost::after(|copy| {
        for step in ["one", "two", "three", "four"] {
            commits(copy, "step.txt", step);
        }
        support::git(copy, &["switch", "--quiet", "--detach"]);
        commits(copy, "step.txt", "five");
        support::git(copy, &["bisect", "start", "HEAD", "HEAD~5"]);
    });
    let kept = lost.is_kept();
    assert_ne!(kept.head, None);
    lost.stays_for(&kept, StaysFor::LooseCommits);
}
