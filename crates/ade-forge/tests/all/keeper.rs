use std::path::Path;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use ade_core::ids::SessionId;
use ade_forge::{
    Body, Door, Doors, Draft, Hub, Issue, JobId, Keeper, Kind, Lack, Marks, Merging, News, Outcome,
    Pr, PrId, Read, Repo, Rules, Sought, Thread,
};

use crate::pretend::{Pretend, Says};
use crate::rota::{place, pr};
use crate::said::{harbor, pr_42, told};

const LONG: Duration = Duration::from_secs(60);

struct Stands {
    door: Arc<dyn Door>,
}

impl Doors for Stands {
    fn door(&self, kind: Kind) -> Result<Arc<dyn Door>, Lack> {
        match kind {
            Kind::GitHub => Ok(Arc::clone(&self.door)),
            Kind::GitLab => Err(Lack::NoProgram),
        }
    }

    fn is_in_the_history(&self, root: &Path, sha: &str) -> bool {
        root == Path::new("/work/harbor_app") && sha == "1a2b3c4"
    }
}

#[derive(Default)]
struct Asked {
    finds: Mutex<Vec<bool>>,
}

impl Door for Asked {
    fn find(
        &self,
        repo: &Repo,
        _branch: &str,
        is_known_here: &dyn Fn(&str) -> bool,
    ) -> Result<Vec<PrId>, Lack> {
        self.finds.lock().unwrap().push(is_known_here("1a2b3c4"));
        Ok(vec![repo.pr(42)])
    }

    fn read(&self, _pr: &PrId, _known: Option<&Marks>) -> Result<Read<Pr>, Lack> {
        Ok(Read::New(pr(&[Outcome::Passed]), Marks::default()))
    }

    fn threads(&self, _pr: &PrId) -> Result<Vec<Thread>, Lack> {
        Ok(Vec::new())
    }

    fn log(&self, _pr: &PrId, _job: JobId) -> Result<Vec<u8>, Lack> {
        Ok(Vec::new())
    }

    fn rules(&self, _repo: &Repo) -> Result<Rules, Lack> {
        Err(Lack::NoProgram)
    }

    fn create(&self, _repo: &Repo, _draft: &Draft) -> Result<PrId, Lack> {
        Err(Lack::NoProgram)
    }

    fn merge(&self, _pr: &PrId, _way: Merging, _seen: &str) -> Result<(), Lack> {
        Err(Lack::NoProgram)
    }

    fn run_again(&self, _pr: &PrId, _jobs: &[JobId]) -> Result<(), Lack> {
        Err(Lack::NoProgram)
    }

    fn delete_branch(&self, _repo: &Repo, _branch: &str, _seen: &str) -> Result<(), Lack> {
        Err(Lack::NoProgram)
    }

    fn issues(&self, _repo: &Repo, _sought: &Sought) -> Result<Vec<Issue>, Lack> {
        Err(Lack::NoProgram)
    }

    fn issue(&self, _repo: &Repo, _number: u64) -> Result<(Issue, Body), Lack> {
        Err(Lack::NoProgram)
    }

    fn close_issue(&self, _repo: &Repo, _number: u64) -> Result<(), Lack> {
        Err(Lack::NoProgram)
    }

    fn comment(&self, _repo: &Repo, _issue: u64, _text: &str) -> Result<(), Lack> {
        Err(Lack::NoProgram)
    }
}

fn keeper(door: Arc<dyn Door>) -> (Keeper, Receiver<News>) {
    let (hears, news) = channel();
    let keeper = Keeper::start(Arc::new(Stands { door }), move |news| {
        hears.send(news).ok();
    });
    (keeper.unwrap(), news)
}

#[test]
fn a_session_that_is_shown_gets_its_pr_without_being_asked() {
    let door = Arc::new(Asked::default());
    let (keeper, news) = keeper(Arc::clone(&door) as Arc<dyn Door>);
    let session = SessionId::new();
    keeper.window(true);
    keeper.looks_at(session, Some(place("feature/splits")));
    keeper.shows(Some(session));
    let found = news.recv_timeout(LONG).unwrap();
    assert_eq!(found.session, session);
    assert_eq!(found.followed.unwrap().number, Some(42));
    let read = news.recv_timeout(LONG).unwrap().followed.unwrap();
    assert_eq!(read.seen.unwrap().title, "Uneven splits");
    assert_eq!(*door.finds.lock().unwrap(), [true]);
    keeper.looks_at(session, None);
    assert_eq!(news.recv_timeout(LONG).unwrap().followed, None);
}

#[test]
fn a_server_without_its_program_says_so_and_keeps_the_number() {
    let (keeper, news) = keeper(Arc::new(Asked::default()));
    let session = SessionId::new();
    let mut there = place("feature/splits");
    there.repo = Repo::at("git@gitlab.com:harbor/app.git").unwrap();
    let id = there.repo.pr(7);
    keeper.looks_at(session, Some(there));
    keeper.numbered(session, id);
    let first = news.recv_timeout(LONG).unwrap().followed.unwrap();
    assert_eq!((first.number, first.lack), (Some(7), None));
    let second = news.recv_timeout(LONG).unwrap().followed.unwrap();
    assert_eq!(
        (second.number, second.lack),
        (Some(7), Some(Lack::NoProgram))
    );
}

#[test]
fn the_keeper_and_gh_work_together() {
    let folder = tempfile::tempdir().unwrap();
    let room = Pretend::within(folder.path());
    let tool = told(&room, &crate::said::pr(serde_json::json!({})));
    let hub: Hub = crate::said::hub(tool.on(&["pr", "list"], Says::printed("[]")));
    let (keeper, news) = keeper(Arc::new(hub));
    let session = SessionId::new();
    keeper.looks_at(session, Some(place("feature/uneven-splits")));
    keeper.numbered(session, pr_42());
    news.recv_timeout(LONG).unwrap();
    let read = news.recv_timeout(LONG).unwrap().followed.unwrap();
    assert_eq!(read.id(), Some(pr_42()));
    assert_eq!((read.repo, read.lack), (harbor(), None));
    assert_eq!(read.seen.unwrap().files, 8);
    drop(keeper);
}
