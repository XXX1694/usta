use ade_bridge::Bridge;
use ade_core::{BusEvent, PermissionDecision, QuestionAnswer, TraceEvent, TracePayload, UserReply};
use serde_json::{Value, json};
use tokio::net::TcpStream;

use crate::support::{Rig, answer_on, bash, hook, open_with, rig, waiting_card};

const ASK: &str = "0E1F6B1C-4C2A-4F0E-9C55-1B2A3C4D5E6F";

async fn asks(rig: &Rig, event: &str, body: Value) -> TcpStream {
    let bearer = format!("Bearer {}", rig.bridge.token());
    let session = rig.session.id.to_string();
    let headers = [
        ("Authorization", bearer.as_str()),
        ("X-Usta-Session", session.as_str()),
        ("X-Usta-Ask", ASK),
    ];
    let path = format!("/ask/{event}");
    open_with(
        rig.bridge.port().unwrap(),
        &path,
        &headers,
        &hook(event, body),
    )
    .await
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

#[tokio::test(flavor = "multi_thread")]
async fn a_question_brought_twice_is_one_card_and_the_last_to_bring_it_gets_the_answer() {
    let mut rig = rig().await;
    let first = asks(&rig, "PermissionRequest", bash("toolu_1", "make")).await;
    let card = rig.until("the card", waiting_card).await;
    let again = asks(&rig, "PermissionRequest", bash("toolu_1", "make")).await;
    assert_eq!(answer_on(first).await, (204, String::new()));
    rig.quiet().await;
    assert_eq!(rig.rows().len(), 1);

    allow(&rig, &card);
    let (status, said) = answer_on(again).await;
    assert_eq!(status, 200);
    assert!(said.contains("\"allow\""), "{said}");
    rig.quiet().await;
    assert_eq!(rig.rows().len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_next_usta_shows_the_same_question_on_the_same_row() {
    let mut rig = rig().await;
    let first = asks(&rig, "PermissionRequest", bash("toolu_1", "make")).await;
    let before = rig.until("the card", waiting_card).await;
    drop(first);
    let home = rig.home.path().to_path_buf();
    rig.bridge = Bridge::start_with(&home, rig.bus.clone(), "/bin/sh")
        .await
        .unwrap();
    rig.bus.publish_session(rig.session.clone());
    let again = asks(&rig, "PermissionRequest", bash("toolu_1", "make")).await;
    let after = rig.until("the card again", waiting_card).await;
    assert_eq!(before.id, after.id);
    allow(&rig, &after);
    assert_eq!(answer_on(again).await.0, 200);
}

#[tokio::test(flavor = "multi_thread")]
async fn several_questions_of_one_ask_keep_their_rows_and_the_answers_given_so_far() {
    let mut rig = rig().await;
    let options = json!([{ "label": "File" }, { "label": "Keychain" }]);
    let asked = json!({
        "tool_name": "AskUserQuestion",
        "tool_input": { "questions": [
            { "question": "Which store?", "options": options },
            { "question": "Which vault?", "options": options },
        ] },
    });
    let first = asks(&rig, "PermissionRequest", asked.clone()).await;
    let mut ids = Vec::new();
    while ids.len() < 2 {
        let id = rig.until("a question", |event| match event {
            BusEvent::Trace(row) => match &row.payload {
                TracePayload::Question { request_id, .. } => Some(request_id.clone()),
                _ => None,
            },
            _ => None,
        });
        ids.push(id.await);
    }
    let choose = |rig: &Rig, id: &str, index: usize| {
        rig.bus.publish_reply(UserReply::Question {
            session_id: rig.session.id,
            request_id: id.to_owned(),
            answer: QuestionAnswer::Chosen { index },
        });
    };
    choose(&rig, &ids[0], 1);
    let again = asks(&rig, "PermissionRequest", asked).await;
    assert_eq!(answer_on(first).await.0, 204);
    choose(&rig, &ids[1], 0);
    let (status, said) = answer_on(again).await;
    assert_eq!(status, 200);
    let said: Value = serde_json::from_str(&said).unwrap();
    let answers = &said["hookSpecificOutput"]["decision"]["updatedInput"]["answers"];
    assert_eq!(answers["Which store?"], "Keychain");
    assert_eq!(answers["Which vault?"], "File");
    rig.quiet().await;
    assert_eq!(rig.rows().len(), 2);
}
