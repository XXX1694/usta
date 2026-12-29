use std::fs::{self, File};
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use ade_core::{BusEvent, Checkpoint, CheckpointNews, GoBack, TaskSession};
use serde_json::{Value, json};

use super::FILES_GO_BACK;
use crate::support::line::Line;
use crate::support::{PATIENCE, Rig, rig};

const FILE: &str = "cart.rs";
const WAS_HERE: &str = "the neighbour was here\n";
const LOCK_OF_THE_POINTS: &str = ".git/usta/checkpoints.lock";

fn repository() -> tempfile::TempDir {
    ade_git::isolate();
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join(FILE), "one\n").unwrap();
    for arguments in [
        vec!["init", "--quiet"],
        vec!["add", "--all"],
        vec!["commit", "--quiet", "--message=start"],
    ] {
        let done = Command::new("git")
            .args(["-c", "user.name=T", "-c", "user.email=t@example.invalid"])
            .args(arguments)
            .current_dir(folder.path())
            .status();
        assert!(done.unwrap().success());
    }
    folder
}

struct Beside {
    rig: Rig,
    repository: tempfile::TempDir,
    line: Line,
    neighbour: Line,
}

fn prompt() -> Value {
    json!({ "prompt": "Go" })
}

fn writes() -> Value {
    json!({
        "tool_name": "Write",
        "tool_use_id": "toolu_w",
        "tool_input": { "file_path": FILE, "content": WAS_HERE },
    })
}

fn writes_as_another_make() -> Value {
    json!({
        "tool_name": "write_file",
        "tool_input": { "file_path": FILE, "content": WAS_HERE },
    })
}

async fn news(rig: &mut Rig) -> CheckpointNews {
    rig.until("news of a checkpoint", |event| match event {
        BusEvent::Checkpoint(_, news) => Some(CheckpointNews::clone(news)),
        _ => None,
    })
    .await
}

impl Beside {
    async fn in_one_folder() -> Self {
        let (repository, mut rig) = (repository(), rig().await);
        let mut mine = rig.session.clone();
        mine.project_root = repository.path().to_path_buf();
        mine.touch();
        mine.updated_at += Duration::from_millis(5);
        rig.bus.publish_session(mine);
        let other = TaskSession::new("Neighbour", "", repository.path());
        rig.bus.publish_session(other.clone());
        rig.quiet().await;
        Self {
            line: Line::to(&rig.bridge, rig.session.id),
            neighbour: Line::to(&rig.bridge, other.id),
            rig,
            repository,
        }
    }

    fn path(&self) -> &Path {
        self.repository.path()
    }

    async fn point(&mut self) -> Checkpoint {
        self.line.send("ask", "UserPromptSubmit", prompt()).await;
        let CheckpointNews::Taken(point) = news(&mut self.rig).await else {
            panic!("no point to go back to");
        };
        fs::write(self.path().join(FILE), "changed since\n").unwrap();
        point
    }

    fn is_held_by_another_program(&self) -> File {
        let held = File::create(self.path().join(LOCK_OF_THE_POINTS)).unwrap();
        held.lock().unwrap();
        held
    }

    fn goes_back(&self, to: &Checkpoint) {
        self.rig.bus.go_back(GoBack {
            session_id: self.rig.session.id,
            checkpoint: to.id.clone(),
            seen: None,
            leave: Vec::new(),
        });
    }

    async fn stands_on_its_way_back(&self) {
        let neighbours = self.rig.bridge.neighbours.clone();
        let stands = neighbours.stands_on_its_way_back(self.rig.session.id);
        let stood = tokio::time::timeout(PATIENCE, stands).await;
        assert!(stood.is_ok(), "the files never began to go back");
    }

    async fn neighbour_writes_if_it_may(&self) -> bool {
        let (_, answer) = self.neighbour.guarded(writes()).await;
        self.neighbour_writes_if(answer)
    }

    async fn neighbour_of_another_make_writes_if_it_may(&self) -> bool {
        let call = writes_as_another_make();
        let answer = self.neighbour.send("ask", "BeforeTool", call).await;
        self.neighbour_writes_if(answer)
    }

    fn neighbour_writes_if(&self, (status, said): (u16, String)) -> bool {
        match status {
            204 => fs::write(self.path().join(FILE), WAS_HERE).unwrap(),
            200 => assert!(said.contains(FILES_GO_BACK), "it was told: {said}"),
            status => panic!("{status}: {said}"),
        }
        status == 204
    }

