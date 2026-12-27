use ade_core::{Picks, QuestionAnswer, SessionId, Stage, TraceEvent, TraceKind, TracePayload};
use serde::Deserialize;
use serde_json::json;

#[derive(Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum AnswerBefore {
    Chosen { index: usize },
    Skipped,
}

#[derive(Debug, Deserialize)]
struct QuestionBefore {
    request_id: String,
    options: Vec<String>,
    answer: Option<AnswerBefore>,
}

fn asked(several: Option<Picks>, answer: Option<QuestionAnswer>) -> TraceEvent {
    let options = ["Lint", "Tests", "Docs"];
    TraceEvent::new(
        SessionId::new(),
        Stage::Planner,
        "Planner",
        TraceKind::Question,
        "Which checks?",
    )
    .with_payload(TracePayload::Question {
        request_id: "question:checks".to_owned(),
        question: "Which checks?".to_owned(),
        options: options.map(str::to_owned).to_vec(),
        about: Vec::new(),
        several,
        answer,
        settled: None,
    })
}

fn answered_with(places: &[usize]) -> TraceEvent {
    let picks: Picks = places.iter().copied().collect();
    let first = picks.first().map(|index| QuestionAnswer::Chosen { index });
    asked(Some(picks), first)
}

#[test]
fn several_answers_are_kept_beside_an_answer_the_version_before_reads() {
    let row = answered_with(&[2, 0, 2]);

    let kept = serde_json::to_value(&row).unwrap();

    assert_eq!(kept["payload"]["several"], json!([0, 2]));
    assert_eq!(
        kept["payload"]["answer"],
        json!({ "chosen": { "index": 0 } })
    );
    assert_eq!(
        serde_json::from_value::<TraceEvent>(kept.clone()).unwrap(),
        row
    );
    let before: QuestionBefore = serde_json::from_value(kept["payload"].clone()).unwrap();
    assert_eq!(before.answer, Some(AnswerBefore::Chosen { index: 0 }));
    assert_eq!(
        (before.request_id.as_str(), before.options.len()),
        ("question:checks", 3)
    );
}

#[test]
fn the_version_before_reads_such_a_question_open_and_skipped_too() {
    for (row, read) in [
        (asked(Some(Picks::default()), None), None),
        (
            asked(Some(Picks::default()), Some(QuestionAnswer::Skipped)),
            Some(AnswerBefore::Skipped),
        ),
    ] {
        let kept = serde_json::to_value(&row).unwrap();
        assert_eq!(kept["payload"]["several"], json!([]));
        let before: QuestionBefore = serde_json::from_value(kept["payload"].clone()).unwrap();
        assert_eq!(before.answer, read);
    }
}

#[test]
fn a_question_kept_before_several_answers_were_known_takes_one() {
    let mut kept = serde_json::to_value(asked(None, None)).unwrap();
    assert_eq!(kept["payload"].get("several"), None);
    kept["payload"].as_object_mut().unwrap().remove("several");

    let row: TraceEvent = serde_json::from_value(kept).unwrap();

    assert!(matches!(
        row.payload,
        TracePayload::Question { several: None, .. }
    ));
}

#[test]
fn a_pick_is_taken_back_by_the_same_press_and_a_far_place_is_not_taken() {
    let picks = Picks::default().toggled(1).toggled(3);
    assert_eq!(picks.indices().collect::<Vec<_>>(), [1, 3]);
    assert_eq!(picks.first(), Some(1));
    assert_eq!(
        picks.named(&["Lint", "Tests", "Docs", "Types"]),
        Some(vec!["Tests", "Types"])
    );
    assert_eq!(picks.named(&["Lint"]), None, "a place that is not there");
    assert!(picks.toggled(1).toggled(3).is_empty());
    assert_eq!(picks.toggled(Picks::MOST), picks);
    assert!(!picks.has(Picks::MOST));
}
