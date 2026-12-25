use ade_core::forge::{JobId, Pr, PrId, Repo, Rules, Thread};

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
}
