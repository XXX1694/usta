use std::path::Path;
use std::sync::{Arc, Mutex};

use ade_core::forge::{Check, JobId, Outcome, Pr, PrId, Repo, Rules, Thread};
use ade_core::{BusEvent, BusRecv, EventBus, SessionId, TaskSession};
use ade_forge::{Door, Doors, Kind, Lack, Marks, Read};
use ade_ui::Shell;
use ade_ui::cockpit::PanelTab;
use gpui_kit::{Entity, TestAppContext, VisualTestContext};
use serde_json::json;

use super::review::{Desk, desk};
use super::{frame, open_on};

pub const BRANCH: &str = "feature/splits";
const ADDRESS: &str = "git@github.com:harbor/app.git";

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
}

impl Server {
    pub fn saying(pr: Pr) -> Arc<Self> {
        Arc::new(Self {
            says: Mutex::new(Ok(pr)),
            asked: Mutex::default(),
            log: Mutex::default(),
            threads: Mutex::default(),
        })
    }

    pub fn says(&self, now: Result<Pr, Lack>) {
        *self.says.lock().unwrap() = now;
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
        Ok(vec![repo.pr(42)])
    }

    fn read(&self, _pr: &PrId, _known: Option<&Marks>) -> Result<Read<Pr>, Lack> {
        self.hears("read");
        let says = self.says.lock().unwrap().clone();
        says.map(|pr| Read::New(pr, Marks::default()))
    }

    fn threads(&self, _pr: &PrId) -> Result<Vec<Thread>, Lack> {
        self.hears("threads");
        Ok(self.threads.lock().unwrap().clone())
    }

    fn log(&self, _pr: &PrId, job: JobId) -> Result<Vec<u8>, Lack> {
        self.hears(&format!("log {}", job.job));
        Ok(self.log.lock().unwrap().clone())
    }

    fn rules(&self, _repo: &Repo) -> Result<Rules, Lack> {
        Err(Lack::NoProgram)
    }
}

pub struct There(pub Arc<Server>);

impl Doors for There {
    fn door(&self, _kind: Kind) -> Result<Arc<dyn Door>, Lack> {
        Ok(Arc::clone(&self.0) as Arc<dyn Door>)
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
    let there = format!("refs/remotes/origin/{BRANCH}");
    desk.repo.git(&["update-ref", &there, "HEAD"]);
    desk.repo
        .git(&["config", &format!("branch.{BRANCH}.remote"), "origin"]);
    let merges = format!("refs/heads/{BRANCH}");
    desk.repo
        .git(&["config", &format!("branch.{BRANCH}.merge"), &merges]);
}

fn a_chat_in(desk: &Desk, cx: &mut VisualTestContext) -> SessionId {
    let mut chat = TaskSession::new("Uneven splits", "Split by percent", &desk.repo.root);
    chat.project_id = Some(desk.project);
    let id = chat.id;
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
    let bus = EventBus::default();
    let (shell, cx) = open_on(cx, &bus);
    let desk = desk(&shell, cx);
    stands_on_a_sent_branch(&desk);
    let session = a_chat_in(&desk, cx);
    let desk = Desk { session, ..desk };
    desk.wait_for(cx, "the branch to be on the server", |view| {
        view.snapshot.upstream.is_some() && view.repo.is_some()
    });
    let doors = Arc::new(There(Arc::clone(server)));
    desk.cockpit
        .update(cx, |cockpit, cx| cockpit.follow_prs(doors, cx));
    (desk, shell, cx)
}
