use ade_core::{AgentStatus, QuestionAnswer, Settled, TraceEvent, TracePayload, UserReply};
use serde_json::{Value, json};

use crate::attention::{WAITING, asked, held, open_question, question, told};
use crate::support::{Answered, Rig, Step, fixture, rig};

fn picked(row: &TraceEvent) -> Option<Vec<usize>> {
    match &row.payload {
        TracePayload::Question { several, .. } => several.map(|picks| picks.indices().collect()),
        _ => panic!("not a question"),
    }
}

fn several(rig: &Rig, request_id: &str, places: &[usize]) -> UserReply {
    UserReply::Several {
        session_id: rig.session.id,
        request_id: request_id.to_owned(),
        picks: places.iter().copied().collect(),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_question_with_several_answers_is_answered_from_the_card() {
    let mut rig = rig().await;
    told(&mut rig, "SessionStart", json!({ "source": "startup" })).await;

    let request = held(&rig, "PermissionRequest", question(true));
    let card = rig.until("the question card", open_question).await;
    let (request_id, options, _) = asked(&card);
    assert_eq!(options, ["Keychain", "File"]);
    assert_eq!(
        picked(&card),
        Some(Vec::new()),
        "the card knows that several may be chosen"
    );
    rig.quiet().await;
    let waiting = rig.latest_session();
    assert_eq!(waiting.attention.as_deref(), Some("Which store?"));

    rig.bus.publish_reply(several(&rig, &request_id, &[]));
    rig.bus.publish_reply(several(&rig, &request_id, &[1, 7]));
    rig.bus.publish_reply(UserReply::Question {
        session_id: rig.session.id,
        request_id: request_id.clone(),
        answer: QuestionAnswer::Chosen { index: 40 },
    });
    rig.quiet().await;
    assert_eq!(
        asked(&rig.row(card.id)).2,
        None,
        "what names no option sends nothing"
    );

    rig.bus.publish_reply(several(&rig, &request_id, &[1, 0]));
    let (status, body) = request.await.unwrap();
    assert_eq!(status, 200, "{body}");
    let answer: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(
        answer["hookSpecificOutput"]["decision"]["updatedInput"]["answers"]["Which store?"],
        "Keychain, File"
    );
    rig.quiet().await;
    assert_eq!(rig.latest_session().agent_status, AgentStatus::Working);
    let sent = rig.row(card.id);
    assert_eq!(picked(&sent), Some(vec![0, 1]));
    let first = Some(QuestionAnswer::Chosen { index: 0 });
    assert_eq!(asked(&sent).2, first, "the version before reads the first");

    let mut done = question(true);
    done["tool_response"] = json!({ "answers": { "Which store?": "Keychain, File" } });
    told(&mut rig, "PostToolUse", done).await;
    let settled = rig.row(card.id);
    assert_eq!(picked(&settled), Some(vec![0, 1]));
    assert_eq!(settled.settled_by(), Some(Settled::Here));
}

#[tokio::test(flavor = "multi_thread")]
async fn several_answers_given_in_the_terminal_are_read_from_its_one_line() {
    let mut rig = rig().await;
    told(&mut rig, "SessionStart", json!({ "source": "startup" })).await;

    let request = held(&rig, "PermissionRequest", question(true));
    let card = rig.until("the question card", open_question).await;
    let (request_id, ..) = asked(&card);
    rig.bus.publish_reply(UserReply::Question {
        session_id: rig.session.id,
        request_id,
        answer: QuestionAnswer::Skipped,
    });
    assert_eq!(request.await.unwrap(), (204, String::new()));

    let mut done = question(true);
    done["tool_response"] = json!({ "answers": { "Which store?": "Keychain, File" } });
    let after = told(&mut rig, "PostToolUse", done).await;

    assert_eq!(after.agent_status, AgentStatus::Working);
    let settled = rig.row(card.id);
    let (_, options, answer) = asked(&settled);
    assert_eq!(options, ["Keychain", "File"]);
    assert_eq!(answer, Some(QuestionAnswer::Chosen { index: 0 }));
    assert_eq!(picked(&settled), Some(vec![0, 1]));
    assert_eq!(settled.settled_by(), Some(Settled::Elsewhere));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_label_with_a_comma_cannot_be_told_apart_and_goes_to_the_terminal() {
    let mut rig = rig().await;
    told(&mut rig, "SessionStart", json!({ "source": "startup" })).await;
    let mut unsure = question(true);
    unsure["tool_input"]["questions"][0]["options"][0]["label"] = json!("Fast, cheap");

    let answered = held(&rig, "PermissionRequest", unsure).await;

    assert_eq!(answered.unwrap(), (204, String::new()));
    rig.quiet().await;
    assert_eq!(rig.latest_session().attention.as_deref(), Some(WAITING));
}

async fn asked_as_recorded(rig: &mut Rig, talk: &[Step]) -> (TraceEvent, Answered) {
    told(rig, "PreToolUse", talk[0].body.clone()).await;
    let request = held(rig, "PermissionRequest", talk[1].body.clone());
    let card = rig.until("the question card", open_question).await;
    (card, request)
}

#[tokio::test(flavor = "multi_thread")]
async fn what_claude_code_recorded_is_read_and_answered_in_its_own_words() {
    let mut rig = rig().await;
    told(&mut rig, "SessionStart", json!({ "source": "startup" })).await;
    let steps = fixture("several_answers.jsonl");
    let said = |talk: &[Step]| talk[2].body["tool_response"]["answers"]["Which checks?"].clone();
    let (in_the_terminal, with_own_words, from_a_hook) = (&steps[..3], &steps[3..6], &steps[6..]);
    assert_eq!(
        said(in_the_terminal),
        "Docs, Lint",
        "in the order they were chosen"
    );
    assert_eq!(said(with_own_words), "Tests, own words");

    for (talk, read) in [(in_the_terminal, Some(vec![0, 2])), (with_own_words, None)] {
        let (card, request) = asked_as_recorded(&mut rig, talk).await;
        let (request_id, ..) = asked(&card);
        rig.bus.publish_reply(UserReply::Question {
            session_id: rig.session.id,
            request_id,
            answer: QuestionAnswer::Skipped,
        });
        assert_eq!(request.await.unwrap(), (204, String::new()));
        told(&mut rig, "PostToolUse", talk[2].body.clone()).await;
        let settled = rig.row(card.id);
        let first = read.as_ref().map(|_| QuestionAnswer::Chosen { index: 0 });
        assert_eq!(asked(&settled).2, first.or(Some(QuestionAnswer::Skipped)));
        assert_eq!(picked(&settled), read.or(Some(Vec::new())));
        assert_eq!(settled.settled_by(), Some(Settled::Elsewhere));
    }

    let (card, request) = asked_as_recorded(&mut rig, from_a_hook).await;
    let (request_id, ..) = asked(&card);
    rig.bus.publish_reply(several(&rig, &request_id, &[1, 0]));
    let (status, body) = request.await.unwrap();
    assert_eq!(status, 200, "{body}");
    let answer: Value = serde_json::from_str(&body).unwrap();
    let sent = &answer["hookSpecificOutput"]["decision"]["updatedInput"];
    assert_eq!(sent["answers"]["Which checks?"], said(from_a_hook));
    assert_eq!(
        sent["questions"],
        from_a_hook[1].body["tool_input"]["questions"]
    );
    told(&mut rig, "PostToolUse", from_a_hook[2].body.clone()).await;
    let settled = rig.row(card.id);
    assert_eq!(picked(&settled), Some(vec![0, 1]));
    assert_eq!(settled.settled_by(), Some(Settled::Here));
}
