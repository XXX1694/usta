mod ground;
mod news;

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use ade_core::broke::{Answer, Next, Search, Verdict, told_by, turns_between};
use ade_core::{Checkpoint, Ended, SessionId};
use ade_git::{Apart, Checkpoints, GitError, Stand, is_private};
use ade_project::gates::{self, Fault, is_made_anew};
use ade_project::{Check, Gates};
use ade_services::{Docker, Env, Met, bases_met_in, env_of_a_copy};
use chrono::{DateTime, Utc};
use tokio::sync::{mpsc::UnboundedSender, watch};
use tokio::task::spawn_blocking;

pub use news::{BrokeNews, Culprit, Finding, NotChecked};

const LONGER: u64 = 2;

#[derive(Clone, Debug)]
pub struct Quest {
    pub session: SessionId,
    pub folder: PathBuf,
    pub home: PathBuf,
    pub shell: String,
    pub check: Check,
    pub seconds: u64,
    pub output: String,
    pub ended: Option<Ended>,
    pub records: Vec<(DateTime<Utc>, bool)>,
    pub is_shared: bool,
    pub docker: Option<Docker>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Survey {
    pub states: Vec<Vec<Checkpoint>>,
    pub about_runs: usize,
    pub bases: Vec<Met>,
}

struct Seeking {
    quest: Quest,
    kept: Checkpoints,
    stands: Vec<Stand>,
    search: Search,
    apart: Arc<Apart>,
    env: Env,
    bases: Vec<Met>,
    laid: usize,
    unknown: Vec<(usize, NotChecked)>,
}

enum Way {
    Stopped,
    BaseNotKnown,
    Lost(GitError),
}

impl From<GitError> for Way {
    fn from(error: GitError) -> Self {
        Self::Lost(error)
    }
}

pub fn clears_what_was_left(home: &std::path::Path) {
    Apart::clears_what_was_left(home);
}

pub fn is_worth_seeking(ended: Option<&Ended>) -> bool {
    !matches!(
        ended,
        Some(Ended::NotStarted(_) | Ended::Stopped | Ended::LeftOut)
    )
}

impl Quest {
    #[must_use]
    pub fn beside(self, docker: Option<Docker>) -> Self {
        Self { docker, ..self }
    }

    fn kept(&self) -> Result<Checkpoints, GitError> {
        Checkpoints::of(&self.folder, &self.session.to_string())
    }

    fn search(&self, stands: &[Stand]) -> Search {
        let told = told_by(&points_of(stands), &self.records);
        Search::among(stands.len()).told(told)
    }

    pub fn survey(&self) -> Result<Survey, GitError> {
        let stands = self.kept()?.stands()?;
        Ok(Survey {
            about_runs: self.search(&stands).about_runs(),
            states: points_of(&stands),
            bases: self.bases(),
        })
    }

    fn bases(&self) -> Vec<Met> {
        let env = env_of_a_copy(&self.folder).unwrap_or_default();
        let mut met = bases_met_in(&self.folder, &env);
        if let Some(docker) = &self.docker {
            met.extend(ground::volumes_met(docker, &self.shell, &self.folder));
        }
        met.sort_unstable();
        met.dedup();
        met
    }

    fn symptom(&self) -> Fault {
        match self.ended {
            Some(Ended::TooLong(_)) => Fault::TooLong,
            _ => gates::fault_in(&self.output),
        }
    }

    pub async fn seek(self, mut stop: watch::Receiver<bool>, tell: UnboundedSender<BrokeNews>) {
        let is_over = Arc::new(AtomicBool::new(false));
        let kept = self.kept();
        let finding = match self.goes(&mut stop, &is_over, &tell).await {
            Ok(finding) => finding,
            Err(Way::Stopped) => Finding::Stopped,
            Err(Way::BaseNotKnown) => Finding::BaseNotKnown,
            Err(Way::Lost(error)) => Finding::Trouble(error.to_string()),
        };
        let let_go = move || kept.and_then(|kept| kept.lets_the_stands_go());
        let _ = spawn_blocking(let_go).await;
        let _ = tell.send(BrokeNews::Over(finding));
    }

