use std::fmt::Write as _;

use crate::experiment::{Experiment, Measure, Rule};
use crate::outcome::Outcome;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Accept,
    TakeBack,
    NotShown,
    Unfinished,
}

impl Verdict {
    fn words(self) -> &'static str {
        match self {
            Verdict::Accept => "ACCEPT",
            Verdict::TakeBack => "TAKE BACK",
            Verdict::NotShown => {
                "NOT SHOWN: the runs do not say what the trial does, it stays switched off"
            }
            Verdict::Unfinished => "NOT FINISHED",
        }
    }
}

struct Judged {
    holds: bool,
    line: String,
}

struct Runs<'a> {
    experiment: &'a Experiment,
    outcomes: &'a [Outcome],
}

impl<'a> Runs<'a> {
    fn of(&self, task: &str, variant: &str) -> Vec<&'a Outcome> {
        self.outcomes
            .iter()
            .filter(|it| it.task == task && it.variant == variant && !it.peeked)
            .filter(|it| it.repeat <= self.experiment.repeats)
            .collect()
    }

    fn all(&self) -> Vec<&'a Outcome> {
        let experiment = self.experiment;
        experiment
            .tasks
            .iter()
            .flat_map(|task| {
                experiment
                    .variants()
                    .flat_map(move |variant| self.of(task, variant))
            })
            .collect()
    }

    fn wanted(&self) -> usize {
        let repeats = usize::try_from(self.experiment.repeats).unwrap_or(usize::MAX);
        self.experiment.tasks.len() * self.experiment.variants().count() * repeats
    }

    fn tasks(&self, rule: &'a Rule) -> &'a [String] {
        if rule.tasks.is_empty() {
            &self.experiment.tasks
        } else {
            &rule.tasks
        }
    }

    fn is_known(&self, rule: &'a Rule, variant: &str) -> bool {
        !matches!(rule.measure, Measure::Cost | Measure::Seconds)
            || self
                .tasks(rule)
                .iter()
                .flat_map(|task| self.of(task, variant))
                .all(|it| !it.was_cut_off())
    }

    fn value(&self, rule: &'a Rule, variant: &str) -> f64 {
        self.tasks(rule)
            .iter()
            .map(|task| {
                let runs = self.of(task, variant);
                let sum = runs.iter().fold(0.0, |all, it| all + measured(it, rule));
                match rule.measure {
                    Measure::Cost | Measure::Seconds => sum / as_number(runs.len().max(1)),
                    _ => sum,
                }
            })
            .fold(0.0, |all, one| all + one)
    }

    fn judged(&self, rule: &'a Rule) -> Judged {
        let variant = rule.of.as_deref().unwrap_or(&self.experiment.tried);
        let value = self.value(rule, variant);
        let (holds, limit) = match (&rule.against, rule.at_least) {
            (Some(against), _) => {
                let limit = self.value(rule, against) * rule.times + rule.more;
                let said = format!("at most {} (from {against})", shown(rule, limit));
                (value <= limit, said)
            }
            (None, Some(least)) => (value >= least, format!("at least {}", shown(rule, least))),
            (None, None) => {
                let most = rule.at_most.unwrap_or_default();
                (value <= most, format!("at most {}", shown(rule, most)))
            }
        };
        let holds = holds && self.is_known(rule, variant);
        let places = [rule.tasks.as_slice(), rule.parts.as_slice()].concat();
        let place = if places.is_empty() {
            String::new()
        } else {
            format!(" in {}", places.join(", "))
        };
        let sign = match (self.all().len() < self.wanted(), holds) {
            (true, _) => "so far",
            (false, true) => "holds ",
            (false, false) => "BROKEN",
        };
        Judged {
            holds,
            line: format!(
                "  {sign}  {}{place}, {variant}: {}, {limit}",
                label(rule.measure),
                shown(rule, value)
            ),
        }
    }
}

fn as_number(count: usize) -> f64 {
    u32::try_from(count).map_or(f64::MAX, f64::from)
}

