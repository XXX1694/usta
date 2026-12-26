use std::collections::{HashMap, HashSet};

use crate::support::Repo;
use crate::support::log;
use crate::support::log::{Reading, Script, assert_told_of_its_branches, look, read};
use ade_git::{History, MOST_LANES, Part, View};

fn row(history: &History, subject: &str) -> usize {
    let mut commits = history.commits().iter();
    commits
        .position(|commit| commit.subject.as_ref() == subject)
        .unwrap_or_else(|| panic!("{subject} is not drawn"))
}

fn bends_at(history: &History, subject: &str) -> usize {
    let from = row(history, subject);
    let lane = history.lane(from);
    let below = |at: usize, part: Part| {
        let mut lines = history.lines(at).iter();
        lines.any(|line| line.lane == lane && line.part == part)
    };
    if !below(from, Part::Below) {
        return from;
    }
    let mut rows = from + 1..history.len();
    rows.find(|at| below(*at, Part::Above)).unwrap()
}

#[test]
fn a_branch_keeps_its_line_down_to_the_commit_it_left() {
    let repo = Repo::empty();
    let mut script = Script::new();
    let root = script.commit("main", "root", &[]);
    let base = script.commit("main", "base", &[root]);
    for side in ["login", "dark"] {
        let first = script.commit(side, &format!("{side} one"), &[base]);
        script.commit(side, &format!("{side} two"), &[first]);
    }
    script.put_into(&repo.root);
    repo.git(&["reset", "--quiet", "--hard", "dark"]);
    repo.git(&["checkout", "--quiet", "dark"]);
    let few = look(&repo.root, View::default());
    assert_told_of_its_branches(&repo.root, &few);
    assert_eq!(few.lane(row(&few, "dark one")), 0);
    assert_eq!(
        bends_at(&few, "login one"),
        row(&few, "base"),
        "it started there"
    );

    let made = log::commit_later(&repo.root, "dark", 1);
    repo.git(&["update-ref", "refs/heads/dark", &made]);
    let after = few.after(&repo.root).unwrap();
    assert_told_of_its_branches(&repo.root, &after);
    assert_eq!(bends_at(&after, "login one"), row(&after, "base"));
}

#[test]
fn a_line_that_would_be_the_fifth_turns_at_once() {
    let repo = Repo::empty();
    let mut script = Script::new();
    let root = script.commit("main", "root", &[]);
    let base = script.commit("main", "base", &[root]);
    let long: Vec<usize> = (0..3)
        .map(|side| script.commit(&format!("long-{side}"), &format!("begin {side}"), &[root]))
        .collect();
    script.commit("late", "late", &[base]);
    for (side, from) in long.iter().enumerate() {
        script.commit(&format!("long-{side}"), &format!("end {side}"), &[*from]);
    }
    script.commit("main", "after", &[base]);
    script.put_into(&repo.root);
    repo.git(&["reset", "--quiet", "--hard", "main"]);
    let every = read(&repo.root);
    log::assert_told(&repo.root, &every);
    assert_eq!(every.width(), 5, "the branches themselves need five here");
    assert_eq!(bends_at(&every, "late"), row(&every, "late"));
}

#[test]
fn a_merge_goes_down_to_the_commit_it_brought_and_not_into_the_line_above_it() {
    let repo = Repo::empty();
    let mut script = Script::new();
    let root = script.commit("main", "root", &[]);
    let side = script.commit("side", "side", &[root]);
    let brought = script.commit("main", "brought", &[root]);
    let above = script.commit("main", "mine", &[brought]);
    let merge = script.commit("side", "merge", &[side, brought]);
    script.commit("main", "newest", &[above]);
    script.commit("side", "after", &[merge]);
    script.put_into(&repo.root);
    repo.git(&["reset", "--quiet", "--hard", "main"]);
    let every = read(&repo.root);
    log::assert_told(&repo.root, &every);
    let at = row(&every, "merge");
    let mut lines = every.lines(at).iter();
    let link = lines.find(|line| line.merges && line.part == Part::Below);
    let lane = link.unwrap().lane;
    assert!(lane > every.lane(at) && every.lane(row(&every, "brought")) == 0);
    let mut lines = every.lines(row(&every, "brought")).iter();
    assert!(lines.any(|line| line.lane == lane && line.part == Part::Above));
}

