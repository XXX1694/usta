use std::sync::Arc;

use ade_core::{
    Asked, AskedKind, PermissionDecision, QuestionAnswer, SessionId, Stage, TaskSession, TraceKind,
    TracePayload,
};

use super::*;
use crate::lamp::Waits;

fn card(session: SessionId, payload: TracePayload) -> TraceEvent {
    let asks = TraceKind::Permission;
    TraceEvent::new(session, Stage::Direct, "claude", asks, "").with_payload(payload)
}

fn request(number: &str, command: &str) -> TraceEvent {
    card(
        SessionId::new(),
        TracePayload::Permission {
            request_id: number.to_owned(),
            tool: "Bash".to_owned(),
            detail: command.to_owned(),
            asked: Some(Asked::new(AskedKind::Command, command)),
            decision: None,
            settled: None,
        },
    )
}

fn question(number: &str, question: &str, options: &[&str]) -> TraceEvent {
    card(
        SessionId::new(),
        TracePayload::Question {
            request_id: number.to_owned(),
            question: question.to_owned(),
            options: options.iter().map(|option| (*option).to_owned()).collect(),
            several: None,
            answer: None,
            about: Vec::new(),
            settled: None,
        },
    )
}

fn allowed(card: &TraceEvent, number: &str) -> UserReply {
    UserReply::Permission {
        session_id: card.session_id,
        request_id: number.to_owned(),
        decision: PermissionDecision::AllowOnce,
        reason: None,
    }
}

fn roll_of(cards: &[&TraceEvent]) -> Roll {
    let waits = cards.iter().map(|card| {
        let mut session = TaskSession::new("Totals", "", "/work/shop");
        session.id = card.session_id;
        Waits {
            session: Arc::new(session),
            card: Some(Arc::new(TraceEvent::clone(card))),
        }
    });
    Roll {
        waits: waits.collect(),
        ..Roll::default()
    }
}

#[test]
fn a_command_is_offered_only_when_it_is_read_whole_in_three_lines() {
    let short = Offer::of(&request("r1", "npm install left-pad")).unwrap();
    assert_eq!(short.read, ["npm install left-pad"]);
    let said: Vec<&Answer> = short.answers.iter().map(|(said, _)| said).collect();
    assert_eq!(said, [&Answer::Allow, &Answer::Deny]);

    let words = format!("frobnicate {}", "harbour ".repeat(25));
    let three = Offer::of(&request("r1", &words)).unwrap();
    assert_eq!(three.read.len(), MOST_LINES);
    assert!(three.read.iter().all(|line| line.chars().count() <= WIDEST));
    assert_eq!(three.read.join(" "), words.trim());
    let four = format!("frobnicate {}", "harbour ".repeat(26));
    assert_eq!(Offer::of(&request("r1", &four)), None, "four lines");

    let widest = format!("frobnicate{}", "e".repeat(WIDEST - 10));
    assert_eq!(Offer::of(&request("r1", &widest)).unwrap().read, [widest]);
    let one_word = format!("frobnicate{}", "e".repeat(WIDEST - 9));
    assert_eq!(
        Offer::of(&request("r1", &one_word)),
        None,
        "one word that no line of the menu holds"
    );
    let two_commands = "frobnicate --all\nfrobnicate --more";
    assert_eq!(Offer::of(&request("r1", two_commands)), None);
    assert_eq!(Offer::of(&request("r1", "rm -rf build")), None);
}

#[test]
fn a_question_is_offered_with_answers_of_one_line_each() {
    let short = Offer::of(&question("q1", "Which port?", &["3000", "80  80"])).unwrap();
    assert_eq!(
        short.read,
        Vec::<String>::new(),
        "it stands beside its name"
    );
    let said: Vec<&Answer> = short.answers.iter().map(|(said, _)| said).collect();
    let (first, second) = ("3000".to_owned(), "80 80".to_owned());
    assert_eq!(said, [&Answer::Option(first), &Answer::Option(second)]);

    let long = "Which of the ports that the harbour keeps open shall the yard take now?";
    assert!(long.chars().count() > LONGEST_PHRASE);
    let asked = Offer::of(&question("q1", long, &["3000"])).unwrap();
    assert_eq!(asked.read, [long]);

    let wide = "a port ".repeat(12);
    assert!(wide.trim().chars().count() > WIDEST);
    assert_eq!(Offer::of(&question("q1", "Which port?", &[&wide])), None);
    let endless = "port".repeat(25);
    assert_eq!(Offer::of(&question("q1", "Which port?", &[&endless])), None);
}

#[test]
fn a_question_that_needs_a_fourth_line_of_the_menu_is_only_opened() {
    let asked = |times: usize| format!("Which {}port?", "harbour ".repeat(times));
    let three = Offer::of(&question("q1", &asked(25), &["3000"])).unwrap();
    assert_eq!(three.read.len(), MOST_LINES);
    assert_eq!(three.read.join(" "), asked(25));
    let four = question("q1", &asked(27), &["3000"]);
    assert!(OnePress::of(&four).is_some(), "Home reads it whole");
    assert_eq!(Offer::of(&four), None, "the menu would show its end only");
}

#[test]
fn the_roll_takes_only_an_answer_its_menu_offers() {
    let (asks, edits) = (request("r1", "make harbour"), request("r2", "rm -rf build"));
    let chooses = question("q1", "Which port?", &["3000", "8080"]);
    let unnamed = request("r3", "make harbour");
    let roll = roll_of(&[&asks, &edits, &chooses]);
    assert_eq!(roll.takes(&allowed(&asks, "r1")), Ok(()));
    assert_eq!(roll.takes(&allowed(&unnamed, "r3")), Err(NOT_IN_THE_MENU));
    assert_eq!(roll.takes(&allowed(&edits, "r2")), Err(NO_ANSWER_THERE));
    assert_eq!(roll.takes(&allowed(&chooses, "q1")), Err(NOT_OFFERED));
    let of_another = allowed(&unnamed, "r1");
    assert_eq!(roll.takes(&of_another), Err(NOT_OFFERED), "another session");
    let chosen = |index| UserReply::Question {
        session_id: chooses.session_id,
        request_id: "q1".to_owned(),
        answer: QuestionAnswer::Chosen { index },
    };
    assert_eq!(roll.takes(&chosen(1)), Ok(()));
    assert_eq!(roll.takes(&chosen(2)), Err(NOT_OFFERED));
    let trusts = UserReply::TrustsTheText {
        session_id: asks.session_id,
    };
    assert_eq!(roll.takes(&trusts), Err(NO_ANSWER));

    let mut without_words = roll_of(&[&asks]);
    without_words.waits[0].card = None;
    assert_eq!(
        without_words.takes(&allowed(&asks, "r1")),
        Err(NOT_IN_THE_MENU),
        "a card that came without its words"
    );
}
