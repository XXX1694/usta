use std::time::Duration;

use ade_core::{
    AgentStatus, BusEvent, PermissionDecision, QuestionAnswer, TraceEvent, TracePayload, UserReply,
};
use serde_json::{Value, json};

use crate::support::{self, Answered, Rig, bash, by, rig, rig_waiting, subagent};

const A: &str = "a0000000000000001";
const B: &str = "a0000000000000002";
const PATIENCE: Duration = Duration::from_millis(700);
const PERMISSION_WAITS: &str = "Waiting in the terminal";
const QUESTION_WAITS: &str = "Waiting in the terminal";

fn asking(command: &str) -> Value {
    json!({ "tool_name": "Bash", "tool_input": { "command": command } })
}

fn question() -> Value {
    json!({
        "tool_name": "AskUserQuestion",
        "tool_use_id": "toolu_question",
        "tool_input": { "questions": [
            { "question": "Which store?", "options": [{ "label": "File" }, { "label": "Keychain" }] },
            { "question": "Which app?", "options": [{ "label": "Phone" }, { "label": "Desktop" }] },
        ] },
    })
}

fn decision(row: &TraceEvent) -> Option<PermissionDecision> {
    match &row.payload {
        TracePayload::Permission { decision, .. } => *decision,
        _ => panic!("not a permission card"),
    }
}

fn answer(row: &TraceEvent) -> Option<QuestionAnswer> {
    match &row.payload {
        TracePayload::Question { answer, .. } => *answer,
        _ => panic!("not a question card"),
    }
}

fn allow(rig: &Rig, card: &TraceEvent) {
    let TracePayload::Permission { request_id, .. } = &card.payload else {
        panic!("not a permission card");
    };
    rig.bus.publish_reply(UserReply::Permission {
        session_id: rig.session.id,
        request_id: request_id.clone(),
        decision: PermissionDecision::AllowOnce,
        reason: None,
    });
}

fn choose(rig: &Rig, card: &TraceEvent, index: usize) {
    let TracePayload::Question { request_id, .. } = &card.payload else {
        panic!("not a question card");
    };
    rig.bus.publish_reply(UserReply::Question {
        session_id: rig.session.id,
        request_id: request_id.clone(),
        answer: QuestionAnswer::Chosen { index },
    });
}

async fn a_subagent_asks(rig: &mut Rig, command: &str) -> (Answered, TraceEvent) {
    rig.told("UserPromptSubmit", json!({ "prompt": "Split the work" }))
        .await;
    rig.told("SubagentStart", by(A, json!({}))).await;
    rig.stops("It is on it.", &[subagent(A)]).await;
    let request = rig.hold("PermissionRequest", by(A, asking(command)));
    let card = rig
        .until("the permission card", support::waiting_card)
        .await;
    (request, card)
}

async fn handed_over(rig: &mut Rig, card: &TraceEvent) -> TraceEvent {
    let id = card.id;
    if let Some(known) = rig.rows().into_iter().find(|row| row.id == id)
        && known.waits_in_terminal()
    {
        return known;
    }
    let row = rig
        .until("the card to point to the terminal", |event| match event {
            BusEvent::Trace(trace) if trace.id == id && trace.waits_in_terminal() => {
                Some(TraceEvent::clone(trace))
            }
            _ => None,
        })
        .await;
    rig.quiet().await;
    row
}

