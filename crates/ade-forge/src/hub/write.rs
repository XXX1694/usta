use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::time::Duration;

use ade_core::forge::{JobId, Merging, PrId, Repo};
use ade_core::lack::Lack;
use serde::Deserialize;

use super::Hub;
use super::told::not_understood;
use crate::door::Draft;

const PATIENT: Duration = Duration::from_secs(60);
const NEVER: fn(&str) -> bool = |_| false;

#[derive(Deserialize)]
struct Object {
    sha: String,
}

#[derive(Deserialize)]
struct Ref {
    object: Object,
}

fn not_written(error: &std::io::Error) -> Lack {
    Lack::Said(error.to_string())
}

fn escaped(branch: &str) -> String {
    let mut place = String::with_capacity(branch.len());
    for byte in branch.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~' | b'/') {
            place.push(char::from(byte));
        } else {
            write!(place, "%{byte:02X}").ok();
        }
    }
    place
}

fn made(said: &[u8], repo: &Repo) -> Option<PrId> {
    let said = String::from_utf8_lossy(said);
    let mut ids = said.split_whitespace().rev().filter_map(PrId::at);
    ids.find(|id| id.repo == *repo)
}

impl Hub {
    fn does(&self, args: &[&str]) -> Result<Vec<u8>, Lack> {
        let answer = self.ask(args, PATIENT)?;
        match answer.is_good() {
            true => Ok(answer.printed),
            false => Err(self.lack(&answer)),
        }
    }

    fn open_one(&self, repo: &Repo, branch: &str) -> Result<Option<PrId>, Lack> {
        Ok(self.found(repo, branch, &NEVER)?.into_iter().next())
    }

    pub(super) fn makes(&self, repo: &Repo, draft: &Draft) -> Result<PrId, Lack> {
        if let Some(known) = self.open_one(repo, &draft.branch)? {
            return Ok(known);
        }
        let mut body = tempfile::NamedTempFile::new().map_err(|error| not_written(&error))?;
        body.write_all(draft.body.as_bytes())
            .and_then(|()| body.flush())
            .map_err(|error| not_written(&error))?;
        let place = repo.to_string();
        let (head, base) = (
            format!("--head={}", draft.branch),
            format!("--base={}", draft.base),
        );
        let title = format!("--title={}", draft.title);
        let file = format!("--body-file={}", body.path().display());
        let mut asks = vec!["pr", "create", "-R", &place, &head, &base, &title, &file];
        if draft.is_draft {
            asks.push("--draft");
        }
        let said = match self.does(&asks) {
            Ok(said) => made(&said, repo),
            Err(lack) => return self.open_one(repo, &draft.branch)?.ok_or(lack),
        };
        match said {
            Some(id) => Ok(id),
            None => {
                let silent = || Lack::Said(String::new());
                self.open_one(repo, &draft.branch)?.ok_or_else(silent)
            }
        }
    }

    pub(super) fn writes_to_an_issue(
        &self,
        repo: &Repo,
        issue: u64,
        text: &str,
    ) -> Result<(), Lack> {
        let mut body = tempfile::NamedTempFile::new().map_err(|error| not_written(&error))?;
        body.write_all(text.as_bytes())
            .and_then(|()| body.flush())
            .map_err(|error| not_written(&error))?;
        let (number, place) = (issue.to_string(), repo.to_string());
        let file = format!("--body-file={}", body.path().display());
        self.does(&["issue", "comment", &number, "-R", &place, &file])
            .map(drop)
    }

    pub(super) fn merges(&self, pr: &PrId, way: Merging, seen: &str) -> Result<(), Lack> {
        let (number, place) = (pr.number.to_string(), pr.repo.to_string());
        let how = match way {
            Merging::Merge => "--merge",
            Merging::Squash => "--squash",
            Merging::Rebase => "--rebase",
        };
        let asks = [
            "pr",
            "merge",
            &number,
            "-R",
            &place,
            how,
            "--match-head-commit",
            seen,
        ];
        self.does(&asks).map(drop)
    }

    pub(super) fn runs_again(&self, pr: &PrId, jobs: &[JobId]) -> Result<(), Lack> {
        let place = pr.repo.to_string();
        let mut runs: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
        for job in jobs {
            runs.entry(job.run).or_default().push(job.job);
        }
        for (run, jobs) in runs {
            let run = run.to_string();
            let which = match jobs.as_slice() {
                [only] => format!("--job={only}"),
                _ => "--failed".to_owned(),
            };
            self.does(&["run", "rerun", &run, "-R", &place, &which])?;
        }
        Ok(())
    }

    pub(super) fn drops_a_branch(&self, repo: &Repo, branch: &str, seen: &str) -> Result<(), Lack> {
        let branch = escaped(branch);
        let host = repo.domain.as_str();
        let here = format!("repos/{}/git/ref/heads/{branch}", repo.path);
        let told = match self.does(&["api", "--hostname", host, &here]) {
            Err(Lack::NotSeen { .. }) => return Ok(()),
            told => told?,
        };
        let told: Ref = serde_json::from_slice(&told).map_err(|error| not_understood(&error))?;
        if told.object.sha != seen {
            return Err(Lack::Moved);
        }
        let there = format!("repos/{}/git/refs/heads/{branch}", repo.path);
        let asks = ["api", "--hostname", host, "-X", "DELETE", &there];
        self.does(&asks).map(drop)
    }
}
