use ade_core::forge::{Check, JobId, Outcome, Repo, named};
use chrono::{DateTime, Datelike, Utc};
use serde::Deserialize;

const FIRST_YEAR_OF_GITHUB: i32 = 2008;

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct RawCheck {
    name: Option<String>,
    context: Option<String>,
    workflow_name: Option<String>,
    status: Option<String>,
    conclusion: Option<String>,
    state: Option<String>,
    details_url: Option<String>,
    target_url: Option<String>,
    started_at: Option<DateTime<Utc>>,
    completed_at: Option<DateTime<Utc>>,
}

fn unknown(word: &str) -> Outcome {
    Outcome::Unknown(named(word))
}

fn ended(conclusion: &str) -> Outcome {
    match conclusion {
        "SUCCESS" | "NEUTRAL" => Outcome::Passed,
        "FAILURE" | "TIMED_OUT" => Outcome::Failed,
        "CANCELLED" | "STALE" => Outcome::Cancelled,
        "SKIPPED" => Outcome::Skipped,
        "ACTION_REQUIRED" => Outcome::NeedsAPerson,
        "STARTUP_FAILURE" => Outcome::NotRun,
        other => unknown(other),
    }
}

fn told(state: &str) -> Outcome {
    match state {
        "EXPECTED" | "PENDING" => Outcome::Waits,
        "SUCCESS" => Outcome::Passed,
        "FAILURE" | "ERROR" => Outcome::Failed,
        other => unknown(other),
    }
}

fn job_in(link: &str, repo: &Repo) -> Option<JobId> {
    let rest = link.strip_prefix(&repo.page())?;
    let rest = rest.strip_prefix("/actions/runs/")?;
    let (run, rest) = rest.split_once("/job/")?;
    let job = rest.split(['?', '#', '/']).next()?;
    Some(JobId {
        run: run.parse().ok()?,
        job: job.parse().ok()?,
    })
}

fn real(at: Option<DateTime<Utc>>) -> Option<DateTime<Utc>> {
    at.filter(|at| at.year() >= FIRST_YEAR_OF_GITHUB)
}

impl RawCheck {
    fn outcome(&self) -> Outcome {
        if let Some(state) = self.state.as_deref() {
            return told(state);
        }
        match self.status.as_deref().unwrap_or_default() {
            "COMPLETED" => ended(self.conclusion.as_deref().unwrap_or_default()),
            "QUEUED" | "REQUESTED" | "WAITING" | "PENDING" => Outcome::Waits,
            "IN_PROGRESS" => Outcome::Runs,
            other => unknown(other),
        }
    }

    fn check(self, repo: &Repo) -> Option<Check> {
        let outcome = self.outcome();
        let name = named(self.name.or(self.context).as_deref().unwrap_or_default());
        let link = self.details_url.or(self.target_url);
        let link = link.filter(|link| repo.is_home_of(link));
        let ended_at = real(self.completed_at).filter(|_| !outcome.is_going());
        (!name.is_empty()).then(|| Check {
            name,
            group: named(self.workflow_name.as_deref().unwrap_or_default()),
            job: link.as_deref().and_then(|link| job_in(link, repo)),
            link,
            failed_step: None,
            began_at: real(self.started_at),
            ended_at,
            outcome,
        })
    }
}

pub(super) fn checks(raw: Vec<RawCheck>, repo: &Repo) -> Vec<Check> {
    let mut kept: Vec<Check> = Vec::new();
    for check in raw.into_iter().filter_map(|raw| raw.check(repo)) {
        match kept.iter_mut().find(|known| known.is_the_same_as(&check)) {
            Some(known) if known.began_at <= check.began_at => *known = check,
            Some(_) => {}
            None => kept.push(check),
        }
    }
    kept
}