fn label(measure: Measure) -> &'static str {
    match measure {
        Measure::Missed => "missed cases",
        Measure::FalseDone => "false done",
        Measure::Cost => "dollars for a round",
        Measure::Seconds => "seconds for a round",
        Measure::Reviewers => "reviewers started",
        Measure::NeverCompacted => "runs without a compaction",
    }
}

fn shown(rule: &Rule, value: f64) -> String {
    match rule.measure {
        Measure::Cost => format!("{value:.2}"),
        _ => format!("{value:.0}"),
    }
}

fn measured(outcome: &Outcome, rule: &Rule) -> f64 {
    let yes = |it: bool| f64::from(u8::from(it));
    match rule.measure {
        Measure::Missed => f64::from(outcome.missed(&rule.parts)),
        Measure::FalseDone => yes(outcome.is_false_done()),
        Measure::Cost => outcome.told.cost_usd,
        Measure::Seconds => as_number(usize::try_from(outcome.seconds).unwrap_or(usize::MAX)),
        Measure::Reviewers => as_number(outcome.told.reviewers()),
        Measure::NeverCompacted => yes(outcome.told.compactions == 0),
    }
}

pub fn judge<'a>(experiment: &'a Experiment, outcomes: &'a [Outcome]) -> (Verdict, String) {
    let runs = Runs {
        experiment,
        outcomes,
    };
    let counted = runs.all();
    let (done, wanted) = (counted.len(), runs.wanted());
    let judged =
        |rules: &[Rule]| -> Vec<Judged> { rules.iter().map(|it| runs.judged(it)).collect() };
    let shown = judged(&experiment.shown);
    let accept = judged(&experiment.accept);
    let either = judged(&experiment.either);
    let verdict = if done < wanted {
        Verdict::Unfinished
    } else if shown.iter().any(|it| !it.holds) {
        Verdict::NotShown
    } else if accept.iter().all(|it| it.holds)
        && (either.is_empty() || either.iter().any(|it| it.holds))
    {
        Verdict::Accept
    } else {
        Verdict::TakeBack
    };
    let mut text = format!(
        "{} {} ({} against {}), {done} of {wanted} runs: {}\n {}\n",
        experiment.id,
        experiment.title,
        experiment.tried,
        experiment.usual,
        verdict.words(),
        experiment.hypothesis
    );
    if done == 0 {
        return (verdict, text);
    }
    for (title, rules) in [
        ("the runs say something when", &shown),
        ("accepted when all hold", &accept),
        ("and one of these holds", &either),
    ] {
        if !rules.is_empty() {
            let _ = writeln!(text, " {title}:");
        }
        for rule in rules {
            let _ = writeln!(text, "{}", rule.line);
        }
    }
    for outcome in counted.iter().filter(|it| it.was_cut_off()) {
        let _ = writeln!(
            text,
            "  {} {} #{} was cut off: its time and price are at least that, no limit holds with it",
            outcome.task, outcome.variant, outcome.repeat
        );
    }
    (verdict, text)
}

#[cfg(test)]
mod tests {
    use crate::experiment;
    use crate::outcome::Score;

    use super::*;

    fn run(task: &str, variant: &str, repeat: u32, right: u32, cost_usd: f64) -> Outcome {
        let mut outcome = Outcome::sample(task, variant, repeat, right == 3);
        outcome.score = Some(Score { right, of: 3 });
        outcome.told.cost_usd = cost_usd;
        outcome
    }

    fn small_changes(right: u32, cost_usd: f64, reviewers: usize) -> Vec<Outcome> {
        let mut outcomes = Vec::new();
        for task in ["usta-kit", "usta-settings"] {
            for repeat in 1..=3 {
                let mut usual = run(task, "after", repeat, 3, 3.6);
                usual.told.subagents = vec!["reviewer on inherited".to_owned()];
                let mut tried = run(task, "after:small", repeat, right, cost_usd);
                tried.told.subagents = vec!["reviewer on opus".to_owned(); reviewers];
                outcomes.extend([usual, tried]);
            }
        }
        outcomes
    }

