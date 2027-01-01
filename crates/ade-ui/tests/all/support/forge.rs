use std::path::Path;
use std::sync::{Arc, Mutex};

use ade_core::forge::{Check, Issue, JobId, Merging, Outcome, Pr, PrId, Repo, Rules, Thread};
use ade_core::{BusEvent, BusRecv, EventBus, SessionId, TaskSession};
use ade_forge::{Body, Door, Doors, Draft, Kind, Lack, Marks, Read, Sought};
use ade_ui::Shell;
use ade_ui::cockpit::PanelTab;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use serde_json::json;

use super::review::{Desk, desk};
use super::{frame, open_on};

pub const BRANCH: &str = "feature/splits";
pub const ADDRESS: &str = "git@github.com:harbor/app.git";

pub fn check(name: &str, outcome: &Outcome) -> Check {
    serde_json::from_value(json!({
        "name": name, "group": "ci", "outcome": outcome,
        "job": { "run": 7, "job": name.len() },
        "began_at": "2026-12-24T17:39:09Z", "ended_at": "2026-12-24T17:42:49Z",
    }))
    .unwrap()
}

pub fn pr_42(checks: &[(&str, Outcome)]) -> Pr {
    let id = Repo::at(ADDRESS).unwrap().pr(42);
    let checks: Vec<Check> = checks.iter().map(|(name, how)| check(name, how)).collect();
    serde_json::from_value(json!({
        "url": id.page(), "id": id, "title": "Uneven splits", "state": "open",
        "is_draft": false, "head": "1a2b3c4d5e6f", "branch": BRANCH, "base": "main",
        "from_a_fork": false, "joins": "yes", "gate": "open", "review": "not_needed",
        "checks": checks, "files": 8, "added": 99, "removed": 10, "commit_count": 3,
        "changed_at": "2026-12-24T17:39:09Z",
    }))
    .unwrap()
}

pub struct Server {
    pub says: Mutex<Result<Pr, Lack>>,
    pub asked: Mutex<Vec<String>>,
    pub log: Mutex<Vec<u8>>,
    pub threads: Mutex<Vec<Thread>>,
    pub rules: Mutex<Rules>,
    pub does: Mutex<Result<(), Lack>>,
    pub finds: Mutex<bool>,
    pub issues: Mutex<Vec<(Issue, Body)>>,
    pub is_silent: Mutex<bool>,
    pub shut: Mutex<Option<Lack>>,
}

impl Server {
    pub fn saying(pr: Pr) -> Arc<Self> {
        Arc::new(Self {
            says: Mutex::new(Ok(pr)),
            asked: Mutex::default(),
            log: Mutex::default(),
            threads: Mutex::default(),
            rules: Mutex::new(Rules {
                ways: vec![Merging::Squash, Merging::Merge],
                usual: Merging::Squash,
                may_merge: true,
                base: "main".to_owned(),
                deletes_branch: false,
                is_fork: false,
            }),
            does: Mutex::new(Ok(())),
            finds: Mutex::new(true),
            issues: Mutex::default(),
            is_silent: Mutex::default(),
            shut: Mutex::default(),
        })
    }

    pub fn says(&self, now: Result<Pr, Lack>) {
        *self.says.lock().unwrap() = now;
    }

    pub fn heard(&self, begins: &str) -> Vec<String> {
        let asked = self.asked.lock().unwrap();
        let such = asked.iter().filter(|what| what.starts_with(begins));
        such.cloned().collect()
    }

    fn answers(&self) -> Result<(), Lack> {
        match *self.is_silent.lock().unwrap() {
            true => Err(Lack::Offline),
            false => Ok(()),
        }
    }

    fn hears(&self, what: &str) {
        self.asked.lock().unwrap().push(what.to_owned());
    }
}

impl Door for Server {
    fn find(
        &self,
        repo: &Repo,
        branch: &str,
        _is_known_here: &dyn Fn(&str) -> bool,
    ) -> Result<Vec<PrId>, Lack> {
        self.hears(&format!("find {branch}"));
        let finds = *self.finds.lock().unwrap();
        Ok(finds.then(|| repo.pr(42)).into_iter().collect())
    }

    fn read(&self, _pr: &PrId, _known: Option<&Marks>) -> Result<Read<Pr>, Lack> {
        self.hears("read");
        let says = self.says.lock().unwrap().clone();
        says.map(|pr| Read::New(pr, Marks::default()))
    }

    fn threads(&self, _pr: &PrId) -> Result<Vec<Thread>, Lack> {
        self.hears("threads");
        self.answers()?;
        Ok(self.threads.lock().unwrap().clone())
    }

    fn log(&self, _pr: &PrId, job: JobId) -> Result<Vec<u8>, Lack> {
        self.hears(&format!("log {}", job.job));
        Ok(self.log.lock().unwrap().clone())
    }

    fn rules(&self, _repo: &Repo) -> Result<Rules, Lack> {
        self.answers()?;
        Ok(self.rules.lock().unwrap().clone())
    }

    fn create(&self, repo: &Repo, draft: &Draft) -> Result<PrId, Lack> {
        let kind = if draft.is_draft { "draft" } else { "pr" };
        self.hears(&format!("create {kind} {}: {}", draft.base, draft.title));
        self.does.lock().unwrap().clone().map(|()| repo.pr(42))
    }

