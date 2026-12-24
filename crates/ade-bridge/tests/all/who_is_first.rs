use ade_core::{AgentStatus, QuestionAnswer, TracePayload, UserReply};
use serde_json::Value;

use crate::support::{fixture, pending_card, rig};

#[tokio::test(flavor = "multi_thread")]
async fn a_recorded_question_goes_to_whoever_answers_first() {
    let mut rig = rig().await;
    let (session, mut asked) = (rig.session.id, 0);
    for step in fixture("questions.jsonl") {
        let is_question = step.route == "ask" && step.event == "PermissionRequest";
        if !is_question {
            assert!(matches!(
                rig.send(&rig.path(&step), &step.body.to_string()).await.0,
                200 | 204
            ));
            continue;
        }
        let request = rig.hold(&step.event, step.body.clone());
        let card = rig.until("the question", pending_card).await;
        asked += 1;
        if asked > 1 {
            request.abort();
            continue;
        }
        rig.bus.publish_reply(UserReply::Question {
            session_id: session,
            request_id: card,
            answer: QuestionAnswer::Chosen { index: 1 },
        });
        let (status, said) = request.await.unwrap();
        assert_eq!(status, 200);
        let said: Value = serde_json::from_str(&said).unwrap();
        let decision = &said["hookSpecificOutput"]["decision"];
        assert_eq!(decision["behavior"], "allow");
        assert_eq!(
            decision["updatedInput"]["answers"]["Tea or coffee?"],
            "Coffee"
        );
        assert!(decision["updatedInput"]["questions"].is_array());
    }
    rig.quiet().await;
    let answers: Vec<(Vec<String>, Option<QuestionAnswer>)> = rig
        .rows()
        .into_iter()
        .filter_map(|row| match row.payload {
            TracePayload::Question {
                options, answer, ..
            } => Some((options, answer)),
            _ => None,
        })
        .collect();
    let named = |options: &[&str]| options.iter().map(|name| (*name).to_owned()).collect();
    assert_eq!(
        answers,
        [
            (
                named(&["Tea", "Coffee"]),
                Some(QuestionAnswer::Chosen { index: 1 })
            ),
            (
                named(&["File", "Keychain", "Cloud"]),
                Some(QuestionAnswer::Chosen { index: 1 })
            ),
            (named(&["Oslo", "Riga"]), Some(QuestionAnswer::Skipped)),
        ]
    );
    assert_eq!(rig.latest_session().agent_status, AgentStatus::Idle);
}