    async fn goes(
        self,
        stop: &mut watch::Receiver<bool>,
        is_over: &Arc<AtomicBool>,
        tell: &UnboundedSender<BrokeNews>,
    ) -> Result<Finding, Way> {
        let _ = tell.send(BrokeNews::Prepares);
        let quest = self;
        let over = Arc::clone(is_over);
        let begins = move || Seeking::begins(quest, &over);
        let mut seeking = within(stop, is_over, begins).await??;
        let found = seeking.seeks(stop, is_over, tell).await;
        ground::clears_containers(&seeking.quest.shell, &seeking.apart, &seeking.env).await;
        let clears = move || seeking.clears();
        let _ = spawn_blocking(clears).await;
        found
    }
}

fn points_of(stands: &[Stand]) -> Vec<Vec<Checkpoint>> {
    stands.iter().map(|stand| stand.points.clone()).collect()
}

async fn stopped(stop: &mut watch::Receiver<bool>) {
    let _ = stop.wait_for(|stop| *stop).await;
}

async fn within<T: Send + 'static>(
    stop: &mut watch::Receiver<bool>,
    is_over: &AtomicBool,
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, Way> {
    let mut working = spawn_blocking(work);
    let done = tokio::select! {
        done = &mut working => done,
        () = stopped(stop) => {
            is_over.store(true, Ordering::Relaxed);
            drop(working.await);
            return Err(Way::Stopped);
        }
    };
    done.map_err(|error| Way::Lost(std::io::Error::other(error).into()))
}

impl Seeking {
    fn begins(quest: Quest, is_over: &AtomicBool) -> Result<Self, Way> {
        let given = env_of_a_copy(&quest.folder).map_err(|_| Way::BaseNotKnown)?;
        let kept = quest.kept()?;
        let stands = kept.holds_the_stands()?;
        let Some(now) = stands.last() else {
            return Err(GitError::InvalidName(quest.session.to_string()).into());
        };
        let mut apart = Apart::begin(&kept, &quest.folder, &quest.home)?;
        let env = ground::env_in(&apart, given);
        apart.lays(now)?;
        apart.brings(now, is_over)?;
        Ok(Self {
            search: quest.search(&stands),
            laid: stands.len() - 1,
            apart: Arc::new(apart),
            env,
            bases: quest.bases(),
            unknown: Vec::new(),
            quest,
            kept,
            stands,
        })
    }

    async fn seeks(
        &mut self,
        stop: &mut watch::Receiver<bool>,
        is_over: &AtomicBool,
        tell: &UnboundedSender<BrokeNews>,
    ) -> Result<Finding, Way> {
        let _ = tell.send(BrokeNews::Stands(Survey {
            about_runs: self.search.about_runs(),
            states: points_of(&self.stands),
            bases: self.bases.clone(),
        }));
        loop {
            let at = match self.search.step() {
                Next::Run(at) => at,
                Next::Over(verdict) => return self.finds(verdict).await,
            };
            let _ = tell.send(BrokeNews::Runs {
                at,
                done: self.search.runs(),
                about: self.search.about_runs(),
            });
            if self.laid != at {
                let (apart, stand) = (Arc::clone(&self.apart), self.stands[at].clone());
                within(stop, is_over, move || apart.lays(&stand)).await??;
                self.laid = at;
            }
            let answer = self.runs(at, stop).await?;
            self.search.hears(at, answer);
            let _ = tell.send(BrokeNews::Heard { at, answer });
        }
    }

