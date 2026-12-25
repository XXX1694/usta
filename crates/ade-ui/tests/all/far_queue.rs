use std::fs;
use std::thread::sleep;
use std::time::Duration;

use ade_core::{Outcome, QueueStep, QueuedTask};

use crate::far_kill::{House, KILLED_AT, Usta, until};

const TEXT: &str = "Count the ships";

fn sees(window: &Usta, id: &str) -> bool {
    let found = window.tries(&format!("find id:{id}"));
    found.is_some_and(|found| found["elements"].get(0).is_some())
}

fn only_task(house: &House) -> Option<QueuedTask> {
    let mut tasks = house.store().queue().unwrap();
    assert!(tasks.len() < 2, "{tasks:?}");
    tasks.pop()
}

#[test]
#[ignore = "sharp: wants the Mac for itself, scripts/check.sh runs it last"]
fn sharp_a_task_put_ahead_outlives_a_killed_window_and_waits_in_the_morning() {
    let house = House::stands();
    let evening = house.opens();
    until("the form of a task", || {
        if sees(&evening, "new-task-text") {
            return Some(());
        }
        evening.tries("key cmd-shift-n");
        sleep(Duration::from_secs(1));
        None
    });
    evening.does(&format!("type {TEXT}"));
    evening.does("key enter");
    until("the agent to be half done", || {
        let session = only_task(&house)?.session_id?;
        (house.sails(session).len() == KILLED_AT).then_some(())
    });
    evening.dies();
    fs::write(house.at("killed"), "").unwrap();

    until("the task to wait for the person", || {
        (only_task(&house)?.step == QueueStep::Asked).then_some(())
    });
    assert!(!house.at("answer").exists(), "Usta answers nobody");
    let morning = house.opens();
    until("the answer", || {
        morning.tries("click label:Allow");
        sleep(Duration::from_secs(1));
        house.at("answer").exists().then_some(())
    });
    let task = until("the task to be done", || {
        only_task(&house).filter(|task| task.step == QueueStep::Done)
    });
    let told = until("its morning", || house.store().mornings().unwrap().pop());
    assert_eq!((told.task, told.outcome), (task.id, Outcome::NotProven));
    let row = format!("queue-over-{}", task.id);
    until("its row on Home", || sees(&morning, &row).then_some(()));
    let prompt = fs::read_to_string(house.at("prompt")).unwrap();
    assert_eq!(prompt.matches(TEXT).count(), 1, "{prompt:?}");
    let started = fs::read_to_string(house.at("started")).unwrap();
    assert_eq!(started.lines().count(), 1, "one agent, once");
}
