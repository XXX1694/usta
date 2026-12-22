use std::time::Duration;

use crate::state::{LaneIs, LaneState, RunIs, RunState, StepIs};

const LONGEST: usize = 1_500;
const MOST_DIFFERENCES: usize = 6;

fn seconds(time: Option<Duration>) -> String {
    time.map_or_else(String::new, |time| format!("{:.0} s", time.as_secs_f32()))
}

fn took(lane: &LaneState) -> Duration {
    lane.steps.iter().filter_map(|step| step.took).sum()
}

fn failed(run: &RunState) -> Vec<(&LaneState, Option<usize>, &str)> {
    run.lanes
        .iter()
        .filter_map(|lane| match &lane.state {
            LaneIs::Failed { step, why } => Some((lane, *step, why.as_str())),
            _ => None,
        })
        .collect()
}

fn at_step(run: &RunState, step: Option<usize>) -> String {
    match step {
        Some(step) => {
            let words = run.steps.get(step).map_or("", String::as_str);
            format!("at step {} ({words})", step + 1)
        }
        None => "before the first step".to_owned(),
    }
}

fn counted(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

pub(crate) fn conclude(run: &RunState) -> String {
    let all = run.lanes.len();
    let passed = run
        .lanes
        .iter()
        .filter(|lane| lane.state == LaneIs::Passed)
        .count();
    let failures = failed(run);
    let mut said = Vec::new();
    match (run.is, failures.as_slice()) {
        (RunIs::Stopped, _) => said.push(format!(
            "{} was stopped, {passed} of {} had passed.",
            run.scenario,
            counted(all, "lane", "lanes")
        )),
        (_, []) => said.push(format!(
            "{} passed on {} in {}.",
            run.scenario,
            if all == 1 {
                run.lanes[0].name.clone()
            } else {
                format!("all {all} lanes")
            },
            seconds(run.took)
        )),
        (_, [(lane, step, why), rest @ ..]) => {
            if all > 1 {
                said.push(format!(
                    "{} passed on {passed} of {all} lanes.",
                    run.scenario
                ));
            }
            said.push(format!(
                "{} failed {}: {why}.",
                lane.name,
                at_step(run, *step)
            ));
            if !rest.is_empty() && rest.iter().all(|(_, other, _)| other == step) {
                said.push(
                    "Every failed lane stops at the same step, so look at the app or the \
                     scenario first, not at a device."
                        .to_owned(),
                );
            } else if rest.is_empty() && passed > 0 {
                said.push(format!(
                    "The other {} passed this step, so it is about this device or its settings.",
                    if passed == 1 { "lane" } else { "lanes" }
                ));
            } else if !rest.is_empty() {
                said.push(format!(
                    "{} more failed at other steps.",
                    counted(rest.len(), "lane", "lanes")
                ));
            }
        }
    }
    if failures.is_empty()
        && let Some(first) = run.differences.first()
    {
        said.push(format!(
            "{}, the first at step {}: {}",
            counted(run.differences.len(), "difference", "differences"),
            first.step + 1,
            first.words
        ));
    }
    let unchecked = run.lanes.first().map_or(0, |lane| {
        let unchecked = |step: &&crate::state::StepState| step.is == StepIs::NotChecked;
        lane.steps.iter().filter(unchecked).count()
    });
    if unchecked > 0 {
        said.push(format!(
            "{} not compared: the scenario has nothing to compare with.",
            counted(unchecked, "check was", "checks were")
        ));
    }
    let left = run.lanes.iter().flat_map(|lane| &lane.left_changed);
    said.extend(left.cloned());
    said.join(" ")
}

fn lane_line(run: &RunState, lane: &LaneState) -> String {
    let all = run.steps.len();
    let state = match &lane.state {
        LaneIs::New => "has not begun".to_owned(),
        LaneIs::Waiting { why } => why.trim_end_matches('.').to_lowercase(),
        LaneIs::Preparing => "gets its device ready".to_owned(),
        LaneIs::Playing { step } => format!("runs step {} of {all}", step + 1),
        LaneIs::Tidying => "puts its settings back".to_owned(),
        LaneIs::Passed => format!("passed, {all} steps, {}", seconds(Some(took(lane)))),
        LaneIs::Stopped => "stopped".to_owned(),
        LaneIs::Failed { step, why } => format!("FAILED {}: {why}", at_step(run, *step)),
    };
    format!("- {}: {state}", lane.name)
}

pub fn result(run: &RunState) -> String {
    let over = run.lanes.iter().filter(|lane| lane.state.is_over()).count();
    let mut lines = vec![if run.is == RunIs::Going {
        let all = run.lanes.len();
        format!(
            "{} is running, {over} of {all} lanes are over.",
            run.scenario
        )
    } else {
        run.conclusion.clone()
    }];
    lines.extend(run.lanes.iter().map(|lane| lane_line(run, lane)));
    if !run.differences.is_empty() {
        lines.push("Differences:".to_owned());
        let shown = run.differences.iter().take(MOST_DIFFERENCES);
        lines.extend(shown.map(|it| format!("- step {}: {}", it.step + 1, it.words)));
        let more = run.differences.len().saturating_sub(MOST_DIFFERENCES);
        if more > 0 {
            lines.push(format!("- and {more} more in the report"));
        }
    }
    let report = run
        .report
        .as_ref()
        .map(|report| format!("\nReport: {}", report.display()))
        .unwrap_or_default();
    let room = LONGEST.saturating_sub(report.chars().count());
    let text = lines.join("\n");
    if text.chars().count() <= room {
        return text + &report;
    }
    let kept: String = text.chars().take(room.saturating_sub(1)).collect();
    format!("{kept}…{report}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{Difference, DifferenceIs, StepState};

    fn run(lanes: &[(&str, LaneIs)]) -> RunState {
        RunState {
            scenario: "Sign in".to_owned(),
            is: RunIs::Failed,
            took: Some(Duration::from_secs(42)),
            steps: vec!["Tap \"Email\"".to_owned(), "Tap \"Sign in\"".to_owned()],
            lanes: lanes
                .iter()
                .map(|(name, state)| LaneState {
                    name: (*name).to_owned(),
                    state: state.clone(),
                    steps: vec![StepState::default(); 2],
                    ..LaneState::default()
                })
                .collect(),
            ..RunState::default()
        }
    }

    fn failed(step: usize) -> LaneIs {
        LaneIs::Failed {
            step: Some(step),
            why: "looked for x, the screen shows y".to_owned(),
        }
    }

    #[test]
    fn the_conclusion_says_where_to_look() {
        let one = conclude(&run(&[
            ("A", LaneIs::Passed),
            ("B", failed(1)),
            ("C", LaneIs::Passed),
        ]));
        assert_eq!(
            one,
            "Sign in passed on 2 of 3 lanes. B failed at step 2 (Tap \"Sign in\"): looked for x, \
             the screen shows y. The other lanes passed this step, so it is about this device or \
             its settings."
        );
        let same = conclude(&run(&[("A", failed(1)), ("B", failed(1))]));
        assert!(same.contains("not at a device"), "{same}");
        let mut all = run(&[("A", LaneIs::Passed), ("B", LaneIs::Passed)]);
        all.is = RunIs::Passed;
        assert_eq!(conclude(&all), "Sign in passed on all 2 lanes in 42 s.");
    }

    #[test]
    fn the_text_for_the_agent_stays_short_and_keeps_the_path() {
        let long = LaneIs::Failed {
            step: Some(0),
            why: "looked for a very long thing ".repeat(20),
        };
        let mut run = run(&[("A", long.clone()), ("B", long.clone()), ("C", long)]);
        run.differences = vec![
            Difference {
                step: 0,
                lane: 0,
                is: DifferenceIs::Text,
                words: "A shows \"1\", the others \"2\".".to_owned(),
            };
            40
        ];
        run.report = Some("/data/reports/1/report.html".into());
        run.conclusion = conclude(&run);
        let text = result(&run);
        assert!(text.chars().count() <= LONGEST, "{}", text.chars().count());
        assert!(text.ends_with("Report: /data/reports/1/report.html"));
    }
}
