use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, PermissionDecision, QuestionAnswer, Settled, ToolStatus, TraceEvent,
    TracePayload, UserReply,
};
use serde_json::{Value, json};
use tokio::io::AsyncReadExt as _;
use tokio::net::TcpStream;

use crate::support::phone::{
    ID, asks, chosen, decided, hears, holds, is_linked, shows_what_is_asked,
};
use crate::support::{Rig, answer_on, bash, rig, waiting_card};

const RACES: u32 = 100;
const ONE_IN: u32 = 5;
const LONG_ENOUGH: Duration = Duration::from_secs(20);

fn ran(id: &str, command: &str) -> Value {
    let mut call = bash(id, command);
    call["tool_response"] = json!({ "stdout": "done", "stderr": "" });
    call
}

fn denies(rig: &Rig, card: &TraceEvent) {
    let TracePayload::Permission { request_id, .. } = &card.payload else {
        panic!("not a permission");
    };
    rig.bus.publish_reply(UserReply::Permission {
        session_id: rig.session.id,
        request_id: request_id.clone(),
        decision: PermissionDecision::Deny,
        reason: None,
    });
}

fn refused_by_the_person() -> Value {
    json!({ "source": "user", "reason": "permission_denied" })
}

#[tokio::test(flavor = "multi_thread")]
async fn an_answer_from_elsewhere_closes_the_card_and_a_late_allow_changes_nothing() {
    let mut rig = rig().await;
    is_linked(&mut rig).await;
    let stream = asks(&rig, bash("toolu_1", "make")).await;
    let card = rig.until("the card", waiting_card).await;
    drop(stream);
    rig.quiet().await;
    let elsewhere = Some(Settled::Elsewhere);
    let unknown = (Some(PermissionDecision::Cancelled), elsewhere);
    assert_eq!(decided(&rig.row(card.id)), unknown);
    rig.allows(&card);
    rig.quiet().await;
    assert_eq!(decided(&rig.row(card.id)), unknown);
    hears(&mut rig, "Interrupt", refused_by_the_person(), Some(ID)).await;
    let denied = (Some(PermissionDecision::Deny), elsewhere);
    assert_eq!(decided(&rig.row(card.id)), denied);
}

#[tokio::test(flavor = "multi_thread")]
async fn allowed_is_said_only_when_the_tool_has_run() {
    let mut rig = rig().await;
    is_linked(&mut rig).await;
    let (request, card) = holds(&mut rig, bash("toolu_1", "make")).await;
    rig.allows(&card);
    assert_eq!(request.await.unwrap().0, 200);
    rig.quiet().await;
    let allow = Some(PermissionDecision::AllowOnce);
    assert_eq!(decided(&rig.row(card.id)), (allow, Some(Settled::Sent)));
    hears(&mut rig, "PostToolUse", ran("toolu_1", "make"), Some(ID)).await;
    assert_eq!(decided(&rig.row(card.id)), (allow, Some(Settled::Here)));
}

