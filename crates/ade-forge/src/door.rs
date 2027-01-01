use ade_core::forge::{Issue, JobId, Merging, Pr, PrId, Repo, Rules, Thread};

use ade_core::lack::Lack;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    pub(crate) head: String,
    pub(crate) pr: Option<String>,
    pub(crate) runs: Option<String>,
    pub(crate) statuses: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Read<T> {
    Same,
    New(T, Marks),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Draft {
    pub branch: String,
    pub base: String,
    pub title: String,
    pub body: String,
    pub is_draft: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sought {
    Mine,
    Words(String),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Body {
    pub text: String,
    pub is_cut: bool,
    pub hid_something: bool,
}

pub trait Door: Send + Sync {
    fn find(
        &self,
        repo: &Repo,
        branch: &str,
        is_known_here: &dyn Fn(&str) -> bool,
    ) -> Result<Vec<PrId>, Lack>;

    fn read(&self, pr: &PrId, known: Option<&Marks>) -> Result<Read<Pr>, Lack>;

    fn threads(&self, pr: &PrId) -> Result<Vec<Thread>, Lack>;

    fn log(&self, pr: &PrId, job: JobId) -> Result<Vec<u8>, Lack>;

    fn rules(&self, repo: &Repo) -> Result<Rules, Lack>;

    fn create(&self, repo: &Repo, draft: &Draft) -> Result<PrId, Lack>;

    fn merge(&self, pr: &PrId, way: Merging, seen: &str) -> Result<(), Lack>;

    fn run_again(&self, pr: &PrId, jobs: &[JobId]) -> Result<(), Lack>;

    fn delete_branch(&self, repo: &Repo, branch: &str, seen: &str) -> Result<(), Lack>;

    fn issues(&self, repo: &Repo, sought: &Sought) -> Result<Vec<Issue>, Lack>;

    fn issue(&self, repo: &Repo, number: u64) -> Result<(Issue, Body), Lack>;

    fn close_issue(&self, repo: &Repo, number: u64) -> Result<(), Lack>;

    fn comment(&self, repo: &Repo, issue: u64, text: &str) -> Result<(), Lack>;
}