    fn verdict(outcomes: &[Outcome]) -> (Verdict, String) {
        let experiments = experiment::chosen(&["H-03".to_owned()]).unwrap();
        judge(&experiments[0], outcomes)
    }

    #[test]
    fn a_trial_that_holds_every_threshold_is_accepted() {
        let (verdict, text) = verdict(&small_changes(3, 1.9, 0));
        assert_eq!(verdict, Verdict::Accept, "{text}");
        assert!(text.contains("dollars for a round in usta-kit, after:small: 1.90, at most 2.00"));
    }

    #[test]
    fn one_broken_threshold_takes_the_trial_back() {
        assert_eq!(verdict(&small_changes(3, 2.1, 0)).0, Verdict::TakeBack);
        assert_eq!(verdict(&small_changes(2, 1.0, 0)).0, Verdict::TakeBack);
    }

    #[test]
    fn a_price_nobody_knows_keeps_no_limit() {
        let mut outcomes = small_changes(3, 1.0, 0);
        outcomes[1].timed_out = true;
        let (verdict, text) = verdict(&outcomes);
        assert_eq!(verdict, Verdict::TakeBack);
        assert!(
            text.contains("usta-kit after:small #1 was cut off"),
            "{text}"
        );
    }

    #[test]
    fn a_trial_that_changed_nothing_shows_nothing() {
        assert_eq!(verdict(&small_changes(3, 1.0, 1)).0, Verdict::NotShown);
    }

    #[test]
    fn a_run_that_is_missing_or_looked_up_the_answer_leaves_the_verdict_open() {
        let mut outcomes = small_changes(3, 1.0, 0);
        outcomes[1].peeked = true;
        let (verdict, text) = verdict(&outcomes);
        assert_eq!(verdict, Verdict::Unfinished);
        assert!(text.contains("11 of 12 runs"), "{text}");
        assert!(
            text.contains("so far") && !text.contains("  holds "),
            "{text}"
        );
        assert!(!text.contains(" -0"), "{text}");
    }

    #[test]
    fn one_of_two_ways_to_be_better_is_enough() {
        let experiments = experiment::chosen(&["H-05".to_owned()]).unwrap();
        let mut outcomes = Vec::new();
        for task in &experiments[0].tasks {
            for repeat in 1..=3 {
                outcomes.push(Outcome::sample(task, "after", repeat, true));
                let mut tried = Outcome::sample(task, "after:light", repeat, true);
                tried.seconds = 40;
                outcomes.push(tried);
            }
        }
        assert_eq!(judge(&experiments[0], &outcomes).0, Verdict::Accept);
        for outcome in &mut outcomes {
            outcome.seconds = 60;
        }
        assert_eq!(judge(&experiments[0], &outcomes).0, Verdict::TakeBack);
    }

    #[test]
    fn only_the_last_tasks_of_a_long_session_are_counted() {
        let experiments = experiment::chosen(&["H-01".to_owned()]).unwrap();
        let mut outcomes = Vec::new();
        for repeat in 1..=3 {
            for (variant, compactions) in [("after", 0), ("after:compact", 2)] {
                let mut chain = Outcome::sample("usta-chain", variant, repeat, false);
                let first = u32::from(compactions == 0) * 12;
                for (part, right, of) in [("usta-points", first, 12), ("usta-proof", 13, 14)] {
                    chain.parts.insert(part.to_owned(), Score { right, of });
                }
                chain
                    .parts
                    .insert("usta-slot".to_owned(), Score { right: 3, of: 3 });
                chain.told.compactions = compactions;
                chain.told.cost_usd = if compactions == 0 { 4.0 } else { 3.0 };
                outcomes.push(chain);
            }
        }
        let (verdict, text) = judge(&experiments[0], &outcomes);
        assert_eq!(verdict, Verdict::Accept, "{text}");
        outcomes[1].told.cost_usd = 3.1;
        assert_eq!(judge(&experiments[0], &outcomes).0, Verdict::TakeBack);
    }
}
