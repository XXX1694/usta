mod checks;
mod issues;
mod jobs;
mod reply;
mod rules;
mod talk;
mod told;
mod write;
mod wrong;

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Duration;

use ade_core::forge::{Issue, JobId, Merging, Pr, PrId, PrState, Repo, Rules, Thread, named};
use ade_core::lack::Lack;
use ade_core::program::{Answer, Program};
use ade_core::time;
use serde::Deserialize;

use crate::door::{Body, Door, Draft, Marks, Read, Sought};
use jobs::{Job, Jobs};
use reply::Reply;
use talk::Talk;
use told::not_understood;
use wrong::lack_of;

const SOON: Duration = Duration::from_secs(20);
const A_LOG: Duration = Duration::from_secs(60);
const MOST_KNOWN: usize = 500;

pub struct Hub {
    gh: Program,
    from_the_terminal: Option<Program>,
    is_from_the_terminal: AtomicBool,
    me: OnceLock<String>,
    known: Mutex<Known>,
}

#[derive(Default)]
struct Known {
    jobs: HashMap<u64, Job>,
    runs: HashMap<u64, bool>,
}

#[derive(Deserialize)]
struct Head {
    sha: String,
}

#[derive(Deserialize)]
struct OnlyHead {
    head: Head,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Found {
    number: u64,
    state: String,
    head_ref_oid: String,
    #[serde(default)]
    is_cross_repository: bool,
    #[serde(default)]
    updated_at: String,
}

struct At<'a> {
    hub: &'a Hub,
    repo: &'a Repo,
}

impl Hub {
    pub fn new(gh: Program) -> Self {
        Self {
            gh: gh.unattended(),
            from_the_terminal: None,
            is_from_the_terminal: AtomicBool::new(false),
            me: OnceLock::new(),
            known: Mutex::default(),
        }
    }

    #[must_use]
    pub fn or_as_in_the_terminal(mut self, login_shell: &Path) -> Self {
        self.from_the_terminal = Some(self.gh.clone().as_in_the_terminal(login_shell));
        self
    }

