use std::time::Duration;

use ade_board::{Difference, DifferenceIs, LaneIs, LaneState, Limit, RunIs, RunState, StepIs};
use chrono::{NaiveDate, NaiveDateTime, TimeDelta};

use crate::format::counted;

const WAITS: [&str; 2] = ["Waits: ", "Waits "];
const BEGUN: &str = "%Y-%m-%d %H:%M";
const FIX_IT: &str = "Please find the cause and fix it.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    Rests,
    Works,
    Passed,
    Failed,
    Stopped,
    Yours,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Ahead,
    Now,
    Passed,
    Differs,
    NotCompared,
    Failed,
    NotReached,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Ahead,
    Quiet,
    Loud,
}

pub fn lanes(count: usize) -> String {
    counted(count, "lane")
}

fn passed(run: &RunState) -> usize {
    let passed = |lane: &&LaneState| lane.state == LaneIs::Passed;
    run.lanes.iter().filter(passed).count()
}

pub fn result(run: &RunState) -> String {
    let (all, passed) = (run.lanes.len(), passed(run));
    match (run.is, all) {
        (RunIs::Going, 1) => "is running".to_owned(),
        (RunIs::Passed, 1) => "passed".to_owned(),
        (RunIs::Failed, 1) => "failed".to_owned(),
        (RunIs::Stopped, _) if passed == 0 => "stopped".to_owned(),
        (RunIs::Stopped, _) => format!("stopped, {passed} of {all} lanes passed"),
        (RunIs::Passed, _) if passed == all => format!("all {all} lanes passed"),
        _ => format!("{passed} of {all} lanes passed"),
    }
}

pub fn headline(run: &RunState) -> String {
    if run.is == RunIs::Going && passed(run) == 0 {
        return format!("{} on {}", run.scenario, lanes(run.lanes.len()));
    }
    format!("{}, {}", run.scenario, result(run))
}

fn is_waiting(lane: &LaneState) -> bool {
    matches!(lane.state, LaneIs::New | LaneIs::Waiting { .. })
}

pub fn queue(run: &RunState) -> Option<String> {
    let waiting = run.lanes.iter().filter(|lane| is_waiting(lane)).count();
    let over = run.lanes.iter().filter(|lane| lane.state.is_over()).count();
    let going = run.lanes.len() - waiting - over;
    let wait = if waiting == 1 { "waits" } else { "wait" };
    match (going, waiting) {
        (0, 0) => None,
        (going, 0) => Some(format!("{going} at once on this Mac")),
        (0, waiting) => Some(format!("{waiting} {wait} for a place on this Mac")),
        (going, waiting) => Some(format!("{going} at once on this Mac, {waiting} {wait}")),
    }
}

fn why_it_waits(why: &str) -> String {
    let bare = WAITS.iter().find_map(|said| why.strip_prefix(said));
    let bare = bare.unwrap_or(why).trim_end_matches('.');
    let mut letters = bare.chars();
    let first = letters.next().map(char::to_uppercase);
    first.into_iter().flatten().chain(letters).collect()
}

pub fn queue_note(run: &RunState, limit: Limit) -> String {
    let waiting = run.lanes.iter().filter_map(|lane| match &lane.state {
        LaneIs::Waiting { why } => Some(format!("{}: {}.", lane.name, why_it_waits(why))),
        _ => None,
    });
    let lines: Vec<String> = [limit.words()].into_iter().chain(waiting).collect();
    lines.join("\n")
}

pub fn seconds(time: Duration) -> String {
    let whole = time.as_secs();
    match whole {
        0 => format!("{:.1} s", time.as_secs_f32()),
        1..=59 => format!("{whole} s"),
        _ if whole.is_multiple_of(60) => format!("{} min", whole / 60),
        _ => format!("{} min {} s", whole / 60, whole % 60),
    }
}

fn took(lane: &LaneState) -> Duration {
    lane.steps.iter().filter_map(|step| step.took).sum()
}