    async fn runs(&mut self, at: usize, stop: &mut watch::Receiver<bool>) -> Result<Answer, Way> {
        let plan = Gates {
            timeout_seconds: self.quest.seconds * LONGER,
            ..Gates::of([self.quest.check.in_the_background()])
        };
        let folder = self.apart.folder().to_path_buf();
        let report = tokio::select! {
            report = gates::run(&self.quest.shell, &folder, &self.env, &plan, |_| {}) => report,
            () = stopped(stop) => return Err(Way::Stopped),
        };
        let Some(checked) = report.checked.first() else {
            return Ok(Answer::Unknown);
        };
        let Some(fault) = checked.outcome.fault(&checked.output) else {
            return Ok(Answer::Passed);
        };
        let symptom = self.quest.symptom();
        let why = match fault {
            Fault::NotStarted => NotChecked::NotStarted,
            Fault::TooLong if symptom != Fault::TooLong => NotChecked::TooLong,
            Fault::DoesNotBuild if symptom != Fault::DoesNotBuild => NotChecked::DoesNotBuild,
            _ => match self.lacks(at, &checked.output) {
                lacks if lacks.is_empty() => return Ok(Answer::Failed),
                lacks => NotChecked::Lacks(lacks),
            },
        };
        self.unknown.push((at, why));
        Ok(Answer::Unknown)
    }

    fn lacks(&self, at: usize, output: &str) -> Vec<String> {
        let mut lacks = self.apart.lacks(&self.stands[at]);
        lacks.retain(|name| {
            let name = name.trim_end_matches('/');
            is_private(name) || is_named_in(output, name)
        });
        let skipped = self.apart.skipped().iter();
        lacks.extend(skipped.filter(|name| !is_made_anew(name)).cloned());
        lacks.sort_unstable();
        lacks.dedup();
        lacks
    }

    async fn finds(&self, verdict: Verdict) -> Result<Finding, Way> {
        let (good, bad) = match verdict {
            Verdict::Broke { good, bad } => (good, bad),
            Verdict::Always { since } => return Ok(Finding::Always { since }),
            Verdict::Unsteady { at } => return Ok(Finding::Unsteady { at }),
            Verdict::PassesApart => return Ok(Finding::PassesApart),
            Verdict::FailsApart => return Ok(Finding::FailsApart),
            Verdict::Unknown => return Ok(Finding::NotChecked(self.unknown.clone())),
        };
        let trees = (
            self.stands[good].tree.clone(),
            self.stands[bad].tree.clone(),
        );
        let (from, to) = trees.clone();
        let kept = self.kept.clone();
        let counted = spawn_blocking(move || kept.counted_between(&from, &to)).await;
        let counted = counted.map_err(|error| Way::Lost(std::io::Error::other(error).into()))?;
        let mut turns = turns_between(&points_of(&self.stands), good, bad);
        if self.quest.is_shared {
            turns
                .iter_mut()
                .for_each(|turn| turn.hand = turn.hand.among_others());
        }
        Ok(Finding::Broke(Box::new(Culprit {
            turns,
            changes: counted?,
            back_to: self.stands[good].points.last().cloned(),
            not_checked: self.unknown.len(),
            runs: self.search.runs(),
            trees,
        })))
    }

    fn clears(self) {
        drop(self.apart);
    }
}

fn is_named_in(output: &str, name: &str) -> bool {
    let goes_on = |letter: Option<char>| {
        letter.is_some_and(|letter| letter.is_alphanumeric() || "-_.".contains(letter))
    };
    output.match_indices(name).any(|(at, found)| {
        let (before, after) = (&output[..at], &output[at + found.len()..]);
        !goes_on(before.chars().next_back()) && !goes_on(after.chars().next())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_file_is_to_blame_only_when_the_check_names_it() {
        let output = "ENOENT: no such file, open '/a/b/seed.json'\nsee the changelog";
        assert!(is_named_in(output, "seed.json"));
        assert!(!is_named_in(output, "log"));
        assert!(!is_named_in(output, "d.json"));
    }
}
