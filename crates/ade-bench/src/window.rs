use std::fs;
use std::path::Path;

use anyhow::{Context as _, Result, bail};

use crate::experiment::{self, Experiment};
use crate::files::root;
use crate::queue::{Job, Settings, work};
use crate::report;
use crate::runner::settled;
use crate::task::Task;
use crate::variant::Variant;
use crate::verdict::judge;

#[derive(Clone, Debug)]
pub struct Window {
    pub only: Vec<String>,
    pub repeats: Option<u32>,
    pub settings: Settings,
}

pub fn run(window: &Window) -> Result<()> {
    let written = root().join(experiment::FILE);
    let text = fs::read_to_string(&written).with_context(|| format!("reading {written:?}"))?;
    if !experiment::is_written_as(&text) {
        bail!("{written:?} is not what this program was built with: the thresholds would differ");
    }
    let settings = settled(&window.settings)?;
    let experiments = experiment::chosen(&window.only)?;
    let mut jobs = Vec::new();
    for experiment in &experiments {
        jobs.extend(jobs_of(experiment, &settings.out, window.repeats)?);
    }
    let ran = work(&settings, jobs);
    if !settings.dry {
        verdicts(&settings.out, &window.only)?;
    }
    ran
}

fn jobs_of(experiment: &Experiment, out: &Path, repeats: Option<u32>) -> Result<Vec<Job>> {
    let tasks = experiment
        .tasks
        .iter()
        .map(|task| Ok(Task::chosen(task)?.remove(0)))
        .collect::<Result<Vec<Task>>>()?;
    let variants = experiment
        .variants()
        .map(|name| Variant::named(name, None))
        .collect::<Result<Vec<Variant>>>()?;
    let mut jobs = Vec::new();
    for repeat in 1..=repeats.unwrap_or(experiment.repeats) {
        for task in &tasks {
            for variant in &variants {
                jobs.push(Job::of(out, task, variant, repeat));
            }
        }
    }
    Ok(jobs)
}

pub fn verdicts(out: &Path, only: &[String]) -> Result<()> {
    let outcomes = report::read(out)?;
    for experiment in experiment::chosen(only)? {
        println!("\n{}", judge(&experiment, &outcomes).1.trim_end());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_round_runs_the_variants_of_a_task_side_by_side() {
        let experiment = experiment::chosen(&["H-02".to_owned()]).unwrap().remove(0);
        let jobs = jobs_of(&experiment, Path::new("/runs"), None).unwrap();
        assert_eq!(jobs.len(), 36);
        let names: Vec<String> = jobs.iter().take(4).map(Job::name).collect();
        assert_eq!(
            names,
            [
                "usta-points bare #1",
                "usta-points after #1",
                "usta-points after:size #1",
                "usta-frozen bare #1"
            ]
        );
        assert_eq!(jobs[35].repeat, 3);
        let once = jobs_of(&experiment, Path::new("/runs"), Some(1)).unwrap();
        assert_eq!(once.len(), 12);
    }
}
