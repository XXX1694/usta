use std::fs;
use std::time::{Duration, Instant};

use ade_core::{Cause, Notice, QueueReason, QueueStep, QueuedTask, Store, time};
use ade_host::wire::ToHost;
use chrono::{DateTime, TimeDelta, Utc};

use crate::own_process::ran_in_its_own_process;
use crate::window::PATIENCE;
use crate::yard::Yard;

const A_FEW_ROUNDS: Duration = Duration::from_secs(5);

#[tokio::test(flavor = "multi_thread")]
async fn after_a_real_limit_the_agent_goes_on() {
    if ran_in_its_own_process() {
        return;
    }
    let mut yard = Yard::opens().await;
    let id = yard.adds(yard.draft("this reaches the limit")).await;
    let limited = yard.is_in(id, QueueStep::Limited).await;
    assert_eq!(limited.reason, Some(QueueReason::FiveHour));
    time::goes_ahead_for_all(TimeDelta::minutes(22));
    yard.is_in(id, QueueStep::Done).await;
    assert_eq!(yard.read("heard"), "this reaches the limit\ncontinue\n");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_long_pause_is_no_silence() {
    if ran_in_its_own_process() {
        return;
    }
    let mut yard = Yard::opens().await;
    let id = yard.adds(yard.draft("this uses the plan")).await;
    yard.is_in(id, QueueStep::Limited).await;
    time::goes_ahead_for_all(TimeDelta::hours(3));
    yard.is_in(id, QueueStep::Done).await;
    assert_eq!(yard.read("heard"), "this uses the plan\ncontinue\n");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_answered_after_hours_is_no_silence() {
    if ran_in_its_own_process() {
        return;
    }
    let mut yard = Yard::opens().await;
    let id = yard.adds(yard.draft("one asks")).await;
    let card = yard.shows_a_card().await;
    time::goes_ahead_for_all(TimeDelta::hours(9));
    tokio::time::sleep(A_FEW_ROUNDS).await;
    yard.allows(card).await;
    yard.is_in(id, QueueStep::Done).await;
    assert!(yard.read("answers").contains("\"allow\""));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_server_and_a_network_that_blinked_cost_no_task() {
    if ran_in_its_own_process() {
        return;
    }
    let mut yard = Yard::opens().await;
    for text in ["ask the server", "ask the network"] {
        let id = yard.adds(yard.draft(text)).await;
        yard.is_in(id, QueueStep::Working).await;
        tokio::time::sleep(A_FEW_ROUNDS).await;
        time::goes_ahead_for_all(TimeDelta::minutes(6));
        yard.is_in(id, QueueStep::Done).await;
        let heard = yard.read("heard");
        assert!(heard.ends_with(&format!("{text}\ncontinue\n")), "{heard}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_command_left_running_is_waited_for() {
    let mut yard = Yard::opens().await;
    let id = yard.adds(yard.draft("one builds")).await;
    yard.is_in(id, QueueStep::Working).await;
    tokio::time::sleep(A_FEW_ROUNDS).await;
    fs::write(yard.at("built"), "").unwrap();
    let done = yard.is_in(id, QueueStep::Done).await;
    let built = fs::metadata(yard.at("built")).unwrap().modified().unwrap();
    let (ended, built) = (done.ended_at.unwrap(), DateTime::<Utc>::from(built));
    assert!(ended > built, "it was over while its build went on");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_lost_network_is_waited_for_and_nothing_new_begins() {
    if ran_in_its_own_process() {
        return;
    }
    let mut yard = Yard::opens().await;
    let lost = yard.at("no-network");
    fs::write(&lost, "").unwrap();
    let first = yard.adds(yard.draft("ask the network")).await;
    let offline = Some(QueueReason::Fault(Cause::Offline));
    assert_eq!(yard.is_in(first, QueueStep::Limited).await.reason, offline);
    let second = yard.adds(yard.draft("two")).await;
    let waits = |task: &QueuedTask| task.id == second && task.reason == offline;
    yard.until("the second to wait for the network", waits)
        .await;
    time::goes_ahead_for_all(TimeDelta::minutes(5));
    tokio::time::sleep(A_FEW_ROUNDS).await;
    assert_eq!(yard.read("heard"), "ask the network\n", "it is still away");
    fs::remove_file(&lost).unwrap();
    assert!(yard.is_in(first, QueueStep::Done).await.mended);
    yard.is_in(second, QueueStep::Done).await;
    assert_eq!(yard.read("heard").matches("continue").count(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_command_that_never_ends_is_told_in_the_morning() {
    if ran_in_its_own_process() {
        return;
    }
    let mut yard = Yard::opens().await;
    let id = yard.adds(yard.draft("one builds")).await;
    yard.is_in(id, QueueStep::Working).await;
    tokio::time::sleep(A_FEW_ROUNDS).await;
    time::goes_ahead_for_all(TimeDelta::minutes(31));
    yard.is_in(id, QueueStep::Done).await;
    let store = Store::open(&yard.at("usta.db")).unwrap();
    let told = loop {
        if let Some(told) = store.mornings().unwrap().pop() {
            break told;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    };
    assert!(told.notices.contains(&Notice::LeftACommand), "{told:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn who_is_spoken_to_after_the_end_is_not_cut_off() {
    if ran_in_its_own_process() {
        return;
    }
    let mut yard = Yard::opens().await;
    let id = yard.adds(yard.draft("one")).await;
    let session = yard.is_in(id, QueueStep::Done).await.session_id.unwrap();
    let terminal = yard.terminal_of(session).await.unwrap();
    let words = b"it broods\r".to_vec();
    yard.window.says(ToHost::Input(terminal, words)).await;
    while !yard.read("heard").contains("it broods") {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    tokio::time::sleep(Duration::from_secs(1)).await;
    let beside = yard.adds(yard.draft("two")).await;
    time::goes_ahead_for_all(TimeDelta::minutes(5));
    tokio::time::sleep(A_FEW_ROUNDS).await;
    assert_eq!(yard.terminal_of(session).await, Some(terminal), "cut off");
    fs::write(yard.at("let-go"), "").unwrap();
    yard.is_in(beside, QueueStep::Done).await;
    let begun = Instant::now();
    while yard.terminal_of(session).await.is_some() {
        assert!(begun.elapsed() < PATIENCE, "it is let go when it rests");
        time::goes_ahead_for_all(TimeDelta::minutes(2));
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_probe_that_never_answers_does_not_hold_the_night() {
    if ran_in_its_own_process() {
        return;
    }
    let mut yard = Yard::opens().await;
    fs::write(yard.at("no-network"), "").unwrap();
    let first = yard.adds(yard.draft("ask the network")).await;
    yard.is_in(first, QueueStep::Limited).await;
    let second = yard.adds(yard.draft("two")).await;
    tokio::time::sleep(A_FEW_ROUNDS).await;
    time::goes_ahead_for_all(TimeDelta::minutes(11));
    yard.is_in(first, QueueStep::Done).await;
    yard.is_in(second, QueueStep::Done).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_turn_that_hangs_beside_its_server_is_stopped() {
    if ran_in_its_own_process() {
        return;
    }
    let mut yard = Yard::opens().await;
    let id = yard.adds(yard.draft("one serves")).await;
    yard.is_in(id, QueueStep::Working).await;
    tokio::time::sleep(A_FEW_ROUNDS).await;
    time::goes_ahead_for_all(TimeDelta::minutes(31));
    let stopped = yard.is_in(id, QueueStep::Stopped).await;
    assert_eq!(stopped.reason, Some(QueueReason::Silent));
}
