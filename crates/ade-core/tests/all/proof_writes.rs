use ade_core::{GateStatus, Proof, SessionId, Stage, TraceEvent, TraceKind, TracePayload};
use chrono::{DateTime, TimeDelta, Utc};

fn at(second: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(1_790_000_000, 0).unwrap() + TimeDelta::seconds(second)
}

fn proof(checks: &[TraceEvent]) -> Proof {
    let mut proof = Proof::begins(SessionId::new(), "Add coupons", at(0));
    checks.iter().for_each(|check| proof.hear(check));
    proof
}

fn runs(from: i64, to: i64, run: &str) -> TraceEvent {
    let payload = TracePayload::Gate {
        check: run.to_owned(),
        command: run.to_owned(),
        status: GateStatus::Passed,
        output: String::new(),
        ended: None,
    };
    let kind = TraceKind::GateCheck;
    TraceEvent::new(SessionId::new(), Stage::Direct, "claude", kind, "row")
        .with_payload(payload)
        .with_timestamps(at(from), Some(at(to)))
}

#[test]
fn a_file_that_was_there_is_theirs_only_while_a_check_that_writes_runs() {
    let mut proof = proof(&[
        runs(10, 12, "cargo fmt"),
        runs(13, 20, "cargo test"),
        runs(21, 23, "npx eslint . --fix"),
    ]);
    for (second, theirs) in [
        (9, false),
        (10, true),
        (12, true),
        (13, false),
        (15, false),
        (20, false),
        (22, true),
        (24, false),
    ] {
        assert_eq!(
            proof.is_written_by_its_checks(at(second), None),
            theirs,
            "{second}"
        );
    }
    proof.shared = true;
    assert!(
        !proof.is_written_by_its_checks(at(11), None),
        "another agent worked in the same folder"
    );
    proof.shared = false;
    proof.may_have_changed(at(30));
    assert!(
        !proof.is_written_by_its_checks(at(11), None),
        "they are over"
    );
}

#[test]
fn only_a_check_known_to_write_answers_for_a_file_that_was_there() {
    for (command, writes) in [
        ("cargo fmt --all", true),
        ("npx prettier --write src", true),
        ("npx jest -u", true),
        ("cd app && dart format .", true),
        ("dart format . && flutter test", false),
        ("npx eslint --fix . && npm test", false),
        ("dart format --output=none .", false),
        ("npm test", false),
        ("./gradlew test", false),
        ("bundle exec rspec", false),
        ("composer test", false),
        ("python manage.py test", false),
        ("bin/rails test", false),
        ("npm run check", false),
        ("./scripts/check.sh", false),
        ("python -u run_tests.py", false),
    ] {
        let proof = proof(&[runs(10, 20, command)]);
        let theirs = proof.is_written_by_its_checks(at(15), None);
        assert_eq!(theirs, writes, "{command}");
    }
}

#[test]
fn a_file_that_came_while_the_checks_ran_is_theirs() {
    let proof = proof(&[runs(10, 12, "cargo clippy"), runs(13, 20, "cargo test")]);
    for (second, came, theirs) in [
        (15, 15, true),
        (15, 11, true),
        (15, 9, false),
        (24, 24, false),
    ] {
        assert_eq!(
            proof.is_written_by_its_checks(at(second), Some(at(came))),
            theirs,
            "{second}, came at {came}"
        );
    }
}
