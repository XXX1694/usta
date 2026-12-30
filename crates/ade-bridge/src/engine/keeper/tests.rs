use std::fs::{self, File};
use std::path::Path;
use std::process::Command;

use ade_core::{BusEvent, BusQueue, Checkpoint, TaskSession};
use ade_project::Approvals;
use serde_json::Value;
use tokio::sync::mpsc::unbounded_channel;
use tokio::sync::oneshot;

use super::*;
use crate::engine::neighbours::Seen;

const FILE: &str = "cart.rs";
const WAS_HERE: &str = "the neighbour was here\n";
const LOCK_OF_THE_POINTS: &str = ".git/usta/checkpoints.lock";
const A_TASK_ENDED: &str = "<task-notification>\n<task-id>b1</task-id>\n\
    <status>completed</status>\n<summary>The build ended</summary>\n</task-notification>";

struct Folder {
    repository: tempfile::TempDir,
    bus: EventBus,
    checks: Checks,
    neighbours: Neighbours,
    news: BusQueue,
}

impl Folder {
    fn with_a_file() -> Self {
        ade_git::isolate();
        let repository = tempfile::tempdir().unwrap();
        fs::write(repository.path().join(FILE), "one\n").unwrap();
        for arguments in [
            vec!["init", "--quiet"],
            vec!["add", "--all"],
            vec!["commit", "--quiet", "--message=start"],
        ] {
            let done = Command::new("git")
                .args(["-c", "user.name=T", "-c", "user.email=t@example.invalid"])
                .args(arguments)
                .current_dir(repository.path())
                .status();
            assert!(done.unwrap().success());
        }
        let bus = EventBus::new(64);
        let (own, _) = unbounded_channel();
        Self {
            repository,
            news: bus.queue(|event| matches!(event, BusEvent::Checkpoint(..))),
            checks: Checks::of(Approvals::at(Path::new("/nowhere")), "/bin/sh", own),
            neighbours: Neighbours::default(),
            bus,
        }
    }

    fn path(&self) -> &Path {
        self.repository.path()
    }

    fn session(&self, title: &str) -> Live {
        let session = TaskSession::new(title, "", self.path());
        let (id, folder) = (session.id, self.path().to_path_buf());
        self.neighbours.moves_in(id, folder, Arc::<Seen>::default());
        Live::new(session)
    }

    fn point_of(&self, live: &Live) -> Checkpoint {
        let kept = Checkpoints::of(self.path(), &live.session.id.to_string()).unwrap();
        let point = kept.take("Go").unwrap();
        fs::write(self.path().join(FILE), "changed since\n").unwrap();
        point
    }

    fn is_held_by_another_program(&self) -> File {
        let held = File::create(self.path().join(LOCK_OF_THE_POINTS)).unwrap();
        held.lock().unwrap();
        held
    }

    fn goes_back(&self, live: &mut Live, to: &Checkpoint) -> WayBack {
        let wanted = GoBack {
            session_id: live.session.id,
            checkpoint: to.id.clone(),
            seen: None,
            leave: Vec::new(),
        };
        live.go_back(&wanted, self.neighbours.clone(), &self.checks, &self.bus);
        live.hands.ways_back.last().unwrap().clone()
    }

    fn asks(&self, live: &mut Live) -> oneshot::Receiver<Option<Value>> {
        self.is_woken_by(live, "Go on")
    }

    fn is_woken_by(&self, live: &mut Live, prompt: &str) -> oneshot::Receiver<Option<Value>> {
        let (answer, answered) = oneshot::channel();
        live.keep_files(prompt, answer, &self.neighbours, &self.checks, &self.bus);
        answered
    }

    async fn news_of(&mut self, live: &Live) -> CheckpointNews {
        loop {
            match self.news.recv().await {
                Some(BusEvent::Checkpoint(session, news)) if session == live.session.id => {
                    match &*news {
                        CheckpointNews::Taken(_) | CheckpointNews::NotTaken { .. } => {}
                        news => return news.clone(),
                    }
                }
                Some(_) => {}
                None => panic!("the bus is gone"),
            }
        }
    }

    fn text(&self) -> String {
        fs::read_to_string(self.path().join(FILE)).unwrap()
    }

    async fn writes_if_it_may(&self, live: &Live, text: &str) -> bool {
        let may = a_call_begins(&self.neighbours, live.session.id).await;
        if may.is_ok() {
            fs::write(self.path().join(FILE), text).unwrap();
        }
        may.is_ok()
    }
}

async fn told(mut answered: oneshot::Receiver<Option<Value>>) -> String {
    loop {
        tokio::select! {
            biased;
            told = &mut answered => return told.unwrap().map(|told| told.to_string()).unwrap_or_default(),
            () = tokio::time::advance(LAST_MOMENT) => {}
        }
    }
}

