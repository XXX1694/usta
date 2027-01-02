use ade_core::{PermissionDecision, QuestionAnswer};

use super::*;

fn answered(payload: TracePayload, at: i64) -> Arc<TraceEvent> {
    let kind = match payload {
        TracePayload::Question { .. } => TraceKind::Question,
        _ => TraceKind::Permission,
    };
    let mut event = TraceEvent::new(SessionId::new(), Stage::Implementer, "claude", kind, "asks")
        .with_payload(payload);
    event.started_at = DateTime::from_timestamp(at, 0).unwrap();
    Arc::new(event)
}

fn decided(decision: PermissionDecision, at: i64) -> Arc<TraceEvent> {
    let asked = TracePayload::Permission {
        request_id: "seed".to_owned(),
        tool: "Bash".to_owned(),
        detail: "npm run seed".to_owned(),
        asked: None,
        decision: Some(decision),
        settled: None,
    };
    answered(asked, at)
}

#[test]
fn what_the_agent_answers_to_a_refusal_or_to_an_answer_describes_no_commit() {
    let question = TracePayload::Question {
        request_id: "gifts".to_owned(),
        question: "Should the gifts count too?".to_owned(),
        options: vec!["Yes".to_owned(), "No".to_owned()],
        about: Vec::new(),
        several: None,
        answer: Some(QuestionAnswer::Chosen { index: 1 }),
        settled: None,
    };
    for (name, asked, reply) in [
        (
            "refused",
            decided(PermissionDecision::Deny, 13),
            "Понял, обойдусь без этого.",
        ),
        (
            "answered",
            answered(question, 13),
            "The gifts stay out of the count.",
        ),
    ] {
        let edit = [
            told(TraceKind::Prompt, "Count the items", 10),
            told(TraceKind::FileEdit, "cart.js", 11),
        ];
        let tail = [asked, told(TraceKind::Message, reply, 14)];
        let silent = Timeline::from_events(edit.iter().chain(&tail).cloned());
        let harbor = work(HARBOR, HARBOR);
        let turn = to_commit(turns_since(silent.items(), None), &CART, &harbor).unwrap();
        assert!(turn.answered.is_none() && turn.was_turned, "{name}");
        let said = told(TraceKind::Message, "The cart counts each item once.", 12);
        let told_before = edit.into_iter().chain([said]).chain(tail);
        let (described, _) = commit_of(&Timeline::from_events(told_before), &CART).unwrap();
        let wanted = Some("The cart counts each item once");
        assert_eq!(described.as_deref(), wanted, "{name}");
    }
}

#[test]
fn a_request_that_was_allowed_or_came_before_the_edits_changes_nothing() {
    for (decision, asked_at) in [
        (PermissionDecision::AllowOnce, 13),
        (PermissionDecision::Deny, 11),
    ] {
        let talk = Timeline::from_events([
            told(TraceKind::Prompt, "Count the items", 10),
            decided(decision, asked_at),
            told(TraceKind::FileEdit, "cart.js", 12),
            told(TraceKind::Message, "The cart counts each item once.", 14),
        ]);
        let harbor = work(HARBOR, HARBOR);
        let turn = to_commit(turns_since(talk.items(), None), &CART, &harbor).unwrap();
        assert_eq!(turn.answered, Some("The cart counts each item once."));
        assert!(!turn.was_turned);
    }
}
