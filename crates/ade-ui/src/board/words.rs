use std::time::Duration;

use ade_board::{Difference, DifferenceIs, LaneIs, LaneState, Limit, RunIs, RunState, StepIs};
use chrono::{NaiveDate, NaiveDateTime, TimeDelta};

use crate::format::counted;

const WAITS: &str = "Waits: ";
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
        (RunIs::Going, _) if passed == 0 => "running".to_owned(),
        (RunIs::Passed, 1) => "passed".to_owned(),
        (RunIs::Failed, 1) => "failed".to_owned(),
        (RunIs::Stopped, _) if passed == 0 => "stopped".to_owned(),
        (RunIs::Stopped, _) => format!("stopped, {passed} of {all} lanes passed"),
        (RunIs::Passed, 2) if passed == all => "both lanes passed".to_owned(),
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
        (0, 0) if run.is == RunIs::Going => Some("Writes the report".to_owned()),
        (0, 0) => None,
        (1, 0) => Some("The last lane runs".to_owned()),
        (going, 0) => Some(format!("{going} at once on this Mac")),
        (0, waiting) => Some(format!("{waiting} {wait} for a place on this Mac")),
        (going, waiting) => Some(format!("{going} at once on this Mac, {waiting} {wait}")),
    }
}

fn why_it_waits(why: &str) -> String {
    let bare = why.strip_prefix(WAITS).unwrap_or(why).trim_end_matches('.');
    let mut letters = bare.chars();
    let first = letters.next();
    let is_a_name = letters.clone().next().is_some_and(char::is_uppercase);
    match first {
        Some(first) if !is_a_name => first.to_uppercase().chain(letters).collect(),
        _ => bare.to_owned(),
    }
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
        Cell::Passed if time.is_empty() => "passed".to_owned(),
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

pub fn the_rest_of(run: &RunState) -> &str {
    let told = [" passed on ", " was stopped, "];
    let said = run.conclusion.strip_prefix(run.scenario.as_str());
    let repeats = said.filter(|said| told.iter().any(|told| said.starts_with(told)));
    match repeats {
        Some(said) => said.split_once(". ").map_or("", |(_, rest)| rest),
        None => &run.conclusion,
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

#[cfg(test)]
mod tests {
    use super::*;

    fn run(is: RunIs, states: &[LaneIs]) -> RunState {
        RunState {
            scenario: "Buy a ticket".to_owned(),
            is,
            lanes: states
                .iter()
                .map(|state| LaneState {
                    name: "iPhone 17 Pro".to_owned(),
                    state: state.clone(),
                    ..LaneState::default()
                })
                .collect(),
            ..RunState::default()
        }
    }

    #[test]
    fn the_name_of_a_run_says_how_it_went() {
        use LaneIs::{Passed, Playing, Stopped};
        let plays = Playing { step: 0 };
        let told = |is, states: &[LaneIs]| headline(&run(is, states));
        let two = [plays.clone(), plays.clone()];
        assert_eq!(told(RunIs::Going, &two), "Buy a ticket on 2 lanes");
        assert_eq!(told(RunIs::Going, &two[..1]), "Buy a ticket on 1 lane");
        assert_eq!(
            told(RunIs::Going, &[Passed, plays]),
            "Buy a ticket, 1 of 2 lanes passed"
        );
        assert_eq!(
            told(RunIs::Passed, &[Passed, Passed]),
            "Buy a ticket, both lanes passed"
        );
        assert_eq!(told(RunIs::Passed, &[Passed]), "Buy a ticket, passed");
        assert_eq!(
            told(RunIs::Passed, &[Passed, Stopped]),
            "Buy a ticket, 1 of 2 lanes passed"
        );
        assert_eq!(told(RunIs::Stopped, &[Stopped]), "Buy a ticket, stopped");
    }

    #[test]
    fn the_queue_is_told_in_words_with_its_reason() {
        let waits = |why: &str| LaneIs::Waiting {
            why: why.to_owned(),
        };
        let run = run(
            RunIs::Going,
            &[
                LaneIs::Preparing,
                waits("Waits: iPhone 17 Pro runs another lane."),
                waits("Waits for a place: 3 devices run."),
            ],
        );
        assert_eq!(
            queue(&run).as_deref(),
            Some("1 at once on this Mac, 2 wait")
        );
        let note = queue_note(&run, Limit::of_this_mac());
        assert!(note.starts_with("This Mac ("), "{note}");
        assert!(note.contains("iPhone 17 Pro: iPhone 17 Pro runs another lane."));
        assert!(note.contains("Waits for a place: 3 devices run."));
    }

    #[test]
    fn a_run_that_goes_always_says_something_under_its_name() {
        let told = |states: &[LaneIs]| queue(&run(RunIs::Going, states)).unwrap_or_default();
        let (passed, playing) = (LaneIs::Passed, LaneIs::Playing { step: 0 });
        assert_eq!(
            told(&[playing.clone(), playing.clone()]),
            "2 at once on this Mac"
        );
        assert_eq!(told(&[passed.clone(), playing]), "The last lane runs");
        assert_eq!(told(&[passed]), "Writes the report");
    }

    #[test]
    fn the_conclusion_does_not_repeat_the_headline() {
        let mut run = run(RunIs::Failed, &[LaneIs::Passed]);
        run.conclusion = "Buy a ticket passed on 4 of 6 lanes. Pixel failed at step 4.".to_owned();
        assert_eq!(the_rest_of(&run), "Pixel failed at step 4.");
        run.conclusion = "Buy a ticket passed on all 6 lanes in 8 s.".to_owned();
        assert_eq!(the_rest_of(&run), "");
        run.conclusion = "Web page failed before the first step: no app.".to_owned();
        assert_eq!(the_rest_of(&run), run.conclusion);
    }

    #[test]
    fn a_time_says_its_day() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap_or_default();
        let told = |begun: &str| when(begun_at(begun), today);
        assert_eq!(told("2026-12-22 16:47"), "Today 16:47");
        assert_eq!(told("2026-12-21 09:05"), "Yesterday 09:05");
        assert_eq!(told("2026-12-03 09:05"), "3 Dec 09:05");
        assert_eq!(told("long ago"), "");
        assert_eq!(seconds(Duration::from_millis(400)), "0.4 s");
        assert_eq!(seconds(Duration::from_secs(66)), "1 min 6 s");
        assert_eq!(
            listed(&["iOS", "Android", "the web"]),
            "iOS, Android and the web"
        );
    }
}