#[tokio::test(start_paused = true)]
async fn a_neighbour_that_asks_while_the_folder_goes_back_is_told_to_change_nothing() {
    let mut folder = Folder::with_a_file();
    let (mut goes_back, mut neighbour) = (folder.session("One"), folder.session("Two"));
    let point = folder.point_of(&goes_back);
    let held = folder.is_held_by_another_program();
    let way = folder.goes_back(&mut goes_back, &point);
    way.goes().await;

    let heard = told(folder.asks(&mut neighbour)).await;
    assert!(heard.contains("Change no file now"), "it was told: {heard}");

    drop(held);
    let news = folder.news_of(&goes_back).await;
    assert!(matches!(news, CheckpointNews::WentBack(_)), "{news:?}");
    assert_eq!(folder.text(), "one\n");
}

#[tokio::test(start_paused = true)]
async fn a_going_back_that_has_not_begun_gives_way_to_a_neighbour_that_asks() {
    let mut folder = Folder::with_a_file();
    let (mut goes_back, mut neighbour) = (folder.session("One"), folder.session("Two"));
    let point = folder.point_of(&goes_back);
    let held = folder.is_held_by_another_program();
    drop(folder.asks(&mut goes_back));
    let way = folder.goes_back(&mut goes_back, &point);

    let heard = told(folder.asks(&mut neighbour)).await;
    assert_eq!(heard, "", "nothing goes back any more");
    fs::write(folder.path().join(FILE), "the neighbour was here\n").unwrap();

    drop(held);
    let news = folder.news_of(&goes_back).await;
    let CheckpointNews::Refused { reason } = news else {
        panic!("it went back over the neighbour: {news:?}");
    };
    assert!(reason.contains("Another session"), "{reason}");
    assert!(!way.is_open());
    assert_eq!(folder.text(), "the neighbour was here\n");
}

#[tokio::test(start_paused = true)]
async fn a_neighbour_woken_by_a_task_that_ended_is_told_as_one_that_was_asked() {
    assert!(reports_in(A_TASK_ENDED).is_some());
    let mut folder = Folder::with_a_file();
    let (mut goes_back, mut neighbour) = (folder.session("One"), folder.session("Two"));
    let point = folder.point_of(&goes_back);
    let held = folder.is_held_by_another_program();
    let way = folder.goes_back(&mut goes_back, &point);
    way.goes().await;

    let heard = told(folder.is_woken_by(&mut neighbour, A_TASK_ENDED)).await;
    assert!(heard.contains("Change no file now"), "it was told: {heard}");

    drop(held);
    let news = folder.news_of(&goes_back).await;
    assert!(matches!(news, CheckpointNews::WentBack(_)), "{news:?}");
}

#[tokio::test(start_paused = true)]
async fn a_going_back_that_has_not_begun_gives_way_to_a_neighbour_a_task_wakes() {
    let mut folder = Folder::with_a_file();
    let (mut goes_back, mut neighbour) = (folder.session("One"), folder.session("Two"));
    let point = folder.point_of(&goes_back);
    let held = folder.is_held_by_another_program();
    drop(folder.asks(&mut goes_back));
    folder.goes_back(&mut goes_back, &point);

    let heard = told(folder.is_woken_by(&mut neighbour, A_TASK_ENDED)).await;
    assert_eq!(heard, "", "nothing goes back any more");
    fs::write(folder.path().join(FILE), "the neighbour was here\n").unwrap();

    drop(held);
    let news = folder.news_of(&goes_back).await;
    let CheckpointNews::Refused { reason } = news else {
        panic!("it went back over the neighbour: {news:?}");
    };
    assert!(reason.contains("Another session"), "{reason}");
    assert_eq!(folder.text(), "the neighbour was here\n");
}

#[tokio::test(start_paused = true)]
async fn a_session_a_task_wakes_while_its_own_files_go_back_is_told_too() {
    let folder = Folder::with_a_file();
    let mut session = folder.session("One");
    let point = folder.point_of(&session);
    let held = folder.is_held_by_another_program();
    let way = folder.goes_back(&mut session, &point);
    way.goes().await;

    let heard = told(folder.is_woken_by(&mut session, A_TASK_ENDED)).await;
    assert!(heard.contains("Change no file now"), "it was told: {heard}");
    drop(held);
}

#[tokio::test(start_paused = true)]
async fn a_going_back_in_another_folder_holds_nobody_up() {
    let (folder, mut elsewhere) = (Folder::with_a_file(), Folder::with_a_file());
    elsewhere.neighbours = folder.neighbours.clone();
    let (mut goes_back, mut far) = (folder.session("One"), elsewhere.session("Far"));
    let point = folder.point_of(&goes_back);
    let held = folder.is_held_by_another_program();
    let way = folder.goes_back(&mut goes_back, &point);
    way.goes().await;

    let heard = told(elsewhere.asks(&mut far)).await;
    assert_eq!(heard, "");
    assert!(elsewhere.writes_if_it_may(&far, "far away\n").await);
    assert!(way.is_open(), "it still goes back");
    drop(held);
}

