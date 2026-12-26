use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use ade_core::{
    AfterRule, QueueDo, QueueDraft, QueueReason, QueueStep, QueueTaskId, QueuedTask, SessionId,
    Store, TaskAfter, TaskCheck, TaskPlace, TaskSession, time,
};
use ade_host::wire::ToHost;
use chrono::TimeDelta;

use crate::own_process::ran_in_its_own_process;
use crate::window::PATIENCE;
use crate::yard::{Yard, git};

const A_FEW_ROUNDS: Duration = Duration::from_secs(5);

fn beside(owner: QueueTaskId, draft: QueueDraft) -> QueueDraft {
    QueueDraft {
        place: TaskPlace::SameCopy(owner),
        after: TaskAfter::Task(owner, AfterRule::Good),
        ..draft
    }
}

fn session_of(yard: &Yard, task: &QueuedTask) -> TaskSession {
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let session = store.session(task.session_id.unwrap()).unwrap();
    session.unwrap()
}

fn copy_of(yard: &Yard, task: &QueuedTask) -> PathBuf {
    session_of(yard, task).project_root
}

async fn is_left(yard: &mut Yard, session: SessionId, who: &str) {
    let begun = Instant::now();
    while yard.terminal_of(session).await.is_some() {
        assert!(begun.elapsed() < PATIENCE, "{who} stays");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_next_task_goes_on_in_the_copy_with_what_was_done_there() {
    let mut yard = Yard::opens().await;
    let first = yard.adds(yard.draft("one holds")).await;
    let second = yard.adds(beside(first, yard.draft("two"))).await;
    let third = yard.adds(beside(second, yard.draft("three"))).await;
    yard.is_in(first, QueueStep::Working).await;
    fs::write(yard.at("let-go"), "").unwrap();
    let mut folders = Vec::new();
    for id in [first, second, third] {
        let done = yard.is_in(id, QueueStep::Done).await;
        folders.push(copy_of(&yard, &done));
    }
    folders.dedup();
    let [copy] = &folders[..] else {
        panic!("one copy for all of them: {folders:?}");
    };
    let result = fs::read_to_string(copy.join("result.txt")).unwrap();
    assert_eq!(result, "one holds\ntwo\nthree\n");
    let left = git(copy, &["status", "--porcelain"]);
    assert!(left.contains("result.txt"), "nobody committed it: {left}");
    let started = yard.read("started");
    assert_eq!(started.lines().count(), 3, "each has an agent of its own");
}

#[tokio::test(flavor = "multi_thread")]
async fn nobody_comes_into_a_copy_where_the_person_goes_on() {
    let mut yard = Yard::opens().await;
    let first = yard.adds(yard.draft("one")).await;
    let done = yard.is_in(first, QueueStep::Done).await;
    let agent = yard.terminal_of(done.session_id.unwrap()).await.unwrap();
    let words = b"it broods\r".to_vec();
    yard.window.says(ToHost::Input(agent, words)).await;
    while !yard.read("heard").contains("it broods") {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    tokio::time::sleep(Duration::from_secs(1)).await;
    let second = yard.adds(beside(first, yard.draft("two"))).await;
    let waits =
        |task: &QueuedTask| task.id == second && task.reason == Some(QueueReason::FolderBusy);
    yard.until("the second to wait for the person", waits).await;
    tokio::time::sleep(A_FEW_ROUNDS).await;
    assert_eq!(yard.read("started").lines().count(), 1, "two in one copy");
    fs::write(yard.at("let-go"), "").unwrap();
    let done = yard.is_in(second, QueueStep::Done).await;
    let result = fs::read_to_string(copy_of(&yard, &done).join("result.txt")).unwrap();
    assert_eq!(result, "one\nit broods\ntwo\n");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_agent_the_person_opened_leaves_the_copy_when_the_next_task_comes() {
    if ran_in_its_own_process() {
        return;
    }
    let mut yard = Yard::opens().await;
    let first = yard.adds(yard.draft("one")).await;
    let done = yard.is_in(first, QueueStep::Done).await;
    let session = session_of(&yard, &done);
    time::goes_ahead_for_all(TimeDelta::minutes(5));
    is_left(&mut yard, session.id, "the agent of the queue").await;
    yard.opens_the_chat_of(&session).await;
    let second = yard.adds(beside(first, yard.draft("two"))).await;
    yard.is_in(second, QueueStep::Done).await;
    is_left(&mut yard, session.id, "the agent of the window").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_task_done_once_more_finds_its_copy_again() {
    let mut yard = Yard::opens().await;
    let first = yard.adds(yard.draft("one")).await;
    let checked = QueueDraft {
        check: TaskCheck::Own("test -e allowed".to_owned()),
        ..beside(first, yard.draft("two"))
    };
    let second = yard.adds(checked).await;
    let failed = yard.is_in(second, QueueStep::Failed).await;
    assert!(matches!(failed.reason, Some(QueueReason::Checks(_))));
    let copy = copy_of(&yard, &failed);
    fs::write(copy.join("allowed"), "").unwrap();
    yard.asks(QueueDo::Again(second)).await;
    let is_again =
        |task: &QueuedTask| task.again_of == Some(second) && task.step == QueueStep::Done;
    let again = yard.until("it to be done once more", is_again).await;
    assert_eq!(copy_of(&yard, &again), copy);
    let result = fs::read_to_string(copy.join("result.txt")).unwrap();
    assert_eq!(result, "one\ntwo\ntwo\n");
}