    fn known(&self) -> MutexGuard<'_, Known> {
        let mut known = self.known.lock().unwrap_or_else(PoisonError::into_inner);
        if known.jobs.len() + known.runs.len() > MOST_KNOWN {
            *known = Known::default();
        }
        known
    }

    fn ask(&self, args: &[&str], patience: Duration) -> Result<Answer, Lack> {
        let terminal = self.from_the_terminal.as_ref();
        let is_from_there = self.is_from_the_terminal.load(Ordering::Relaxed);
        if let Some(gh) = terminal.filter(|_| is_from_there) {
            return Ok(gh.ask(args, patience)?);
        }
        let answer = self.gh.ask(args, patience)?;
        let wants_a_sign_in = !answer.is_good() && lack_of(&answer, None) == Lack::NoSignIn;
        let Some(gh) = terminal.filter(|_| wants_a_sign_in) else {
            return Ok(answer);
        };
        let second = gh.ask(args, patience)?;
        if second.is_good() {
            self.is_from_the_terminal.store(true, Ordering::Relaxed);
            return Ok(second);
        }
        Ok(answer)
    }

    fn lack(&self, answer: &Answer) -> Lack {
        lack_of(answer, self.me.get().map(String::as_str))
    }

    fn told(&self, args: &[&str]) -> Result<Vec<u8>, Lack> {
        let answer = self.ask(args, SOON)?;
        match answer.is_good() {
            true => Ok(answer.printed),
            false => Err(self.lack(&answer)),
        }
    }

    fn me(&self, repo: &Repo) -> Option<&str> {
        if self.me.get().is_none() {
            let asks = ["api", "--hostname", &repo.domain, "user", "--jq", ".login"];
            let said = self.told(&asks).ok()?;
            let login = named(&String::from_utf8_lossy(&said));
            if !login.is_empty() {
                return Some(self.me.get_or_init(|| login));
            }
        }
        self.me.get().map(String::as_str)
    }

    fn since(
        &self,
        repo: &Repo,
        what: &str,
        mark: Option<&String>,
    ) -> Result<Option<Answer>, Lack> {
        let place = format!("repos/{}/{what}", repo.path);
        let seen = mark.map(|mark| format!("If-None-Match: {mark}"));
        let mut args = vec!["api", "--hostname", &repo.domain, "-i", &place];
        if let Some(seen) = &seen {
            args.extend(["-H", seen]);
        }
        let answer = self.ask(&args, SOON)?;
        let reply = Reply::of(&answer.printed);
        let is_the_same = reply.as_ref().is_some_and(Reply::is_the_same);
        let limit = reply.and_then(|reply| reply.limit(time::now()));
        if is_the_same {
            return Ok(None);
        }
        if answer.is_good() {
            return Ok(Some(answer));
        }
        Err(limit.unwrap_or_else(|| self.lack(&answer)))
    }

    fn marks_since(&self, pr: &PrId, known: &Marks) -> Result<Option<Marks>, Lack> {
        let mut marks = known.clone();
        let mut is_new = false;
        let place = format!("pulls/{}", pr.number);
        if let Some(answer) = self.since(&pr.repo, &place, known.pr.as_ref())? {
            let reply = Reply::of(&answer.printed);
            let body = reply.as_ref().map_or(&answer.printed[..], |it| it.body);
            let told: OnlyHead =
                serde_json::from_slice(body).map_err(|error| not_understood(&error))?;
            marks.pr = reply.and_then(|reply| reply.mark());
            let head = named(&told.head.sha);
            if head != known.head {
                marks.runs = None;
                marks.statuses = None;
                marks.head = head;
            }
            is_new = true;
        }
        let runs = format!("commits/{}/check-runs?per_page=100", marks.head);
        if let Some(answer) = self.since(&pr.repo, &runs, marks.runs.as_ref())? {
            marks.runs = Reply::of(&answer.printed).and_then(|reply| reply.mark());
            is_new = true;
        }
        let statuses = format!("commits/{}/status", marks.head);
        if let Some(answer) = self.since(&pr.repo, &statuses, marks.statuses.as_ref())? {
            marks.statuses = Reply::of(&answer.printed).and_then(|reply| reply.mark());
            is_new = true;
        }
        Ok(is_new.then_some(marks))
    }

    fn found(
        &self,
        repo: &Repo,
        branch: &str,
        is_known_here: &dyn Fn(&str) -> bool,
    ) -> Result<Vec<PrId>, Lack> {
        let place = repo.to_string();
        let head = format!("--head={branch}");
        let fields = "number,state,headRefOid,isCrossRepository,updatedAt";
        let asks = [
            "pr", "list", "-R", &place, &head, "--state", "all", "--limit", "10", "--json", fields,
        ];
        let said = self.told(&asks)?;
        let mut found: Vec<Found> =
            serde_json::from_slice(&said).map_err(|error| not_understood(&error))?;
        found.retain(|pr| !pr.is_cross_repository);
        found.sort_by(|one, other| other.updated_at.cmp(&one.updated_at));
        let (open, over): (Vec<_>, Vec<_>) = found.into_iter().partition(|pr| pr.state == "OPEN");
        if !open.is_empty() {
            return Ok(open.iter().map(|pr| repo.pr(pr.number)).collect());
        }
        let ours = over.iter().find(|pr| is_known_here(&pr.head_ref_oid));
        Ok(ours.map(|pr| repo.pr(pr.number)).into_iter().collect())
    }

    fn talk(&self, pr: &PrId, query: &str) -> Result<Option<Talk>, Lack> {
        let Some((owner, name)) = pr.repo.path.split_once('/') else {
            return Ok(None);
        };
        let (owner, name) = (format!("o={owner}"), format!("r={name}"));
        let number = format!("n={}", pr.number);
        let host = pr.repo.domain.as_str();
        let args = [
            "api",
            "--hostname",
            host,
            "graphql",
            "-f",
            &owner,
            "-f",
            &name,
            "-F",
            &number,
            "-f",
            query,
        ];
        Talk::of(&self.told(&args)?)
    }

    fn whole(&self, id: &PrId) -> Result<Pr, Lack> {
        let (number, repo) = (id.number.to_string(), id.repo.to_string());
        let asks = [
            "pr",
            "view",
            &number,
            "-R",
            &repo,
            "--json",
            told::PR_FIELDS,
        ];
        let mut pr = told::pr(&self.told(&asks)?, id)?;
        if pr.state != PrState::Open {
            return Ok(pr);
        }
        let at = At {
            hub: self,
            repo: &id.repo,
        };
        jobs::look_into(&mut pr.checks, &at)?;
        if let Some(talk) = self.talk(id, talk::IN_SHORT)? {
            pr.open_threads = talk.open;
            if talk.is_in_a_queue {
                pr.state = PrState::Queued;
            }
        }
        Ok(pr)
    }
}

impl At<'_> {
    fn action(&self, what: &str, number: u64) -> Result<Option<Vec<u8>>, Lack> {
        let place = format!("repos/{}/actions/{what}/{number}", self.repo.path);
        let asks = ["api", "--hostname", &self.repo.domain, &place];
        match self.hub.told(&asks) {
            Ok(said) => Ok(Some(said)),
            Err(lack) if lack.may_pass() => Err(lack),
            Err(_) => Ok(None),
        }
    }
}

impl Jobs for At<'_> {
    fn job(&self, id: JobId) -> Result<Option<Job>, Lack> {
        if let Some(job) = self.hub.known().jobs.get(&id.job) {
            return Ok(Some(job.clone()));
        }
        let job = self
            .action("jobs", id.job)?
            .and_then(|said| jobs::job(&said));
        if let Some(job) = &job {
            self.hub.known().jobs.insert(id.job, job.clone());
        }
        Ok(job)
    }

    fn did_the_run_fail(&self, run: u64) -> Result<bool, Lack> {
        if let Some(failed) = self.hub.known().runs.get(&run) {
            return Ok(*failed);
        }
        let Some(said) = self.action("runs", run)? else {
            return Ok(false);
        };
        Ok(match jobs::run_ended(&said) {
            Some(failed) => {
                self.hub.known().runs.insert(run, failed);
                failed
            }
            None => false,
        })
    }
}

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

    fn run_again(&self, pr: &PrId, job: JobId) -> Result<(), Lack> {
        self.runs_again(pr, job)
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
}
