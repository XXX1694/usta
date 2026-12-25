use ade_core::forge::{Check, JobId, Outcome, named};
use ade_core::lack::Lack;
use serde::Deserialize;

const MOST_LOOKED_AT: usize = 12;
const BAD_ENDS: [&str; 3] = ["failure", "timed_out", "cancelled"];

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct RawStep {
    name: String,
    conclusion: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct RawJob {
    runner_id: Option<u64>,
    steps: Option<Vec<RawStep>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct RawRun {
    conclusion: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Job {
    failed_step: Option<String>,
    never_began: bool,
}

pub(super) fn job(said: &[u8]) -> Option<Job> {
    let raw: RawJob = serde_json::from_slice(said).ok()?;
    let steps = raw.steps.unwrap_or_default();
    let failed = BAD_ENDS.into_iter().find_map(|how| {
        let mut all = steps.iter();
        all.find(|step| step.conclusion.as_deref() == Some(how))
    });
    Some(Job {
        failed_step: failed.map(|step| named(&step.name)),
        never_began: steps.is_empty() && raw.runner_id.unwrap_or_default() == 0,
    })
}

pub(super) fn run_ended(said: &[u8]) -> Option<bool> {
    let raw: RawRun = serde_json::from_slice(said).ok()?;
    raw.conclusion.map(|how| how == "failure")
}

pub(super) trait Jobs {
    fn job(&self, id: JobId) -> Result<Option<Job>, Lack>;
    fn did_the_run_fail(&self, run: u64) -> Result<bool, Lack>;
}

fn has_a_failure(checks: &[Check], run: u64) -> bool {
    checks.iter().any(|check| {
        check.outcome == Outcome::Failed && check.job.is_some_and(|other| other.run == run)
    })
}

pub(super) fn look_into(checks: &mut [Check], at: &impl Jobs) -> Result<(), Lack> {
    let asks = |check: &Check| {
        matches!(check.outcome, Outcome::Failed | Outcome::Cancelled) && check.job.is_some()
    };
    let places: Vec<usize> = (0..checks.len())
        .filter(|place| asks(&checks[*place]))
        .take(MOST_LOOKED_AT)
        .collect();
    let mut failed_alone = Vec::new();
    for place in places {
        let Some(id) = checks[place].job else {
            continue;
        };
        let Some(job) = at.job(id)? else {
            continue;
        };
        if checks[place].outcome == Outcome::Cancelled {
            if job.never_began {
                failed_alone.push((place, id.run));
            }
            continue;
        }
        if job.failed_step.is_none() {
            checks[place].outcome = Outcome::NotRun;
        }
        checks[place].failed_step = job.failed_step;
    }
    for (place, run) in failed_alone {
        if !has_a_failure(checks, run) && at.did_the_run_fail(run)? {
            checks[place].outcome = Outcome::NotRun;
        }
    }
    Ok(())
}
