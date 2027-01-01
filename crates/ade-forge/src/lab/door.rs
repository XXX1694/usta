use ade_core::forge::{Issue, JobId, Merging, Pr, PrId, Repo, Rules, Thread};
use ade_core::lack::Lack;

use super::told::{Job, Project, RawCommit, Whole, checks};
use super::{Lab, PATIENT, read, talk};
use crate::door::{Body, Door, Draft, Marks, Read, Sought};

impl Lab {
    fn discussions(&self, pr: &PrId) -> Result<Vec<Thread>, Lack> {
        let place = format!("merge_requests/{}/discussions?per_page=100", pr.number);
        let all = read(&self.told(&pr.repo, &place)?)?;
        Ok(talk::threads(all, self.me(&pr.repo).as_deref()))
    }

    fn whole(&self, id: &PrId) -> Result<Pr, Lack> {
        let place = format!("merge_requests/{}", id.number);
        let whole: Whole = read(&self.told(&id.repo, &place)?)?;
        let is_open = whole.is_open();
        let jobs = match &whole.head_pipeline {
            Some(pipeline) if is_open => {
                let place = format!("pipelines/{}/jobs?per_page=100", pipeline.id);
                let jobs: Vec<Job> = read(&self.told(&id.repo, &place)?)?;
                checks(jobs, pipeline.id)
            }
            _ => Vec::new(),
        };
        let commits: Vec<RawCommit> = match is_open {
            true => {
                let place = format!("merge_requests/{}/commits?per_page=100", id.number);
                read(&self.told(&id.repo, &place)?)?
            }
            false => Vec::new(),
        };
        let mut pr = whole.pr(id, jobs, commits);
        if is_open {
            let threads = self.discussions(id)?;
            let open = threads.iter().filter(|thread| !thread.is_resolved);
            pr.open_threads = u32::try_from(open.count()).unwrap_or(u32::MAX);
        }
        Ok(pr)
    }
}

impl Door for Lab {
    fn find(
        &self,
        repo: &Repo,
        branch: &str,
        is_known_here: &dyn Fn(&str) -> bool,
    ) -> Result<Vec<PrId>, Lack> {
        self.found(repo, branch, is_known_here)
    }

    fn read(&self, pr: &PrId, _known: Option<&Marks>) -> Result<Read<Pr>, Lack> {
        Ok(Read::New(self.whole(pr)?, Marks::default()))
    }

    fn threads(&self, pr: &PrId) -> Result<Vec<Thread>, Lack> {
        self.discussions(pr)
    }

    fn log(&self, pr: &PrId, job: JobId) -> Result<Vec<u8>, Lack> {
        let place = format!("jobs/{}/trace", job.job);
        Ok(self.api(&pr.repo, (&place, &[]), PATIENT)?.printed)
    }

    fn rules(&self, repo: &Repo) -> Result<Rules, Lack> {
        Ok(read::<Project>(&self.told(repo, "")?)?.rules())
    }

    fn create(&self, repo: &Repo, draft: &Draft) -> Result<PrId, Lack> {
        self.makes(repo, draft)
    }

    fn merge(&self, pr: &PrId, way: Merging, seen: &str) -> Result<(), Lack> {
        self.merges(pr, way, seen)
    }

    fn run_again(&self, pr: &PrId, jobs: &[JobId]) -> Result<(), Lack> {
        jobs.iter()
            .try_for_each(|job| self.runs_again(&pr.repo, *job))
    }

    fn delete_branch(&self, repo: &Repo, branch: &str, seen: &str) -> Result<(), Lack> {
        self.drops_a_branch(repo, branch, seen)
    }

    fn issues(&self, repo: &Repo, sought: &Sought) -> Result<Vec<Issue>, Lack> {
        self.lists_issues(repo, sought)
    }

    fn issue(&self, repo: &Repo, number: u64) -> Result<(Issue, Body), Lack> {
        self.reads_an_issue(repo, number)
    }

    fn close_issue(&self, repo: &Repo, number: u64) -> Result<(), Lack> {
        self.closes_an_issue(repo, number)
    }

    fn comment(&self, repo: &Repo, issue: u64, text: &str) -> Result<(), Lack> {
        self.writes_to_an_issue(repo, issue, text)
    }
}