    fn merge(&self, pr: &PrId, way: Merging, seen: &str) -> Result<(), Lack> {
        self.hears(&format!("merge {} {way:?} {seen}", pr.number));
        self.does.lock().unwrap().clone()
    }

    fn run_again(&self, _pr: &PrId, jobs: &[JobId]) -> Result<(), Lack> {
        let jobs: Vec<String> = jobs.iter().map(|job| job.job.to_string()).collect();
        self.hears(&format!("again {}", jobs.join(" ")));
        self.does.lock().unwrap().clone()
    }

    fn delete_branch(&self, _repo: &Repo, branch: &str, seen: &str) -> Result<(), Lack> {
        self.hears(&format!("delete {branch} {seen}"));
        self.does.lock().unwrap().clone()
    }

    fn issues(&self, _repo: &Repo, sought: &Sought) -> Result<Vec<Issue>, Lack> {
        self.hears(&format!("issues {sought:?}"));
        let known = self.issues.lock().unwrap();
        Ok(known.iter().map(|(issue, _)| issue.clone()).collect())
    }

    fn issue(&self, _repo: &Repo, number: u64) -> Result<(Issue, Body), Lack> {
        self.hears(&format!("issue {number}"));
        let known = self.issues.lock().unwrap();
        let found = known.iter().find(|(issue, _)| issue.number == number);
        found.cloned().ok_or(Lack::NotSeen { account: None })
    }

    fn close_issue(&self, _repo: &Repo, number: u64) -> Result<(), Lack> {
        self.hears(&format!("close {number}"));
        let mut known = self.issues.lock().unwrap();
        for (issue, _) in known.iter_mut().filter(|(it, _)| it.number == number) {
            issue.is_open = false;
        }
        Ok(())
    }

    fn comment(&self, repo: &Repo, issue: u64, text: &str) -> Result<(), Lack> {
        self.hears(&format!("comment {issue} in {repo}: {text}"));
        self.does.lock().unwrap().clone()
    }
}

pub struct There(pub Arc<Server>);

impl Doors for There {
    fn door(&self, _kind: Kind) -> Result<Arc<dyn Door>, Lack> {
        match self.0.shut.lock().unwrap().clone() {
            Some(lack) => Err(lack),
            None => Ok(Arc::clone(&self.0) as Arc<dyn Door>),
        }
    }

    fn is_in_the_history(&self, _root: &Path, _sha: &str) -> bool {
        true
    }
}

pub fn stands_on_a_sent_branch(desk: &Desk) {
    desk.repo.git(&["switch", "--quiet", "-c", BRANCH]);
    desk.repo.write("src/splits.txt", "by percent\n");
    desk.repo.git(&["add", "-A"]);
    desk.repo
        .git(&["commit", "--quiet", "-m", "Split by percent"]);
    desk.repo.git(&["remote", "add", "origin", ADDRESS]);
    let nowhere = desk.repo.root.join("nowhere/");
    let instead = format!("url.{}.insteadOf", nowhere.display());
    desk.repo.git(&["config", &instead, "git@github.com:"]);
    let there = format!("refs/remotes/origin/{BRANCH}");
    desk.repo.git(&["update-ref", &there, "HEAD"]);
    desk.repo
        .git(&["config", &format!("branch.{BRANCH}.remote"), "origin"]);
    let merges = format!("refs/heads/{BRANCH}");
    desk.repo
        .git(&["config", &format!("branch.{BRANCH}.merge"), &merges]);
}

pub fn a_chat_in(desk: &Desk, cx: &mut VisualTestContext) -> SessionId {
    a_chat_called(desk, SessionId::new(), cx)
}

fn a_chat_called(desk: &Desk, id: SessionId, cx: &mut VisualTestContext) -> SessionId {
    let chat = TaskSession::new("Uneven splits", "Split by percent", &desk.repo.root);
    let mut chat = chat.with_id(id);
    chat.project_id = Some(desk.project);
    let told = BusRecv::Event(BusEvent::Session(Arc::new(chat)));
    desk.cockpit.update(cx, |cockpit, cx| {
        cockpit.receive(vec![told], cx);
        cockpit.open_session(id, cx);
        cockpit.show_panel(PanelTab::Changes, cx);
    });
    frame(cx);
    id
}

pub fn followed<'a>(
    cx: &'a mut TestAppContext,
    server: &Arc<Server>,
) -> (Desk, Entity<Shell>, &'a mut VisualTestContext) {
    followed_on(cx, server, &EventBus::default())
}

pub fn followed_on<'a>(
    cx: &'a mut TestAppContext,
    server: &Arc<Server>,
    bus: &EventBus,
) -> (Desk, Entity<Shell>, &'a mut VisualTestContext) {
    followed_as(cx, server, bus, SessionId::new())
}

pub fn followed_as<'a>(
    cx: &'a mut TestAppContext,
    server: &Arc<Server>,
    bus: &EventBus,
    id: SessionId,
) -> (Desk, Entity<Shell>, &'a mut VisualTestContext) {
    let (shell, cx) = open_on(cx, bus);
    let desk = desk(&shell, cx);
    stands_on_a_sent_branch(&desk);
    let session = a_chat_called(&desk, id, cx);
    let desk = Desk { session, ..desk };
    desk.wait_for(cx, "the branch to be on the server", |view| {
        view.snapshot.upstream.is_some() && view.repo.is_some()
    });
    let doors = Arc::new(There(Arc::clone(server)));
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.follow_prs(doors, cx));
    (desk, shell, cx)
}
