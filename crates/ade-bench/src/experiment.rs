use anyhow::{Context as _, Result, bail};
use serde::Deserialize;

pub const FILE: &str = "crates/ade-bench/window.toml";
const WRITTEN: &str = include_str!("../window.toml");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Measure {
    Missed,
    FalseDone,
    Cost,
    Seconds,
    Reviewers,
    NeverCompacted,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    pub measure: Measure,
    pub of: Option<String>,
    #[serde(default)]
    pub tasks: Vec<String>,
    #[serde(default)]
    pub parts: Vec<String>,
    pub against: Option<String>,
    #[serde(default = "once")]
    pub times: f64,
    #[serde(default)]
    pub more: f64,
    pub at_most: Option<f64>,
    pub at_least: Option<f64>,
}

fn once() -> f64 {
    1.0
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Experiment {
    pub id: String,
    pub title: String,
    pub hypothesis: String,
    pub tasks: Vec<String>,
    pub usual: String,
    pub tried: String,
    #[serde(default)]
    pub beside: Vec<String>,
    pub repeats: u32,
    #[serde(default)]
    pub shown: Vec<Rule>,
    pub accept: Vec<Rule>,
    #[serde(default)]
    pub either: Vec<Rule>,
}

impl Experiment {
    pub fn variants(&self) -> impl Iterator<Item = &str> {
        self.beside
            .iter()
            .chain([&self.usual, &self.tried])
            .map(String::as_str)
    }

    pub fn rules(&self) -> impl Iterator<Item = &Rule> {
        self.shown.iter().chain(&self.accept).chain(&self.either)
    }
}

#[derive(Deserialize)]
struct Written {
    experiment: Vec<Experiment>,
}

pub fn read(text: &str) -> Result<Vec<Experiment>> {
    let written: Written = toml::from_str(text).context("reading the experiments")?;
    Ok(written.experiment)
}

pub fn chosen(only: &[String]) -> Result<Vec<Experiment>> {
    let all = read(WRITTEN)?;
    if let Some(id) = only.iter().find(|id| all.iter().all(|it| it.id != **id)) {
        bail!("there is no experiment {id}");
    }
    Ok(all
        .into_iter()
        .filter(|it| only.is_empty() || only.contains(&it.id))
        .collect())
}

pub fn is_written_as(text: &str) -> bool {
    text == WRITTEN
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use crate::task::Task;
    use crate::variant::Variant;

    use super::*;

    const MOST_RUNS: usize = 140;
    const FOR_THE_END: usize = 40;

    #[test]
    fn the_window_fits_its_runs_and_begins_with_what_matters_most() {
        let experiments = chosen(&[]).unwrap();
        let ids: Vec<&str> = experiments.iter().map(|it| it.id.as_str()).collect();
        assert_eq!(ids, ["H-02", "H-03", "H-05", "H-04", "H-01"]);
        let mut runs = BTreeSet::new();
        for experiment in &experiments {
            assert!(experiment.repeats >= 3, "{}", experiment.id);
            for task in Task::chosen(&experiment.tasks.join(",")).unwrap() {
                assert!(!task.closed, "{} is closed", task.id);
                for variant in experiment.variants() {
                    let of_a_run = u32::try_from(task.runs()).unwrap();
                    for number in 0..experiment.repeats * of_a_run {
                        runs.insert((task.id.clone(), variant.to_owned(), number));
                    }
                }
            }
        }
        assert_eq!(runs.len(), 90);
        assert!(runs.len() + FOR_THE_END <= MOST_RUNS);
    }

    #[test]
    fn every_rule_speaks_of_what_the_experiment_runs() {
        for experiment in chosen(&[]).unwrap() {
            let variants: Vec<&str> = experiment.variants().collect();
            for name in &variants {
                Variant::named(name, None).unwrap();
            }
            for rule in experiment.rules() {
                let limits = [
                    rule.against.is_some(),
                    rule.at_most.is_some(),
                    rule.at_least.is_some(),
                ];
                assert_eq!(limits.iter().filter(|it| **it).count(), 1, "{rule:?}");
                for name in rule.of.iter().chain(&rule.against) {
                    assert!(variants.contains(&name.as_str()), "{rule:?}");
                }
                assert!(rule.tasks.iter().all(|it| experiment.tasks.contains(it)));
            }
        }
    }

    #[test]
    fn an_experiment_nobody_wrote_is_refused() {
        assert!(chosen(&["H-09".to_owned()]).is_err());
        assert_eq!(chosen(&["H-03".to_owned()]).unwrap().len(), 1);
        assert!(read("[[experiment]]\nid = 'x'\nlimit = 3\n").is_err());
    }
}
