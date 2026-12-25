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

fn failed(run: &RunState) -> Vec<Failure<'_>> {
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

type Failure<'a> = (&'a LaneState, Option<usize>, &'a str);

fn where_to_look(run: &RunState, failures: &[Failure<'_>]) -> Option<String> {
    let (first, step, _) = failures.first()?;
    if failures.iter().any(|(_, other, _)| other != step) {
        let others = failures.len() - 1;
        let more = counted(others, "more lane", "more lanes");
        return Some(format!("{more} failed, not all at the same step."));
    }
    if run.lanes.len() == 1 {
        return None;
    }
    if failures.len() == run.lanes.len() {
        return Some(
            "Every lane stops at this step: look at the app or the scenario, not at a device."
                .to_owned(),
        );
    }
    let only = |same: &dyn Fn(&LaneState) -> bool| {
        let failed = |lane: &LaneState| matches!(lane.state, LaneIs::Failed { .. });
        run.lanes.iter().all(|lane| same(lane) == failed(lane))
    };
    if only(&|lane| lane.device == first.device) {
        return Some(if failures.len() == 1 {
            "Only this device fails.".to_owned()
        } else {
            "It fails in every variant on this device and on no other.".to_owned()
        });
    }
    if !first.variant.is_empty() && only(&|lane| lane.variant == first.variant) {
        return Some(format!("It fails only in the variant {}.", first.variant));
    }
    let others = failures.len() - 1;
    (others > 0).then(|| {
        let more = counted(others, "more lane", "more lanes");
        format!("{more} failed at the same step, the rest passed.")
    })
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
        (_, []) if passed < all => said.push(format!(
            "{} passed on {passed} of {all} lanes, the rest was stopped.",
            run.scenario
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
        (_, [(lane, step, why), ..]) => {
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
            said.extend(where_to_look(run, &failures));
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

fn gist(why: &str) -> &str {
    why.split_once(", the screen shows")
        .map_or(why, |(gist, _)| gist)
}

fn lane_line<'a>(
    run: &RunState,
    lane: &'a LaneState,
    said: &mut Vec<(Option<usize>, &'a str)>,
) -> String {
    let all = run.steps.len();
    let state = match &lane.state {
        LaneIs::New => "has not begun".to_owned(),
        LaneIs::Waiting { why } => why.trim_end_matches('.').to_lowercase(),
        LaneIs::Preparing => "gets its device ready".to_owned(),
        LaneIs::Playing { step } => format!("runs step {} of {all}", step + 1),
        LaneIs::Tidying => "puts its settings back".to_owned(),
        LaneIs::Passed => {
            let steps = counted(all, "step", "steps");
            format!("passed, {steps}, {}", seconds(Some(took(lane))))
        }
        LaneIs::Stopped => "stopped".to_owned(),
        LaneIs::Failed { step, why } => {
            let gist = (*step, gist(why));
            if said.contains(&gist) {
                let place = match step {
                    Some(step) => format!("at step {}", step + 1),
                    None => at_step(run, None),
                };
                format!("FAILED {place}, as said above")
            } else {
                said.push(gist);
                format!("FAILED {}: {why}", at_step(run, *step))
            }
        }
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
    let mut said = Vec::new();
    if run.is != RunIs::Going {
        let first = failed(run).into_iter().next();
        said.extend(first.map(|(_, step, why)| (step, gist(why))));
    }
    for lane in &run.lanes {
        lines.push(lane_line(run, lane, &mut said));
    }
    if !run.differences.is_empty() {
        lines.push("Differences:".to_owned());
        let shown = run.differences.iter().take(MOST_DIFFERENCES);
        lines.extend(shown.map(|it| format!("- step {}: {}", it.step + 1, it.words)));
        let more = run.differences.len().saturating_sub(MOST_DIFFERENCES);
        if more > 0 {
            lines.push(format!("- and {more} more in the report"));
        }
    }
    let unseen = run.lanes.iter().find_map(|lane| lane.unseen.clone());
    lines.extend(unseen);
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
    use crate::heard::{heard, left_in_english};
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
        let told = |lanes: &[(&str, &str, LaneIs)]| {
            let states: Vec<(&str, LaneIs)> = lanes
                .iter()
                .map(|(device, _, state)| (*device, state.clone()))
                .collect();
            let mut run = run(&states);
            for (lane, (device, variant, _)) in run.lanes.iter_mut().zip(lanes) {
                lane.device = (*device).to_owned();
                lane.variant = (*variant).to_owned();
            }
            conclude(&run)
        };
        let passed = LaneIs::Passed;
        let one = told(&[
            ("A", "", passed.clone()),
            ("B", "", failed(1)),
            ("C", "", passed.clone()),
        ]);
        assert_eq!(
            one,
            "Sign in passed on 2 of 3 lanes. B failed at step 2 (Tap \"Sign in\"): looked for x, \
             the screen shows y. Only this device fails."
        );
        let both = |a, b, c, d| {
            told(&[
                ("A", "light", a),
                ("A", "dark", b),
                ("B", "light", c),
                ("B", "dark", d),
            ])
        };
        let ok = || LaneIs::Passed;
        assert!(both(ok(), ok(), failed(1), failed(1)).contains("in every variant on this device"));
        assert!(both(ok(), failed(1), ok(), failed(1)).contains("only in the variant dark"));
        assert!(both(failed(1), ok(), ok(), failed(1)).contains("the rest passed"));
        assert!(both(ok(), failed(0), ok(), failed(1)).contains("not all at the same step"));
        let all = both(failed(1), failed(1), failed(1), failed(1));
        assert!(all.contains("not at a device"), "{all}");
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
    #[test]
    fn a_person_hears_the_whole_conclusion_in_russian() {
        let why = |why: &str| LaneIs::Failed {
            step: None,
            why: why.to_owned(),
        };
        let crashed = || why("the app or the page crashed");
        let passed = || LaneIs::Passed;
        let mut runs = vec![
            run(&[("A", crashed())]),
            run(&[("A", failed(1)), ("B", passed()), ("C", passed())]),
            run(&[("A", failed(1)), ("B", failed(1))]),
            run(&[("A", failed(0)), ("B", failed(1)), ("C", failed(1))]),
            run(&[("A", passed()), ("B", passed())]),
            run(&[("A", passed())]),
            run(&[("A", passed()), ("B", LaneIs::Stopped)]),
        ];
        runs[0].lanes[0].left_changed = vec![
            "The text size could not be put back (it did not answer), it was large.".to_owned(),
            "The theme could not be put back (it did not answer), it was not set before."
                .to_owned(),
        ];
        runs[4].differences = vec![Difference {
            step: 1,
            lane: 0,
            is: DifferenceIs::Text,
            words: "A shows \"1\", the other \"2\".".to_owned(),
        }];
        runs[5].lanes[0].steps[0].is = StepIs::NotChecked;
        let mut stopped = run(&[("A", passed()), ("B", LaneIs::Stopped)]);
        stopped.is = RunIs::Stopped;
        runs.push(stopped);
        for run in &runs {
            let told = conclude(run);
            let left = left_in_english(&told, &["Sign", "in"]);
            assert!(left.is_empty(), "{left:?}\n{told}\n{}", heard(&told));
        }
    }
}
