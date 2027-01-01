use std::path::Path;

use chrono::TimeDelta;
use gpui_kit::TestAppContext;

use crate::edit_out_of_sight::{Edited, MENU, NOTHING_LEFT, edited, stashes};
use crate::support::repo::{git, write};
use crate::support::wait_until;

const OTHER: &str = "other.txt";

fn stash_of_some_seconds_ago(root: &Path) {
    stashes(root, TimeDelta::seconds(5), &[]);
}

impl Edited<'_> {
    fn comes_back_into_sight(&mut self) {
        let (cockpit, known) = (self.desk.cockpit.clone(), self.of.clone());
        wait_until(self.desk.cx, "git to show the edit again", |cx| {
            cockpit.read_with(cx, |cockpit, _| {
                cockpit.has_loose_work(&known) == Some(true)
            })
        });
        self.waits_for_git_to_show(1);
    }
}

#[gpui_kit::test]
fn an_edit_thrown_away_while_its_copy_lies_in_the_stash_is_not_taken_for_undone(
    cx: &mut TestAppContext,
) {
    let mut seen = edited(MENU, cx);

    stash_of_some_seconds_ago(&seen.root);
    seen.is_out_of_sight();
    seen.says_that_the_work_lives_on();

    git(&seen.root, &["stash", "apply", "--quiet"]);
    seen.comes_back_into_sight();
    git(&seen.root, &["checkout", "--quiet", "--", MENU]);
    seen.is_out_of_sight();

    seen.says_that_the_work_lives_on();
    let kept = git(&seen.root, &["stash", "show", "-p"]);
    assert!(kept.contains("cappuccino"), "the stash holds the copy");
}

#[gpui_kit::test]
fn an_edit_thrown_away_after_the_stash_was_emptied_holds_no_change(cx: &mut TestAppContext) {
    let mut seen = edited(MENU, cx);

    stash_of_some_seconds_ago(&seen.root);
    seen.is_out_of_sight();
    git(&seen.root, &["stash", "pop", "--quiet"]);
    seen.comes_back_into_sight();
    git(&seen.root, &["checkout", "--quiet", "--", MENU]);
    seen.is_out_of_sight();

    seen.waits_for_the_row(NOTHING_LEFT);
    assert_eq!(git(&seen.root, &["stash", "list"]), "");
}

#[gpui_kit::test]
fn an_edit_thrown_away_beside_a_stash_of_another_file_holds_no_change(cx: &mut TestAppContext) {
    let mut seen = edited(MENU, cx);
    write(&seen.root, OTHER, "aside\n");
    stashes(&seen.root, TimeDelta::seconds(5), &["-u", "--", OTHER]);
    seen.sees_the_edit_beside_a_stash();

    git(&seen.root, &["checkout", "--quiet", "--", MENU]);
    seen.is_out_of_sight();

    seen.waits_for_the_row(NOTHING_LEFT);
    assert_eq!(git(&seen.root, &["stash", "list"]).lines().count(), 1);
}

#[gpui_kit::test]
fn an_edit_thrown_away_beside_a_stash_of_another_copy_holds_no_change(cx: &mut TestAppContext) {
    let mut seen = edited(MENU, cx);
    let copy = seen.root.with_file_name("aside");
    let place = copy.to_str().unwrap();
    git(
        &seen.root,
        &["worktree", "add", "--quiet", "-b", "aside", place],
    );
    write(&copy, OTHER, "aside\n");
    stashes(&copy, TimeDelta::seconds(5), &["-u", "--", OTHER]);
    seen.sees_the_edit_beside_a_stash();

    git(&seen.root, &["checkout", "--quiet", "--", MENU]);
    seen.is_out_of_sight();

    seen.waits_for_the_row(NOTHING_LEFT);
    let kept = git(
        &seen.root,
        &["stash", "show", "--include-untracked", "--name-only"],
    );
    assert_eq!(
        kept, OTHER,
        "the stash of the other copy is the top one here"
    );
}
