use std::sync::Arc;
use std::time::Duration;

use ade_core::{BusEvent, CheckpointNews, GoBack, Store, TaskSession, TraceKind, spawn_recorder};
use serde_json::{Value, json};

use crate::checkpoints::repository;
use crate::support::line::Line;
use crate::support::slow_disk::SlowDisk;
use crate::support::{PATIENCE, Rig, rig};

const WORDS: usize = 600;
const LOCK_OF_THE_POINTS: &str = ".git/usta/checkpoints.lock";
const A_TASK_ENDED: &str = "<task-notification>\n<task-id>b1</task-id>\n\
    <status>completed</status>\n<summary>The build ended</summary>\n</task-notification>";

async fn says(line: &Line, number: usize) {
    let words = json!({
        "message_id": format!("m{number}"), "index": 0, "final": true,
        "delta": format!("word {number}"),
    });
    line.tell("MessageDisplay", words).await;
}

async fn begins(line: &Line, disk: &SlowDisk) {
    let starts = json!({ "source": "startup", "transcript_path": disk.transcript });
    line.tell("SessionStart", starts).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn what_usta_accepted_is_worked_through_and_written_before_it_ends() {
    let rig = rig().await;
    let store = Arc::new(Store::open(&rig.home.path().join("usta.db")).unwrap());
    let recorder = spawn_recorder(Arc::clone(&store), rig.bus.record());
    let line = Line::to(&rig.bridge, rig.session.id);
    for number in 0..WORDS {
        says(&line, number).await;
    }
    tokio::time::timeout(PATIENCE, rig.bridge.ending().settles())
        .await
        .unwrap();
    drop(rig.bridge);
    assert!(recorder.flush().await);
    let rows = store.trace_events(rig.session.id).unwrap();
    let said = rows.iter().filter(|row| row.kind == TraceKind::Message);
    assert_eq!(said.count(), WORDS);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_session_that_is_stuck_does_not_settle_and_says_so_by_silence() {
    let folder = tempfile::tempdir().unwrap();
    let disk = SlowDisk::at(folder.path());
    let rig = rig().await;
    let line = Line::to(&rig.bridge, rig.session.id);
    begins(&line, &disk).await;
    let call = json!({ "tool_name": "Bash", "tool_input": { "command": "ls" } });
    line.tell("PreToolUse", call).await;
    says(&line, 0).await;
    let settled =
        tokio::time::timeout(Duration::from_millis(500), rig.bridge.ending().settles()).await;
    assert!(settled.is_err());
    disk.answers_again();
    tokio::time::timeout(PATIENCE, rig.bridge.ending().settles())
        .await
        .unwrap();
}

async fn news(rig: &mut Rig) -> CheckpointNews {
    rig.until("news of a checkpoint", |event| match event {
        BusEvent::Checkpoint(_, news) => Some(CheckpointNews::clone(news)),
        _ => None,
    })
    .await
}

fn stop() -> Value {
    json!({ "stop_hook_active": false, "last_assistant_message": "Done." })
}

#[tokio::test(flavor = "multi_thread")]
async fn a_neighbour_that_began_while_going_back_waited_keeps_its_work() {
    let (repo, folder) = (repository(), tempfile::tempdir().unwrap());
    let disk = SlowDisk::at(folder.path());
    let mut rig = rig().await;
    let mut mine = rig.session.clone();
    mine.project_root = repo.path().to_path_buf();
    mine.touch();
    mine.updated_at += Duration::from_millis(5);
    rig.bus.publish_session(mine);
    let other = TaskSession::new("Neighbour", "", repo.path());
    rig.bus.publish_session(other.clone());
    let (line, neighbour) = (
        Line::to(&rig.bridge, rig.session.id),
        Line::to(&rig.bridge, other.id),
    );
    line.send("ask", "UserPromptSubmit", json!({ "prompt": "Go" }))
        .await;
    let CheckpointNews::Taken(point) = news(&mut rig).await else {
        panic!("no point to go back to");
    };
    let file = repo.path().join("cart.rs");
    std::fs::write(&file, "mine\n").unwrap();
    begins(&line, &disk).await;
    line.tell("Stop", stop()).await;
    assert!(neighbour.is_alive().await, "the stop is handed out by now");

    rig.bus.go_back(GoBack {
        session_id: rig.session.id,
        checkpoint: point.id,
        seen: None,
        leave: Vec::new(),
    });
    neighbour
        .send("ask", "UserPromptSubmit", json!({ "prompt": "Go" }))
        .await;
    neighbour
        .tell("UserPromptSubmit", json!({ "prompt": "Go" }))
        .await;
    std::fs::write(&file, "the neighbour was here\n").unwrap();
    rig.quiet().await;
    disk.answers_again();

    let refused = loop {
        match news(&mut rig).await {
            CheckpointNews::Refused { reason } => break reason,
            CheckpointNews::WentBack(went) => panic!("went back: {went:?}"),
            _ => {}
        }
    };
    assert!(refused.contains("Another session"), "{refused}");
    let left = std::fs::read_to_string(&file).unwrap();
    assert_eq!(left, "the neighbour was here\n");
}

async fn is_told_so_or_nothing_goes_back(wakes_the_neighbour: &str) {
    let repo = repository();
    let mut rig = rig().await;
    let mut mine = rig.session.clone();
    mine.project_root = repo.path().to_path_buf();
    mine.touch();
    mine.updated_at += Duration::from_millis(5);
    rig.bus.publish_session(mine);
    let other = TaskSession::new("Neighbour", "", repo.path());
    rig.bus.publish_session(other.clone());
    let (line, neighbour) = (
        Line::to(&rig.bridge, rig.session.id),
        Line::to(&rig.bridge, other.id),
    );
    line.send("ask", "UserPromptSubmit", json!({ "prompt": "Go" }))
        .await;
    let CheckpointNews::Taken(point) = news(&mut rig).await else {
        panic!("no point to go back to");
    };
    std::fs::write(repo.path().join("cart.rs"), "mine\n").unwrap();
    let held = std::fs::File::create(repo.path().join(LOCK_OF_THE_POINTS)).unwrap();
    held.lock().unwrap();

    rig.bus.go_back(GoBack {
        session_id: rig.session.id,
        checkpoint: point.id,
        seen: None,
        leave: Vec::new(),
    });
    let asked = json!({ "prompt": wakes_the_neighbour });
    let (_, heard) = neighbour.send("ask", "UserPromptSubmit", asked).await;
    drop(held);

    let went_back = loop {
        match news(&mut rig).await {
            CheckpointNews::Refused { reason } => break Err(reason),
            CheckpointNews::WentBack(_) => break Ok(()),
            _ => {}
        }
    };
    match went_back {
        Ok(()) => assert!(heard.contains("Change no file now"), "it heard: {heard}"),
        Err(reason) => assert!(reason.contains("Another session"), "{reason}"),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_neighbour_that_asks_while_the_folder_goes_back_is_told_so_or_nothing_goes_back() {
    is_told_so_or_nothing_goes_back("Go").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_neighbour_a_task_wakes_while_the_folder_goes_back_is_told_so_or_nothing_goes_back() {
    is_told_so_or_nothing_goes_back(A_TASK_ENDED).await;
}