async fn questions(rig: &mut Rig) -> (Answered, Vec<TraceEvent>) {
    rig.told("UserPromptSubmit", json!({ "prompt": "Go" }))
        .await;
    let request = rig.hold("PermissionRequest", question());
    let mut cards = Vec::new();
    for _ in 0..2 {
        cards.push(
            rig.until("a question card", |event| match event {
                BusEvent::Trace(trace)
                    if matches!(trace.payload, TracePayload::Question { .. }) =>
                {
                    Some(TraceEvent::clone(trace))
                }
                _ => None,
            })
            .await,
        );
    }
    (request, cards)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_request_nobody_answered_waits_on_in_the_terminal() {
    let mut rig = rig_waiting(PATIENCE).await;
    let (request, card) = a_subagent_asks(&mut rig, "rm -r build").await;
    let row = handed_over(&mut rig, &card).await;

    assert_eq!(request.await.unwrap(), (204, String::new()));
    assert!(row.awaits_user());
    let session = rig.latest_session();
    assert_eq!(session.agent_status, AgentStatus::NeedsYou);
    assert_eq!(session.attention.as_deref(), Some(PERMISSION_WAITS));

    allow(&rig, &card);
    rig.quiet().await;
    assert_eq!(decision(&rig.row(card.id)), None);
    assert_eq!(rig.latest_session().agent_status, AgentStatus::NeedsYou);

    let mut ran = bash("toolu_a", "rm -r build");
    ran["tool_response"] = json!({ "stdout": "", "stderr": "" });
    let after = rig.told("PostToolUse", by(A, ran)).await;
    assert_eq!(
        decision(&rig.row(card.id)),
        Some(PermissionDecision::AllowOnce)
    );
    assert_eq!(after.agent_status, AgentStatus::Working);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_request_denied_in_the_terminal_goes_when_its_agent_moves_on() {
    let mut rig = rig_waiting(PATIENCE).await;
    let (_request, card) = a_subagent_asks(&mut rig, "rm -r build").await;
    handed_over(&mut rig, &card).await;

    for another in [
        by(A, bash("toolu_late", "rm -r build")),
        by(B, bash("toolu_b", "ls")),
        bash("toolu_main", "ls"),
    ] {
        let after = rig.told("PreToolUse", another).await;
        assert_eq!(decision(&rig.row(card.id)), None);
        assert_eq!(after.agent_status, AgentStatus::NeedsYou);
    }

    let after = rig.told("PreToolUse", by(A, bash("toolu_a", "ls"))).await;
    assert_eq!(
        decision(&rig.row(card.id)),
        Some(PermissionDecision::Cancelled)
    );
    assert_eq!(after.agent_status, AgentStatus::Working);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_request_that_is_still_held_is_not_dropped_by_other_tools() {
    let mut rig = rig().await;
    let (_request, card) = a_subagent_asks(&mut rig, "rm -r build").await;
    rig.told("PreToolUse", by(A, bash("toolu_a", "ls"))).await;
    assert_eq!(decision(&rig.row(card.id)), None);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_allow_that_reaches_nobody_is_not_written_down_as_given() {
    let mut rig = rig().await;
    let (request, card) = a_subagent_asks(&mut rig, "rm -r build").await;
    request.abort();
    rig.quiet().await;
    allow(&rig, &card);
    rig.quiet().await;
    assert_eq!(
        decision(&rig.row(card.id)),
        Some(PermissionDecision::Cancelled)
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_nobody_answered_waits_on_in_the_terminal() {
    let mut rig = rig_waiting(PATIENCE).await;
    let (request, cards) = questions(&mut rig).await;
    choose(&rig, &cards[0], 1);
    for card in &cards {
        handed_over(&mut rig, card).await;
    }
    assert_eq!(request.await.unwrap(), (204, String::new()));
    let session = rig.latest_session();
    assert_eq!(session.agent_status, AgentStatus::NeedsYou);
    assert_eq!(session.attention.as_deref(), Some(QUESTION_WAITS));

    choose(&rig, &cards[1], 0);
    rig.quiet().await;
    for card in &cards {
        assert_eq!(answer(&rig.row(card.id)), None);
    }

    let mut done = question();
    done["tool_response"] =
        json!({ "answers": { "Which store?": "File", "Which app?": "Desktop" } });
    let after = rig.told("PostToolUse", done).await;
    assert_eq!(after.agent_status, AgentStatus::Working);
    assert_eq!(
        [0, 1].map(|at| answer(&rig.row(cards[at].id))),
        [0, 1].map(|index| Some(QuestionAnswer::Chosen { index }))
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_whose_hook_went_away_is_asked_in_the_terminal() {
    let mut rig = rig().await;
    let (request, cards) = questions(&mut rig).await;
    request.abort();
    for card in &cards {
        handed_over(&mut rig, card).await;
    }
    assert_eq!(rig.latest_session().agent_status, AgentStatus::NeedsYou);

    let after = rig.told("Interrupt", json!({ "source": "user" })).await;
    assert_eq!(after.agent_status, AgentStatus::Idle);
    for card in &cards {
        assert_eq!(answer(&rig.row(card.id)), Some(QuestionAnswer::Skipped));
    }
}

fn is_whole(event: &BusEvent, options: usize) -> bool {
    match event {
        BusEvent::Trace(row) => match &row.payload {
            TracePayload::Question { options: shown, .. } => shown.len() == options,
            _ => true,
        },
        _ => true,
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_answered_in_the_terminal_first_never_leaves_its_card() {
    let mut rig = rig().await;
    let (request, cards) = questions(&mut rig).await;
    request.abort();
    let mut done = question();
    done["tool_response"] =
        json!({ "answers": { "Which store?": "Keychain", "Which app?": "Phone" } });
    let after = rig.told("PostToolUse", done).await;
    assert_eq!(after.agent_status, AgentStatus::Working);
    tokio::time::sleep(Duration::from_millis(1_200)).await;
    rig.quiet().await;
    assert_eq!(
        [0, 1].map(|at| answer(&rig.row(cards[at].id))),
        [1, 0].map(|index| Some(QuestionAnswer::Chosen { index }))
    );
    assert!(rig.seen.iter().all(|event| is_whole(event, 2)));
    assert_eq!(rig.latest_session().agent_status, AgentStatus::Working);
}
