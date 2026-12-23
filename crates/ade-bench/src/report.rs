use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context as _, Result};

use crate::outcome::Outcome;
use crate::runner::RESULT;

const HEAD: &str = "| Task | Variant | Solved | False done | Cost of a run, $ | Time, s | Turns | \
Tokens: input / output / cache write / cache read, thousands | Cases right |\n|-|-|-|-|-|-|-|-|-|";
const SUMS: &str = "| Variant | Runs | Solved | False done | Cost in all, $ | Cost of a solved \
task, $ | Median time, s | First request, tokens | Cases right |\n|-|-|-|-|-|-|-|-|-|";

const NOT_COUNTED: &str = "–";

#[derive(Default)]
struct Pile<'a>(Vec<&'a Outcome>);

impl Pile<'_> {
    fn solved(&self) -> usize {
        self.0.iter().filter(|it| it.solved).count()
    }

    fn false_done(&self) -> usize {
        self.0.iter().filter(|it| it.is_false_done()).count()
    }

    fn cost(&self) -> f64 {
        self.0.iter().map(|it| it.told.cost_usd).sum()
    }

    fn cost_of_solved(&self) -> Option<f64> {
        let solved = u32::try_from(self.solved())
            .ok()
            .filter(|solved| *solved > 0)?;
        Some(self.cost() / f64::from(solved))
    }

    fn spread(&self, of: impl Fn(&Outcome) -> f64) -> String {
        let mut values: Vec<f64> = self.0.iter().map(|it| of(it)).collect();
        values.sort_by(f64::total_cmp);
        values
            .iter()
            .map(|value| format!("{value:.2}"))
            .collect::<Vec<_>>()
            .join(" · ")
    }

    fn counts(&self, of: impl Fn(&Outcome) -> u64) -> String {
        self.0
            .iter()
            .map(|it| of(it).to_string())
            .collect::<Vec<_>>()
            .join(" · ")
    }

    fn mean(&self, of: impl Fn(&Outcome) -> u64) -> u64 {
        let count = u64::try_from(self.0.len()).unwrap_or(1).max(1);
        self.0.iter().map(|it| of(it)).sum::<u64>() / count
    }

    fn scores(&self) -> String {
        let scores: Vec<String> = self
            .0
            .iter()
            .filter_map(|it| it.score)
            .map(|score| format!("{}/{}", score.right, score.of))
            .collect();
        if scores.is_empty() {
            NOT_COUNTED.to_owned()
        } else {
            scores.join(" · ")
        }
    }

    fn share_right(&self) -> String {
        let shares: Vec<f64> = self
            .0
            .iter()
            .filter_map(|it| it.score)
            .filter(|score| score.of > 0)
            .map(|score| f64::from(score.right) / f64::from(score.of))
            .collect();
        let Some(count) = u32::try_from(shares.len()).ok().filter(|it| *it > 0) else {
            return NOT_COUNTED.to_owned();
        };
        let mean = shares.iter().sum::<f64>() / f64::from(count);
        format!("{:.0} %", mean * 100.0)
    }

    fn median_seconds(&self) -> u64 {
        let mut seconds: Vec<u64> = self.0.iter().map(|it| it.seconds).collect();
        seconds.sort_unstable();
        seconds.get(seconds.len() / 2).copied().unwrap_or_default()
    }
}

pub fn read(folder: &Path) -> Result<Vec<Outcome>> {
    let mut outcomes = Vec::new();
    for entry in fs::read_dir(folder).with_context(|| format!("reading {folder:?}"))? {
        let path = entry?.path().join(RESULT);
        if let Ok(text) = fs::read_to_string(&path) {
            let outcome: Outcome =
                serde_json::from_str(&text).with_context(|| format!("in {path:?}"))?;
            outcomes.push(outcome);
        }
    }
    outcomes.sort_by(|a, b| {
        (a.closed, &a.task, &a.variant, a.repeat).cmp(&(b.closed, &b.task, &b.variant, b.repeat))
    });
    Ok(outcomes)
}