    async fn went_back_or_not(&mut self) -> Result<(), String> {
        loop {
            match news(&mut self.rig).await {
                CheckpointNews::Refused { reason } => return Err(reason),
                CheckpointNews::WentBack(_) => return Ok(()),
                _ => {}
            }
        }
    }

    fn text(&self) -> String {
        fs::read_to_string(self.path().join(FILE)).unwrap()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_neighbour_between_its_two_hooks_writes_only_after_the_files_are_back() {
    let mut beside = Beside::in_one_folder().await;
    let point = beside.point().await;
    let (_, heard) = beside
        .neighbour
        .send("ask", "UserPromptSubmit", prompt())
        .await;
    assert_eq!(heard, "", "nothing goes back yet");
    let held = beside.is_held_by_another_program();
    beside.goes_back(&point);
    beside.stands_on_its_way_back().await;
    beside.neighbour.tell("UserPromptSubmit", prompt()).await;

    let wrote = beside.neighbour_writes_if_it_may().await;
    let of_another_make = json!({ "tool_name": "write_file", "tool_input": { "file_path": FILE } });
    let (_, said) = beside
        .neighbour
        .send("ask", "BeforeTool", of_another_make)
        .await;

    drop(held);
    assert_eq!(beside.went_back_or_not().await, Ok(()));
    let left = beside.text();
    assert!(!wrote, "what the neighbour wrote is gone: {left:?} is left");
    assert_eq!(left, "one\n");
    assert!(
        said.contains(FILES_GO_BACK),
        "an agent of another make: {said}"
    );
    assert!(beside.neighbour_writes_if_it_may().await, "it is over");
    assert_eq!(beside.text(), WAS_HERE);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_call_that_was_let_through_keeps_the_files_from_going_back_under_it() {
    let mut beside = Beside::in_one_folder().await;
    let point = beside.point().await;

    assert!(beside.neighbour_writes_if_it_may().await);
    beside.goes_back(&point);

    let refused = beside.went_back_or_not().await;
    let reason = refused.expect_err("the files went back under a call that runs");
    assert!(reason.contains("Another session"), "{reason}");
    assert_eq!(beside.text(), WAS_HERE);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_call_that_was_let_through_is_work_before_the_engine_hears_of_it() {
    let (repository, mut rig) = (repository(), rig().await);
    let other = TaskSession::new("Neighbour", "", repository.path());
    rig.bus.publish_session(other.clone());
    rig.quiet().await;
    let neighbour = Line::to(&rig.bridge, other.id);
    let hangs = crate::server::Incoming::Hang(None);
    assert!(rig.bridge.engine.send(hangs).is_ok());

    let (_, (status, said)) = neighbour.guarded(writes()).await;

    assert_eq!(status, 204, "{said}");
    assert!(
        rig.bridge.neighbours.is_at_work(other.id),
        "the call was let through and nobody counts the session as at work"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_yes_of_the_person_lets_no_agent_of_another_make_write_while_the_files_go_back() {
    let mut beside = Beside::in_one_folder().await;
    let point = beside.point().await;
    let allowed = beside.rig.bridge.speaker(beside.neighbour.session);
    allowed.gives(FILE.to_owned());
    let held = beside.is_held_by_another_program();
    beside.goes_back(&point);
    beside.stands_on_its_way_back().await;

    let wrote = beside.neighbour_of_another_make_writes_if_it_may().await;

    drop(held);
    assert_eq!(beside.went_back_or_not().await, Ok(()));
    let left = beside.text();
    assert!(!wrote, "what the person allowed is gone: {left:?} is left");
    assert_eq!(left, "one\n");
    assert!(
        beside.neighbour_of_another_make_writes_if_it_may().await,
        "it is over and the yes still holds"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_call_of_another_make_that_was_let_through_is_work_until_its_agent_is_heard_again() {
    let mut beside = Beside::in_one_folder().await;
    let point = beside.point().await;

    assert!(beside.neighbour_of_another_make_writes_if_it_may().await);
    beside.goes_back(&point);

    let refused = beside.went_back_or_not().await;
    let reason = refused.expect_err("the files went back under a call that runs");
    assert!(reason.contains("Another session"), "{reason}");
    assert_eq!(beside.text(), WAS_HERE);

    let done = json!({ "tool_name": "Write", "tool_input": { "file_path": FILE } });
    beside.neighbour.tell("PostToolUse", done).await;
    assert!(beside.neighbour.is_alive().await, "its room is gone");
    beside.goes_back(&point);
    assert_eq!(beside.went_back_or_not().await, Ok(()), "the call is over");
}
