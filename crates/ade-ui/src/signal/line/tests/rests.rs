use super::*;
use crate::signal::Turn;

fn after_a_turn(status: AgentStatus, turn: Turn, is_clean: bool) -> (Sign, String) {
    let mut session = session();
    session.agent_status = status;
    session.does(Told::Finished);
    let around = Around {
        is_open: true,
        turn,
        is_clean,
        ..Around::default()
    };
    let line = line(&session, &around, noon());
    (line.sign, line.text.unwrap_or_default())
}

#[test]
fn work_that_was_not_committed_stays_ready_after_a_word_of_thanks() {
    let thanked = |gate: GateStatus, holds_its_work: bool| {
        let mut session = session().with_gate_status(gate);
        session.agent_status = AgentStatus::Idle;
        session.does(Told::Finished);
        let turn = Turn {
            files: Files::Untouched,
            ..Turn::default()
        };
        let around = Around {
            is_open: true,
            is_clean: !holds_its_work,
            holds_its_work,
            turn,
            ..Around::default()
        };
        let line = line(&session, &around, noon());
        (line.sign, line.text.unwrap_or_default(), line.proof)
    };
    let told = |sign, text: &str, proof: Option<&str>| {
        let proof = proof.map(str::to_owned);
        (sign, text.to_owned(), proof)
    };
    let answered = "Answered, no files changed";
    assert_eq!(
        thanked(GateStatus::Passed, true),
        told(Sign::Ready, "Ready, checks passed", Some("Checks passed"))
    );
    assert_eq!(
        thanked(GateStatus::NotRun, true),
        told(Sign::Ready, "Finished, not checked", Some("Not checked"))
    );
    assert_eq!(
        thanked(GateStatus::NotRun, false),
        told(Sign::Answered, answered, None)
    );
}

#[test]
fn a_row_says_nothing_about_files_that_usta_does_not_know() {
    let turn = |files, has_run_something| Turn {
        files,
        has_run_something,
        ..Turn::default()
    };
    let (idle, ready) = (AgentStatus::Idle, AgentStatus::ReadyForReview);
    let answered = "Answered, no files changed";
    let (edited, finished) = ("Finished, not checked", "Finished");
    for (status, turn, is_clean, sign, words) in [
        (
            idle,
            turn(Files::Untouched, false),
            false,
            Sign::Answered,
            answered,
        ),
        (
            idle,
            turn(Files::Untouched, true),
            true,
            Sign::Answered,
            answered,
        ),
        (
            idle,
            turn(Files::Untouched, true),
            false,
            Sign::Answered,
            finished,
        ),
        (idle, turn(Files::Edited, true), true, Sign::Ready, edited),
        (
            ready,
            turn(Files::Edited, false),
            false,
            Sign::Ready,
            edited,
        ),
        (
            ready,
            turn(Files::Untouched, true),
            false,
            Sign::Ready,
            finished,
        ),
        (
            ready,
            turn(Files::Untouched, false),
            false,
            Sign::Answered,
            answered,
        ),
        (
            idle,
            turn(Files::Unknown, false),
            true,
            Sign::Answered,
            finished,
        ),
        (
            ready,
            turn(Files::Unknown, false),
            false,
            Sign::Ready,
            finished,
        ),
    ] {
        let told = after_a_turn(status, turn.clone(), is_clean);
        assert_eq!(
            told,
            (sign, words.to_owned()),
            "{status:?} {turn:?} {is_clean}"
        );
    }
}

#[test]
fn an_answer_that_ends_with_a_question_waits_for_the_person() {
    let after = |files: Files, gate: GateStatus, passed: &[&str]| {
        let mut session = session().with_gate_status(gate);
        session.agent_status = AgentStatus::ReadyForReview;
        session.does(Told::Finished);
        let turn = Turn {
            files,
            ends_with_a_question: true,
            passed: passed.iter().map(|name| (*name).to_owned()).collect(),
            ..Turn::default()
        };
        let around = Around {
            is_open: true,
            turn,
            ..Around::default()
        };
        let line = line(&session, &around, noon());
        assert_eq!(line.proof.is_none(), line.sign == Sign::NeedsYou);
        (line.sign, line.text.unwrap_or_default())
    };
    let asks = (Sign::NeedsYou, "Asks you".to_owned());
    assert_eq!(after(Files::Untouched, GateStatus::NotRun, &[]), asks);
    assert_eq!(after(Files::Edited, GateStatus::NotRun, &[]), asks);
    assert_eq!(
        after(Files::Edited, GateStatus::Passed, &["test"]),
        (Sign::Ready, "Ready, tests passed".to_owned()),
        "a word of courtesy after work that is proven"
    );
}