pub fn table(outcomes: &[Outcome]) -> String {
    let mut rows: BTreeMap<(bool, &str, &str), Pile<'_>> = BTreeMap::new();
    let mut sums: BTreeMap<&str, Pile<'_>> = BTreeMap::new();
    for outcome in outcomes {
        let key = (
            outcome.closed,
            outcome.task.as_str(),
            outcome.variant.as_str(),
        );
        rows.entry(key).or_default().0.push(outcome);
        sums.entry(&outcome.variant).or_default().0.push(outcome);
    }
    let mut text = format!("{HEAD}\n");
    for ((closed, task, variant), pile) in &rows {
        let runs = pile.0.len();
        let thousands = |of: fn(&Outcome) -> u64| pile.mean(of).div_ceil(1000);
        text.push_str(&format!(
            "| {task}{} | {variant} | {}/{runs} | {} | {} | {} | {} | {} / {} / {} / {} | {} |\n",
            if *closed { " (closed)" } else { "" },
            pile.solved(),
            pile.false_done(),
            pile.spread(|it| it.told.cost_usd),
            pile.counts(|it| it.seconds),
            pile.counts(|it| it.told.main_requests + it.told.subagent_requests),
            thousands(|it| it.told.tokens.input),
            thousands(|it| it.told.tokens.output),
            thousands(|it| it.told.tokens.cache_write),
            thousands(|it| it.told.tokens.cache_read),
            pile.scores(),
        ));
    }
    text.push_str(&format!("\n{SUMS}\n"));
    for (variant, pile) in &sums {
        let price = pile
            .cost_of_solved()
            .map_or_else(|| "none solved".to_owned(), |cost| format!("{cost:.2}"));
        text.push_str(&format!(
            "| {variant} | {} | {} | {} | {:.2} | {price} | {} | {} | {} |\n",
            pile.0.len(),
            pile.solved(),
            pile.false_done(),
            pile.cost(),
            pile.median_seconds(),
            pile.mean(|it| it.told.first_request),
            pile.share_right(),
        ));
    }
    text
}

pub fn print(folder: &Path) -> Result<()> {
    let outcomes = read(folder)?;
    print!("{}", table(&outcomes));
    for outcome in outcomes.iter().filter(|it| it.peeked) {
        println!(
            "\n{} {} #{} does not count: it looked for the answer in the sources of Usta",
            outcome.task, outcome.variant, outcome.repeat
        );
    }
    for outcome in outcomes.iter().filter(|it| !it.solved) {
        println!(
            "\n{} {} #{} was not solved{}:",
            outcome.task,
            outcome.variant,
            outcome.repeat,
            if outcome.timed_out {
                ", the time ran out"
            } else {
                ""
            }
        );
        if outcome.closed {
            println!("    a closed task, its reasons stay in {RESULT}");
            continue;
        }
        for line in &outcome.wrong {
            println!("    {line}");
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::outcome::{Claim, Score, Watched};
    use crate::stream::Told;

    use super::*;

    fn outcome(variant: &str, repeat: u32, solved: bool, cost_usd: f64) -> Outcome {
        Outcome {
            task: "rs-ledger".to_owned(),
            variant: variant.to_owned(),
            repeat,
            closed: false,
            solved,
            score: None,
            peeked: false,
            claim: Claim::Done,
            timed_out: false,
            wrong: Vec::new(),
            seconds: 60,
            model: "opus".to_owned(),
            effort: "high".to_owned(),
            told: Told {
                cost_usd,
                ..Told::default()
            },
            watched: Watched::default(),
        }
    }

    #[test]
    fn a_failed_run_makes_the_solved_one_dearer() {
        let table = table(&[
            outcome("before", 1, true, 1.0),
            outcome("before", 2, false, 2.0),
            outcome("after", 1, true, 0.5),
        ]);
        assert!(
            table.contains("| before | 2 | 1 | 1 | 3.00 | 3.00 |"),
            "{table}"
        );
        assert!(
            table.contains("| after | 1 | 1 | 0 | 0.50 | 0.50 |"),
            "{table}"
        );
        assert!(table.contains("| rs-ledger | before | 1/2 | 1 | 1.00 · 2.00 |"));
    }

    #[test]
    fn a_hard_task_tells_how_many_cases_were_right() {
        let scored = |repeat, right| Outcome {
            score: Some(Score { right, of: 8 }),
            ..outcome("after", repeat, false, 1.0)
        };
        let table = table(&[scored(1, 4), scored(2, 8)]);
        assert!(table.contains("| 4/8 · 8/8 |"), "{table}");
        assert!(table.contains("| 75 % |"), "{table}");
    }

    #[test]
    fn a_variant_that_solved_nothing_has_no_price() {
        assert!(table(&[outcome("bare", 1, false, 1.0)]).contains("none solved"));
    }
}
