use ade_core::{Picks, QuestionAnswer, SessionId, Stage, TraceEvent, TraceKind, TracePayload};
use serde_json::json;

fn asked(many: bool, answer: Option<QuestionAnswer>) -> TraceEvent {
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
        many,
        answer,
        settled: None,
    })
}

#[test]
fn several_answers_are_kept_as_the_list_of_their_places() {
    let picks: Picks = [2, 0, 2].into_iter().collect();
    let row = asked(true, Some(QuestionAnswer::Several { picks }));

    let kept = serde_json::to_value(&row).unwrap();

    assert_eq!(kept["payload"]["many"], json!(true));
    assert_eq!(
        kept["payload"]["answer"],
        json!({ "several": { "picks": [0, 2] } })
    );
    assert_eq!(serde_json::from_value::<TraceEvent>(kept).unwrap(), row);
    assert_eq!(
        picks.named(&["Lint", "Tests", "Docs"]),
        Some(vec!["Lint", "Docs"])
    );
    assert_eq!(picks.named(&["Lint"]), None, "a place that is not there");
}

#[test]
fn a_question_kept_before_several_answers_were_known_takes_one() {
    let mut kept = serde_json::to_value(asked(false, None)).unwrap();
    assert_eq!(kept["payload"].get("many"), None);
    kept["payload"].as_object_mut().unwrap().remove("many");

    let row: TraceEvent = serde_json::from_value(kept).unwrap();

    assert!(matches!(
        row.payload,
        TracePayload::Question { many: false, .. }
    ));
}

#[test]
fn a_pick_is_taken_back_by_the_same_press_and_a_far_place_is_not_taken() {
    let picks = Picks::default().toggled(1).toggled(3);
    assert_eq!(picks.indices().collect::<Vec<_>>(), [1, 3]);
    assert!(picks.toggled(1).toggled(3).is_empty());
    assert_eq!(picks.toggled(Picks::MOST), picks);
    assert!(!picks.has(Picks::MOST));
}
