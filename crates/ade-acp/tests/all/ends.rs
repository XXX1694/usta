use std::process::Command;
use std::time::Duration;

use ade_acp::Over;
use ade_core::{AgentStatus, Cause, PermissionDecision, TraceKind, TracePayload};

use crate::support::{PATIENCE, Rig, is_alive, over};

async fn is_gone(process: &str) {
    let gone = async {
        while is_alive(process) {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    };
    let gone = tokio::time::timeout(PATIENCE, gone).await;
    gone.expect("the process of the agent is left behind");
}

#[tokio::test]
async fn an_agent_that_dies_leaves_its_last_words_and_nobody_behind() {
    let mut rig = Rig::stands().await;
    let talk = rig.talks("dies");
    talk.says("Go on");
    let Over::Fell(exit) = over(&talk).await else {
        panic!("it fell");
    };
    assert_eq!(exit.code, Some(3));
    assert!(exit.said.contains("index out of bounds"), "{}", exit.said);
    let notes = std::fs::read_to_string(&rig.notes).unwrap();
    let child = notes.lines().find_map(|line| line.strip_prefix("child "));
    is_gone(child.unwrap()).await;
    let ended = rig
        .session_that("rest", |session| session.agent_status == AgentStatus::Idle)
        .await;
    assert!(!ended.main_agent_works());
    assert!(rig.rows().iter().all(ade_core::TraceEvent::is_settled));
}

#[tokio::test]
async fn an_agent_that_does_not_listen_is_ended() {
    let mut rig = Rig::stands().await;
    let mut command = Command::new(env!("CARGO_BIN_EXE_pretend-acp"));
    command.arg("stubborn").arg(&rig.notes);
    let talk = rig.runs(command, None);
    talk.says("Go on");
    rig.until("its words", |event| match event {
        ade_core::BusEvent::Trace(row) if row.kind == TraceKind::Message => Some(()),
        _ => None,
    })
    .await;
    talk.stops();
    assert_eq!(over(&talk).await, Over::Deaf);
}

#[tokio::test]
async fn a_stop_takes_the_open_card_away() {
    let mut rig = Rig::stands().await;
    let talk = rig.talks("polite");
    talk.says("Fix the rounding");
    let card = rig.card().await;
    talk.stops();
    let settled = rig
        .until("the card to close", |event| match event {
            ade_core::BusEvent::Trace(row) if row.id == card.id => Some(row.payload.clone()),
            _ => None,
        })
        .await;
    assert!(matches!(
        settled,
        TracePayload::Permission {
            decision: Some(PermissionDecision::Cancelled),
            ..
        }
    ));
    rig.session_that("rest", |session| {
        session.activity.as_deref() == Some("Interrupted")
    })
    .await;
    let notes = std::fs::read_to_string(&rig.notes).unwrap();
    assert!(notes.contains(r#""outcome":"cancelled""#), "{notes}");
    talk.closes();
    assert_eq!(over(&talk).await, Over::Closed);
}

#[tokio::test]
async fn a_turn_cut_short_says_why() {
    let mut rig = Rig::stands().await;
    let talk = rig.talks("limits");
    talk.says("Write it all");
    let stands = rig
        .session_that("a trouble", |session| session.trouble.is_some())
        .await;
    assert_eq!(stands.trouble.unwrap().cause, Cause::AnswerTooLong);
    assert_eq!(stands.agent_status, AgentStatus::NeedsYou);
    drop(talk);
}