#[test]
fn a_line_without_a_lane_of_its_own_ends_at_its_own_commit() {
    let repo = Repo::empty();
    let mut script = Script::new();
    let root = script.commit("main", "root", &[]);
    let brought = script.commit("other", "brought", &[root]);
    let mut main = root;
    let left: Vec<usize> = (0..MOST_LANES + 2)
        .map(|step| {
            main = script.commit("main", &format!("step {step}"), &[main]);
            main
        })
        .collect();
    let mine = script.commit("other", "mine", &[brought]);
    for (side, from) in left.iter().enumerate() {
        script.commit(&format!("side-{side}"), &format!("side {side}"), &[*from]);
    }
    script.commit("main", "merge", &[main, brought]);
    script.commit("other", "newest", &[mine]);
    script.put_into(&repo.root);
    repo.git(&["reset", "--quiet", "--hard", "main"]);
    let every = log::assert_same(&repo.root);
    log::assert_no_dot_under_a_line(&every);
    log::assert_no_row_costs_more_than_the_lanes(&every);
    let link = |at: usize, part: Part| {
        let mut lines = every.lines(at).iter();
        lines.find(|line| line.merges && line.part == part)
    };
    let from = link(row(&every, "merge"), Part::Below).unwrap();
    let to = link(row(&every, "brought"), Part::Above).unwrap();
    assert!(from.lane >= MOST_LANES, "every lane is taken here");
    assert_eq!(from.lane, to.lane);
}

struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        usize::try_from(self.0 >> 33).unwrap() % sides
    }
}

struct Shape {
    branches: usize,
    steps: usize,
    sides: usize,
}

fn told_by_dice(dice: &mut Dice, shape: &Shape) -> (Script, usize) {
    let mut script = Script::new();
    let mut tips = vec![script.commit("b0", "root", &[])];
    for step in 0..shape.steps {
        let on = dice.roll(tips.len());
        let from = tips[dice.roll(tips.len())];
        match dice.roll(shape.sides) {
            0 if tips.len() < shape.branches => {
                let branch = format!("b{}", tips.len());
                tips.push(script.commit(&branch, &format!("leave {step}"), &[from]));
            }
            1 if from != tips[on] => {
                let parents = [tips[on], from];
                tips[on] = script.commit(&format!("b{on}"), &format!("merge {step}"), &parents);
            }
            _ => {
                let own = tips[on];
                tips[on] = script.commit(&format!("b{on}"), &format!("work {step}"), &[own]);
            }
        }
    }
    (script, tips.len())
}

fn assert_all_of_it_is_what_git_tells(seed: u64, shape: &Shape) -> u16 {
    let mut dice = Dice(seed);
    let repo = Repo::empty();
    let (script, branches) = told_by_dice(&mut dice, shape);
    script.put_into(&repo.root);
    repo.git(&["checkout", "--quiet", "-f", "b0"]);
    let mut few = look(&repo.root, View::default());
    let mut every = read(&repo.root);
    let width = every.width();
    for drawn in [&few, &every] {
        log::assert_a_lane_rests_before_it_is_taken_again(drawn);
    }
    for minutes in 0..4 {
        assert_told_of_its_branches(&repo.root, &few);
        log::assert_told(&repo.root, &every);
        log::assert_no_dot_under_a_line(&every);
        log::assert_no_row_costs_more_than_the_lanes(&every);
        log::assert_merges_meet_what_they_brought(&few);
        log::assert_merges_meet_what_they_brought(&every);
        let branch = format!("b{}", dice.roll(branches));
        let made = log::commit_later(&repo.root, &branch, minutes);
        repo.git(&["update-ref", &format!("refs/heads/{branch}"), &made]);
        few = few.after(&repo.root).unwrap();
        every = every.after(&repo.root).unwrap();
    }
    width
}

#[test]
fn histories_nobody_thought_of_are_what_git_tells() {
    let shape = Shape {
        branches: 7,
        steps: 45,
        sides: 6,
    };
    for seed in 1..=20 {
        assert_all_of_it_is_what_git_tells(seed, &shape);
    }
}

#[test]
fn histories_with_more_lines_than_lanes_are_what_git_tells() {
    let shape = Shape {
        branches: 90,
        steps: 400,
        sides: 3,
    };
    for seed in 21..=32 {
        let width = assert_all_of_it_is_what_git_tells(seed, &shape);
        assert!(width > MOST_LANES, "{seed} is not wide enough: {width}");
    }
}

#[test]
fn the_first_part_of_a_wide_history_ends_its_lines_where_git_does() {
    let shape = Shape {
        branches: 90,
        steps: 1_200,
        sides: 3,
    };
    for seed in 33..=35 {
        let repo = Repo::empty();
        let (script, _) = told_by_dice(&mut Dice(seed), &shape);
        script.put_into(&repo.root);
        repo.git(&["checkout", "--quiet", "-f", "b0"]);
        let mut first = None;
        ade_git::read_log(&repo.root, |part| first = Some(part)).unwrap();
        let part = Reading::of(first.unwrap(), View::of_every_branch(), None);
        assert!(!part.is_whole() && part.width() > MOST_LANES);
        let theirs: HashMap<_, _> = log::told_by_git(&repo.root).into_iter().collect();
        let drawn = log::drawn(&part);
        let read: HashSet<_> = drawn.iter().map(|(commit, _)| commit).collect();
        for (at, (commit, ours)) in drawn.iter().enumerate() {
            let mut parents = theirs[commit].clone();
            parents.retain(|parent| read.contains(parent));
            assert_eq!(*ours, parents, "{seed}: row {at}");
        }
        log::assert_no_dot_under_a_line(&part);
    }
}
