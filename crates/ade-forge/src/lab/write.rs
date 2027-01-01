use std::io::Write as _;

use ade_core::forge::{JobId, Merging, PrId, Repo};
use ade_core::lack::Lack;
use serde::Deserialize;
use serde_json::json;

use super::{Lab, escaped, read};
use crate::door::Draft;

const NEVER: fn(&str) -> bool = |_| false;
const JSON: &str = "Content-Type: application/json";
const DRAFT: &str = "Draft: ";

#[derive(Deserialize)]
struct Made {
    iid: u64,
}

#[derive(Deserialize)]
struct Tip {
    id: String,
}

#[derive(Deserialize)]
struct Branch {
    commit: Tip,
}

fn not_written(error: &std::io::Error) -> Lack {
    Lack::Said(error.to_string())
}

impl Lab {
    fn open_one(&self, repo: &Repo, branch: &str) -> Result<Option<PrId>, Lack> {
        Ok(self.found(repo, branch, &NEVER)?.into_iter().next())
    }

    pub(super) fn makes(&self, repo: &Repo, draft: &Draft) -> Result<PrId, Lack> {
        if let Some(known) = self.open_one(repo, &draft.branch)? {
            return Ok(known);
        }
        let title = match draft.is_draft {
            true => format!("{DRAFT}{}", draft.title),
            false => draft.title.clone(),
        };
        let wanted = json!({
            "source_branch": draft.branch,
            "target_branch": draft.base,
            "title": title,
            "description": draft.body,
        });
        let mut body = tempfile::NamedTempFile::new().map_err(|error| not_written(&error))?;
        body.write_all(wanted.to_string().as_bytes())
            .and_then(|()| body.flush())
            .map_err(|error| not_written(&error))?;
        let file = body.path().display().to_string();
        let how = ["-X", "POST", "--input", &file, "-H", JSON];
        match self.does(repo, "merge_requests", &how) {
            Ok(said) => Ok(repo.pr(read::<Made>(&said)?.iid)),
            Err(lack) => self.open_one(repo, &draft.branch)?.ok_or(lack),
        }
    }

    pub(super) fn writes_to_an_issue(
        &self,
        repo: &Repo,
        issue: u64,
        text: &str,
    ) -> Result<(), Lack> {
        let wanted = json!({ "body": text });
        let mut body = tempfile::NamedTempFile::new().map_err(|error| not_written(&error))?;
        body.write_all(wanted.to_string().as_bytes())
            .and_then(|()| body.flush())
            .map_err(|error| not_written(&error))?;
        let file = body.path().display().to_string();
        let place = format!("issues/{issue}/notes");
        let how = ["-X", "POST", "--input", &file, "-H", JSON];
        self.does(repo, &place, &how).map(drop)
    }

    pub(super) fn merges(&self, pr: &PrId, way: Merging, seen: &str) -> Result<(), Lack> {
        let place = format!("merge_requests/{}/merge", pr.number);
        let seen = format!("sha={seen}");
        let squash = format!("squash={}", way == Merging::Squash);
        let how = ["-X", "PUT", "-f", &seen, "-F", &squash];
        self.does(&pr.repo, &place, &how).map(drop)
    }

    pub(super) fn runs_again(&self, repo: &Repo, job: JobId) -> Result<(), Lack> {
        let place = format!("jobs/{}/retry", job.job);
        self.does(repo, &place, &["-X", "POST"]).map(drop)
    }

    pub(super) fn drops_a_branch(&self, repo: &Repo, branch: &str, seen: &str) -> Result<(), Lack> {
        let place = format!("repository/branches/{}", escaped(branch));
        let known: Branch = match self.told(repo, &place) {
            Err(Lack::NotSeen { .. }) => return Ok(()),
            told => read(&told?)?,
        };
        if known.commit.id != seen {
            return Err(Lack::Moved);
        }
        self.does(repo, &place, &["-X", "DELETE"]).map(drop)
    }
}
