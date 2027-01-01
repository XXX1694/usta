use ade_core::forge::{Issue, JobId, Merging, Pr, PrId, Repo, Rules, Thread};
use ade_core::lack::Lack;

use super::{A_LOG, Hub, rules, talk};
use crate::door::{Body, Door, Draft, Marks, Read, Sought};

impl Door for Hub {
    fn find(
        &self,
        repo: &Repo,
        branch: &str,
        is_known_here: &dyn Fn(&str) -> bool,
    ) -> Result<Vec<PrId>, Lack> {
        self.found(repo, branch, is_known_here)
    }

    fn read(&self, pr: &PrId, known: Option<&Marks>) -> Result<Read<Pr>, Lack> {
        let nothing = Marks::default();
        let marks = self.marks_since(pr, known.unwrap_or(&nothing))?;
        match marks {
            Some(marks) => Ok(Read::New(self.whole(pr)?, marks)),
            None => Ok(Read::Same),
        }
    }

    fn threads(&self, pr: &PrId) -> Result<Vec<Thread>, Lack> {
        let Some(talk) = self.talk(pr, talk::WHOLE)? else {
            return Ok(Vec::new());
        };
        let is_ours = |link: &str| pr.repo.is_home_of(link);
        Ok(talk.threads(self.me(&pr.repo), is_ours))
    }

    fn log(&self, pr: &PrId, job: JobId) -> Result<Vec<u8>, Lack> {
        let (run, number, repo) = (
            job.run.to_string(),
            job.job.to_string(),
            pr.repo.to_string(),
        );
        let asks = [
            "run",
            "view",
            &run,
            "-R",
            &repo,
            "--job",
            &number,
            "--log-failed",
        ];
        let answer = self.ask(&asks, A_LOG)?;
        match answer.is_good() || (answer.is_cut && !answer.printed.is_empty()) {
            true => Ok(answer.printed),
            false => Err(self.lack(&answer)),
        }
    }

    fn rules(&self, repo: &Repo) -> Result<Rules, Lack> {
        let place = repo.to_string();
        rules::rules(&self.told(&["repo", "view", &place, "--json", rules::FIELDS])?)
    }

    fn create(&self, repo: &Repo, draft: &Draft) -> Result<PrId, Lack> {
        self.makes(repo, draft)
    }

    fn merge(&self, pr: &PrId, way: Merging, seen: &str) -> Result<(), Lack> {
        self.merges(pr, way, seen)
    }

    fn run_again(&self, pr: &PrId, jobs: &[JobId]) -> Result<(), Lack> {
        self.runs_again(pr, jobs)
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
