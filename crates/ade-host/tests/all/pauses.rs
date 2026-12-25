use std::fs;
use std::time::Duration;

use ade_core::{QueueReason, QueueStep, time};
use chrono::{DateTime, TimeDelta, Utc};

use crate::own_process::ran_in_its_own_process;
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