#[tokio::test(start_paused = true)]
async fn what_a_neighbour_writes_against_the_warning_waits_until_the_files_are_back() {
    let mut folder = Folder::with_a_file();
    let (mut goes_back, mut neighbour) = (folder.session("One"), folder.session("Two"));
    let point = folder.point_of(&goes_back);
    let held = folder.is_held_by_another_program();
    let way = folder.goes_back(&mut goes_back, &point);
    way.goes().await;
    let heard = told(folder.asks(&mut neighbour)).await;
    assert!(heard.contains("Change no file now"), "it was told: {heard}");

    let wrote = folder.writes_if_it_may(&neighbour, WAS_HERE).await;

    drop(held);
    let news = folder.news_of(&goes_back).await;
    assert!(matches!(news, CheckpointNews::WentBack(_)), "{news:?}");
    let left = folder.text();
    assert!(!wrote, "what the neighbour wrote is gone: {left:?} is left");
    assert_eq!(left, "one\n");
    assert!(folder.writes_if_it_may(&neighbour, WAS_HERE).await);
}

#[tokio::test(start_paused = true)]
async fn a_session_that_writes_while_its_own_files_go_back_waits_too() {
    let mut folder = Folder::with_a_file();
    let mut session = folder.session("One");
    let point = folder.point_of(&session);
    let held = folder.is_held_by_another_program();
    let way = folder.goes_back(&mut session, &point);
    way.goes().await;

    let wrote = folder.writes_if_it_may(&session, WAS_HERE).await;

    drop(held);
    let news = folder.news_of(&session).await;
    assert!(matches!(news, CheckpointNews::WentBack(_)), "{news:?}");
    assert!(!wrote, "what it wrote is gone: {:?} is left", folder.text());
    assert!(folder.writes_if_it_may(&session, WAS_HERE).await);
}

#[tokio::test(start_paused = true)]
async fn a_call_made_before_the_files_go_back_keeps_them_where_they_are() {
    let mut folder = Folder::with_a_file();
    let (mut goes_back, neighbour) = (folder.session("One"), folder.session("Two"));
    let point = folder.point_of(&goes_back);
    let held = folder.is_held_by_another_program();
    drop(folder.asks(&mut goes_back));
    let way = folder.goes_back(&mut goes_back, &point);

    assert!(folder.writes_if_it_may(&neighbour, WAS_HERE).await);

    drop(held);
    let news = folder.news_of(&goes_back).await;
    let CheckpointNews::Refused { reason } = news else {
        panic!("it went back over the neighbour: {news:?}");
    };
    assert!(reason.contains("Another session"), "{reason}");
    assert!(!way.is_open());
    assert_eq!(folder.text(), WAS_HERE);
}

#[tokio::test(start_paused = true)]
async fn nothing_goes_back_under_a_call_that_was_let_through() {
    let mut folder = Folder::with_a_file();
    let (mut goes_back, neighbour) = (folder.session("One"), folder.session("Two"));
    let point = folder.point_of(&goes_back);
    let calling = a_call_begins(&folder.neighbours, neighbour.session.id).await;
    let calling = calling.unwrap().expect("the neighbour is known");

    folder.goes_back(&mut goes_back, &point);
    let news = folder.news_of(&goes_back).await;
    let CheckpointNews::Refused { reason } = news else {
        panic!("it went back under a call: {news:?}");
    };
    assert!(reason.contains("Another session"), "{reason}");
    assert_eq!(folder.text(), "changed since\n");

    drop(calling);
    folder.goes_back(&mut goes_back, &point);
    let news = folder.news_of(&goes_back).await;
    assert!(matches!(news, CheckpointNews::WentBack(_)), "{news:?}");
}

#[tokio::test(start_paused = true)]
async fn a_going_back_whose_task_fell_lets_the_folder_go() {
    let folder = Folder::with_a_file();
    let (mut goes_back, neighbour) = (folder.session("One"), folder.session("Two"));
    let point = folder.point_of(&goes_back);
    let _falls = folder.bus.listen(|event| {
        let is_back = matches!(event, BusEvent::Trace(row)
            if matches!(row.payload, TracePayload::WentBack { .. }));
        assert!(!is_back, "a test drops the task that brings the files back");
    });

    let way = folder.goes_back(&mut goes_back, &point);
    let fell = goes_back.hands.last.take().unwrap().await;

    assert!(fell.is_err_and(|fell| fell.is_panic()), "it did not fall");
    assert_eq!(folder.text(), "one\n");
    assert!(!way.is_open(), "a way back that fell still counts as going");
    assert!(folder.writes_if_it_may(&neighbour, WAS_HERE).await);
}
