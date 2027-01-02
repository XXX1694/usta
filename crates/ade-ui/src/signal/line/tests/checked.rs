use super::*;
use crate::evidence::tests::proof;
use crate::signal::Turn;

const CODE: &str = "src/cart.rs";

fn told(session: &TaskSession, proof: &ade_core::Proof, turn: Turn) -> (Sign, String) {
    let around = Around {
        is_open: true,
        judged: Judged::of(proof).map(Into::into),
        turn,
        ..Around::default()
    };
    let line = line(session, &around, noon());
    (line.sign, line.text.unwrap_or_default())
}

fn done() -> TaskSession {
    let mut session = session().with_agent_status(AgentStatus::ReadyForReview);
    session.does(Told::Finished);
    session
}

fn edited() -> Turn {
    Turn {
        files: Files::Edited,
        ..Turn::default()
    }
}

#[test]
fn a_row_says_what_the_changes_say() {
    let mut fell = proof(CODE, true, false);
    fell.checks[0].passed = false;
    fell.checks[0].ended = Some(ade_core::Ended::Failed);
    for (proof, sign, words, russian) in [
        (
            proof(CODE, true, false),
            Sign::Ready,
            "Ready, tests passed",
            "Готово, тесты прошли",
        ),
        (
            proof(CODE, true, true),
            Sign::Ready,
            "Finished, not checked",
            "Закончено, не проверено",
        ),
        (
            proof(CODE, false, false),
            Sign::Ready,
            "Finished, not checked",
            "Закончено, не проверено",
        ),
        (fell, Sign::Failed, "Tests failed", "Тесты не прошли"),
    ] {
        let said = |tongue| said_in(tongue, || told(&done(), &proof, edited()));
        assert_eq!(said(Tongue::English), (sign, words.to_owned()));
        assert_eq!(said(Tongue::Russian), (sign, russian.to_owned()));
    }
}

#[test]
fn a_stop_and_a_work_of_the_agent_go_before_the_checks() {
    let _english = ade_words::here(Tongue::English);
    let proof = proof(CODE, true, false);
    let mut stopped = done();
    stopped.does(Told::Interrupted);
    assert_eq!(told(&stopped, &proof, edited()).0, Sign::Stopped);
    let mut works = session();
    works.goes_back_to(Told::SearchingTheProject, noon());
    assert_eq!(told(&works, &proof, edited()).0, Sign::Works(Toil::Reads));
}

#[test]
fn an_answer_after_the_commit_is_not_the_work_before_it() {
    let _english = ade_words::here(Tongue::English);
    let untouched = Turn {
        files: Files::Untouched,
        ..Turn::default()
    };
    let said = told(&done(), &proof(CODE, true, false), untouched);
    assert_eq!(said.0, Sign::Answered);
}

#[test]
fn a_change_made_by_a_command_belongs_to_the_turn_that_proved_it() {
    let _english = ade_words::here(Tongue::English);
    let of = |is_proven_anew: bool| {
        let around = Around {
            is_open: true,
            is_clean: true,
            is_proven_anew,
            judged: Judged::of(&proof(CODE, true, false)).map(Into::into),
            turn: Turn {
                files: Files::Untouched,
                has_run_something: true,
                ..Turn::default()
            },
            ..Around::default()
        };
        line(&done(), &around, noon()).text.unwrap_or_default()
    };
    assert_eq!(of(true), "Ready, tests passed", "a script wrote the files");
    assert_eq!(
        of(false),
        "Answered, no files changed",
        "a look around after the commit"
    );
}

#[test]
fn checked_work_that_nobody_sent_is_called_so() {
    let _english = ade_words::here(Tongue::English);
    let told = |is_checked: bool| {
        let around = Around {
            is_open: true,
            is_unsent: true,
            judged: Judged::of(&proof(CODE, is_checked, false)).map(Into::into),
            turn: edited(),
            ..Around::default()
        };
        let line = line(&done(), &around, noon());
        (
            line.text.unwrap_or_default(),
            line.proof.unwrap_or_default(),
        )
    };
    let words = |text: &str, proof: &str| (text.to_owned(), proof.to_owned());
    assert_eq!(told(true), words("Ready, not sent", "Not sent"));
    assert_eq!(told(false), words("Finished, not checked", "Not checked"));
}