#[tokio::test(flavor = "multi_thread")]
async fn an_allow_the_phone_overtook_becomes_a_denial() {
    for how in ["Interrupt", "PreToolUse", "Stop"] {
        let mut rig = rig().await;
        is_linked(&mut rig).await;
        let (request, card) = holds(&mut rig, bash("toolu_1", "make")).await;
        rig.allows(&card);
        assert_eq!(request.await.unwrap().0, 200);
        match how {
            "Interrupt" => {
                hears(&mut rig, how, refused_by_the_person(), Some(ID)).await;
            }
            "PreToolUse" => {
                hears(&mut rig, how, bash("toolu_2", "ls"), Some(ID)).await;
            }
            _ => {
                rig.stops("I did something else.", &[]).await;
            }
        }
        rig.quiet().await;
        let denied = (Some(PermissionDecision::Deny), Some(Settled::Elsewhere));
        assert_eq!(decided(&rig.row(card.id)), denied, "{how}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_denial_is_of_the_last_question_and_not_of_the_one_before() {
    let mut rig = rig().await;
    is_linked(&mut rig).await;
    let of_a_server = json!({ "tool_name": "mcp__memory__write", "tool_input": { "text": "a" } });
    let (first, noted) = holds(&mut rig, of_a_server).await;
    rig.allows(&noted);
    assert_eq!(first.await.unwrap().0, 200);
    let (second, card) = holds(&mut rig, bash("toolu_2", "make")).await;
    second.abort();
    rig.quiet().await;
    hears(&mut rig, "Interrupt", refused_by_the_person(), Some(ID)).await;
    let denied = Some(PermissionDecision::Deny);
    assert_eq!(decided(&rig.row(card.id)).0, denied);
    let allowed = (Some(PermissionDecision::AllowOnce), Some(Settled::Here));
    assert_eq!(decided(&rig.row(noted.id)), allowed);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_denial_that_did_not_hold_is_corrected_with_the_row_of_the_command() {
    let mut rig = rig().await;
    is_linked(&mut rig).await;
    hears(&mut rig, "PreToolUse", bash("toolu_1", "make"), Some(ID)).await;
    let (request, card) = holds(&mut rig, bash("toolu_1", "make")).await;
    denies(&rig, &card);
    assert!(request.await.unwrap().1.contains("\"deny\""));
    rig.quiet().await;
    let denied = (Some(PermissionDecision::Deny), Some(Settled::Here));
    assert_eq!(decided(&rig.row(card.id)), denied);
    hears(&mut rig, "PostToolUse", ran("toolu_1", "make"), Some(ID)).await;
    let allowed = Some(PermissionDecision::AllowOnce);
    let against = (allowed, Some(Settled::AgainstMine));
    assert_eq!(decided(&rig.row(card.id)), against);
    let commands: Vec<TraceEvent> = rig
        .rows()
        .into_iter()
        .filter(|row| matches!(row.payload, TracePayload::Command { .. }))
        .collect();
    assert_eq!(commands.len(), 1, "one command, one row");
    assert!(matches!(&commands[0].payload,
        TracePayload::Command { exit_code: Some(0), output, .. } if output == "done"));
}

#[tokio::test(flavor = "multi_thread")]
async fn the_second_answer_to_one_card_goes_nowhere() {
    let mut rig = rig().await;
    is_linked(&mut rig).await;
    let (request, card) = holds(&mut rig, bash("toolu_1", "make")).await;
    denies(&rig, &card);
    rig.allows(&card);
    let (_, body) = request.await.unwrap();
    assert!(
        body.contains("\"deny\"") && !body.contains("\"allow\""),
        "{body}"
    );
    rig.quiet().await;
    let told = decided(&rig.row(card.id)).0;
    assert_eq!(told, Some(PermissionDecision::Deny));
}

#[tokio::test(flavor = "multi_thread")]
async fn both_answers_of_two_questions_are_those_the_agent_took() {
    for is_held in [true, false] {
        let mut rig = rig().await;
        is_linked(&mut rig).await;
        let mut both = json!({
            "tool_name": "AskUserQuestion",
            "tool_use_id": "toolu_question",
            "tool_input": { "questions": [
                { "question": "Drink?", "options": [{ "label": "Tea" }, { "label": "Coffee" }] },
                { "question": "Size?", "options": [{ "label": "Small" }, { "label": "Large" }] },
            ] },
        });
        let stream = asks(&rig, both.clone()).await;
        let mut cards = Vec::new();
        while cards.len() < 2 {
            let card = rig.until("a question", |event| match event {
                BusEvent::Trace(row) if row.awaits_user() => Some(TraceEvent::clone(row)),
                _ => None,
            });
            cards.push(card.await);
        }
        let TracePayload::Question { request_id, .. } = &cards[0].payload else {
            panic!("not a question");
        };
        rig.bus.publish_reply(UserReply::Question {
            session_id: rig.session.id,
            request_id: request_id.clone(),
            answer: QuestionAnswer::Chosen { index: 0 },
        });
        rig.quiet().await;
        let held = is_held.then_some(stream);
        both["tool_response"] = json!({ "answers": { "Drink?": "Coffee", "Size?": "Large" } });
        hears(&mut rig, "PostToolUse", both, Some(ID)).await;
        for card in &cards {
            let taken = Some(QuestionAnswer::Chosen { index: 1 });
            let told = chosen(&rig.row(card.id));
            assert_eq!(told, (taken, Some(Settled::Elsewhere)), "held {is_held}");
        }
        drop(held);
    }
}

async fn takes_what_comes_first(mut stream: TcpStream, patience: Duration) -> bool {
    let mut said = Vec::new();
    let reads = async { stream.read_to_end(&mut said).await.is_ok() };
    let is_whole = tokio::time::timeout(patience, reads).await == Ok(true);
    is_whole && String::from_utf8_lossy(&said).contains("\"allow\"")
}

#[tokio::test(flavor = "multi_thread")]
async fn a_hundred_races_are_written_down_as_they_ended() {
    let mut rig = rig().await;
    is_linked(&mut rig).await;
    let (mut from_here, mut from_there) = (0, 0);
    for race in 0..RACES {
        let (id, command) = (format!("toolu_{race}"), format!("make part-{race}"));
        let stream = asks(&rig, bash(&id, &command)).await;
        let card = rig.until("the card", waiting_card).await;
        let patience = match race % ONE_IN {
            0 => None,
            1 => Some(LONG_ENOUGH),
            _ => Some(Duration::from_micros(u64::from(race) * 40)),
        };
        let agent = patience.map(|it| tokio::spawn(takes_what_comes_first(stream, it)));
        rig.allows(&card);
        let is_from_here = match agent {
            Some(agent) => agent.await.unwrap(),
            None => false,
        };
        let ran_at_all = is_from_here || race % 2 == 0;
        let before = rig.seen.len();
        match ran_at_all {
            true => hears(&mut rig, "PostToolUse", ran(&id, &command), Some(ID)).await,
            false => hears(&mut rig, "Interrupt", refused_by_the_person(), Some(ID)).await,
        };
        let claims = rig.seen[..before].iter().any(|event| {
            matches!(event, BusEvent::Trace(row) if row.id == card.id
                && decided(row).0 == Some(PermissionDecision::AllowOnce)
                && row.settled_by() != Some(Settled::Sent))
        });
        assert!(!claims, "race {race}: allowed was said before it was known");
        let (decision, settled) = decided(&rig.row(card.id));
        let expected = match ran_at_all {
            true => PermissionDecision::AllowOnce,
            false => PermissionDecision::Deny,
        };
        assert_eq!(decision, Some(expected), "race {race}, here {is_from_here}");
        assert_ne!(settled, Some(Settled::Sent), "race {race}");
        *(if is_from_here {
            &mut from_here
        } else {
            &mut from_there
        }) += 1;
        rig.seen
            .retain(|event| matches!(event, BusEvent::Session(_)));
    }
    println!("{from_here} answers were taken here, {from_there} elsewhere");
    assert!(from_here >= RACES / ONE_IN, "who waits is told");
    assert!(from_there >= RACES / ONE_IN, "who left is not");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_failed_command_was_allowed_all_the_same() {
    let mut rig = rig().await;
    is_linked(&mut rig).await;
    let stream = asks(&rig, bash("toolu_1", "make")).await;
    let card = rig.until("the card", waiting_card).await;
    let request = tokio::spawn(answer_on(stream));
    let mut failed = bash("toolu_1", "make");
    failed["error"] = "Exit code 2".into();
    hears(&mut rig, "PostToolUseFailure", failed, Some(ID)).await;
    let allowed = Some(PermissionDecision::AllowOnce);
    let told = decided(&rig.row(card.id));
    assert_eq!(told, (allowed, Some(Settled::Elsewhere)));
    assert_eq!(
        request.await.unwrap().0,
        204,
        "nobody waits for it any more"
    );
    let is_failed = |row: &TraceEvent| {
        matches!(
            &row.payload,
            TracePayload::Command {
                exit_code: Some(2),
                ..
            }
        ) || matches!(
            &row.payload,
            TracePayload::Tool {
                status: ToolStatus::Failed,
                ..
            }
        )
    };
    assert!(rig.rows().iter().any(is_failed));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_shown_fetch_stays_open_while_its_agent_reads_beside_it() {
    let mut rig = rig().await;
    shows_what_is_asked(&rig);
    is_linked(&mut rig).await;
    let fetch = |id: &str| {
        json!({
            "tool_name": "WebFetch",
            "tool_use_id": id,
            "tool_input": { "url": "https://example.com/rates", "prompt": "The rates" },
        })
    };
    let read = json!({
        "tool_name": "Read",
        "tool_use_id": "toolu_2",
        "tool_input": { "file_path": "/work/shop/rates.md" },
    });
    let (_request, card) = holds(&mut rig, fetch("toolu_1")).await;
    assert!(card.is_shown_elsewhere());
    let session = hears(&mut rig, "PreToolUse", read, Some(ID)).await;
    assert!(rig.row(card.id).awaits_user(), "nobody has answered it");
    assert_eq!(session.agent_status, AgentStatus::NeedsYou);
    let mut fetched = fetch("toolu_1");
    fetched["tool_response"] = json!({ "result": "7.42" });
    hears(&mut rig, "PostToolUse", fetched, Some(ID)).await;
    let allowed = (
        Some(PermissionDecision::AllowOnce),
        Some(Settled::Elsewhere),
    );
    assert_eq!(decided(&rig.row(card.id)), allowed);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_long_command_nobody_denied_is_said_to_run() {
    let mut rig = rig().await;
    is_linked(&mut rig).await;
    let allow = Some(PermissionDecision::AllowOnce);
    let (request, card) = holds(&mut rig, bash("toolu_1", "make world")).await;
    rig.allows(&card);
    assert_eq!(request.await.unwrap().0, 200);
    let runs = rig.until("the command to run", |event| match event {
        BusEvent::Trace(row) if row.settled_by() == Some(Settled::Runs) => Some(row.id),
        _ => None,
    });
    assert_eq!(runs.await, card.id);
    assert_eq!(decided(&rig.row(card.id)).0, allow);
    hears(&mut rig, "Interrupt", refused_by_the_person(), Some(ID)).await;
    let denied = (Some(PermissionDecision::Deny), Some(Settled::Elsewhere));
    assert_eq!(decided(&rig.row(card.id)), denied, "a fact is stronger");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_command_that_ran_when_its_session_was_closed_was_not_cancelled() {
    let mut rig = rig().await;
    is_linked(&mut rig).await;
    let (request, card) = holds(&mut rig, bash("toolu_1", "make world")).await;
    rig.allows(&card);
    assert_eq!(request.await.unwrap().0, 200);
    let runs = rig.until("the command to run", |event| match event {
        BusEvent::Trace(row) if row.settled_by() == Some(Settled::Runs) => Some(()),
        _ => None,
    });
    runs.await;
    hears(&mut rig, "SessionEnd", json!({ "reason": "other" }), None).await;
    let allowed = (Some(PermissionDecision::AllowOnce), Some(Settled::Here));
    assert_eq!(decided(&rig.row(card.id)), allowed);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_command_denied_and_tried_again_without_a_question_is_no_race() {
    let mut rig = rig().await;
    is_linked(&mut rig).await;
    hears(&mut rig, "PreToolUse", bash("toolu_1", "make"), Some(ID)).await;
    let (request, card) = holds(&mut rig, bash("toolu_1", "make")).await;
    denies(&rig, &card);
    assert!(request.await.unwrap().1.contains("\"deny\""));
    rig.quiet().await;
    hears(&mut rig, "PreToolUse", bash("toolu_2", "make"), Some(ID)).await;
    hears(&mut rig, "PostToolUse", ran("toolu_2", "make"), Some(ID)).await;
    let denied = (Some(PermissionDecision::Deny), Some(Settled::Here));
    assert_eq!(decided(&rig.row(card.id)), denied, "the denial held");
}