pub fn lane_says(run: &RunState, lane: &LaneState, is_yours: bool) -> (Sign, String) {
    if is_yours && !lane.state.is_over() {
        return (Sign::Yours, "Yours, the lane waits".to_owned());
    }
    match &lane.state {
        LaneIs::New => (Sign::Rests, "Has not begun".to_owned()),
        LaneIs::Waiting { why } => (Sign::Rests, why_it_waits(why)),
        LaneIs::Preparing => (Sign::Works, "Gets ready".to_owned()),
        LaneIs::Playing { step } => {
            let words = run.steps.get(*step).cloned().unwrap_or_default();
            (Sign::Works, words)
        }
        LaneIs::Tidying => (Sign::Works, "Puts the settings back".to_owned()),
        LaneIs::Passed => (Sign::Passed, format!("Passed in {}", seconds(took(lane)))),
        LaneIs::Failed { step: None, .. } => (Sign::Failed, "Did not begin".to_owned()),
        LaneIs::Failed {
            step: Some(step), ..
        } => (Sign::Failed, format!("Failed at step {}", step + 1)),
        LaneIs::Stopped => (Sign::Stopped, "Stopped".to_owned()),
    }
}

pub fn told_apart(run: &RunState, step: usize) -> impl Iterator<Item = &Difference> {
    run.differences
        .iter()
        .filter(move |it| it.step == step && it.is != DifferenceIs::Time)
}

pub fn cell(run: &RunState, lane: usize, step: usize) -> Cell {
    let state = run.lanes.get(lane).and_then(|lane| lane.steps.get(step));
    let differs = || told_apart(run, step).any(|it| it.lane == lane);
    match state.map(|state| state.is).unwrap_or_default() {
        StepIs::Ahead => Cell::Ahead,
        StepIs::Now => Cell::Now,
        StepIs::Failed => Cell::Failed,
        StepIs::NotReached => Cell::NotReached,
        _ if differs() => Cell::Differs,
        StepIs::NotChecked => Cell::NotCompared,
        StepIs::Passed => Cell::Passed,
    }
}

pub fn cell_says(run: &RunState, lane: usize, step: usize) -> String {
    let Some(known) = run.lanes.get(lane) else {
        return String::new();
    };
    let state = known.steps.get(step).cloned().unwrap_or_default();
    let time = state.took.map(seconds).unwrap_or_default();
    let words = match cell(run, lane, step) {
        Cell::Ahead => "still ahead".to_owned(),
        Cell::Now => "at it now".to_owned(),
        Cell::Passed => format!("passed in {time}"),
        Cell::NotCompared => "done, there was nothing to compare with".to_owned(),
        Cell::NotReached => "not reached".to_owned(),
        Cell::Failed => format!("failed, {}", state.why.unwrap_or_default()),
        Cell::Differs => {
            let differs = told_apart(run, step).find(|it| it.lane == lane);
            return differs.map_or_else(String::new, |it| it.words.clone());
        }
    };
    let slow = run
        .differences
        .iter()
        .any(|it| it.step == step && it.lane == lane && it.is == DifferenceIs::Time);
    let slow = if slow {
        ", much slower than the others"
    } else {
        ""
    };
    format!("{}: {words}{slow}", known.name)
}

pub fn tone(run: &RunState, step: usize) -> Tone {
    let mut cells = (0..run.lanes.len()).map(|lane| cell(run, lane, step));
    let mut ahead = true;
    let loud = cells.any(|cell| {
        ahead &= matches!(cell, Cell::Ahead | Cell::NotReached);
        matches!(cell, Cell::Failed | Cell::Differs)
    });
    match (loud, ahead) {
        (true, _) => Tone::Loud,
        (false, true) => Tone::Ahead,
        (false, false) => Tone::Quiet,
    }
}

pub fn for_the_agent(run: &RunState) -> String {
    let mut lines = vec![run.conclusion.clone()];
    if let Some(report) = &run.report {
        lines.push(format!("Report: {}", report.display()));
    }
    if run.is == RunIs::Failed {
        lines.push(FIX_IT.to_owned());
    }
    lines.join("\n")
}

pub fn begun_at(begun: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(begun, BEGUN).ok()
}

pub fn when(begun: Option<NaiveDateTime>, today: NaiveDate) -> String {
    let Some(begun) = begun else {
        return String::new();
    };
    let clock = begun.format("%H:%M");
    let day = begun.date();
    if day == today {
        format!("Today {clock}")
    } else if Some(day) == today.checked_sub_signed(TimeDelta::days(1)) {
        format!("Yesterday {clock}")
    } else {
        format!("{} {clock}", day.format("%-d %b"))
    }
}

pub fn platform(name: &str) -> &str {
    match name {
        "ios" => "iOS",
        "android" => "Android",
        "web" => "the web",
        other => other,
    }
}

pub fn listed(names: &[&str]) -> String {
    match names {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}
