use ade_core::{
    Ended, GateStatus, Proof, SessionId, Stage, Tone, TraceEvent, TraceKind, TracePayload,
    WhichChecks,
};
use ade_words::{Tongue, here};
use chrono::{DateTime, Utc};
use std::path::{Path, PathBuf};

fn at(second: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(1_800_000_000 + second, 0).unwrap()
}

fn event(second: i64, kind: TraceKind, payload: TracePayload) -> TraceEvent {
    TraceEvent::new(SessionId::new(), Stage::Direct, "claude", kind, "row")
        .with_payload(payload)
        .with_timestamps(at(second), Some(at(second)))
}

fn edit(second: i64, path: &str) -> TraceEvent {
    let payload = TracePayload::FileEdit {
        path: path.to_owned(),
        added: 3,
        removed: 1,
        diff: String::new(),
    };
    event(second, TraceKind::FileEdit, payload)
}

fn check(second: i64, name: &str, ended: Ended) -> TraceEvent {
    let payload = TracePayload::Gate {
        check: name.to_owned(),
        command: format!("make {name}"),
        status: match ended {
            Ended::Passed => GateStatus::Passed,
            Ended::LeftOut | Ended::Stopped => GateStatus::NotRun,
            _ => GateStatus::Failed,
        },
        output: String::new(),
        ended: Some(ended),
    };
    event(second, TraceKind::GateCheck, payload)
}

fn ran(second: i64, command: &str, code: i32) -> TraceEvent {
    printed(second, command, code, "")
}

fn printed(second: i64, command: &str, code: i32, output: &str) -> TraceEvent {
    let payload = TracePayload::Command {
        command: command.to_owned(),
        exit_code: Some(code),
        output: output.to_owned(),
    };
    event(second, TraceKind::Command, payload)
}

fn looked(second: i64, action: &str) -> TraceEvent {
    let payload = TracePayload::Device {
        platform: "android".to_owned(),
        action: action.to_owned(),
        detail: "The sum is shown".to_owned(),
        capture: None,
    };
    event(second, TraceKind::DeviceAction, payload)
}

fn proof(events: &[TraceEvent]) -> Proof {
    let mut proof = Proof::begins(SessionId::new(), "Add coupons", at(0));
    events.iter().for_each(|event| proof.hear(event));
    proof
}

fn told(proof: &Proof, tongue: Tongue) -> (Tone, String) {
    let _here = here(tongue);
    let evidence = proof.evidence().expect("something changed");
    (evidence.tone, evidence.line)
}

const NO_TESTS: &str = "running 0 tests\n\ntest result: ok. 0 passed; 0 failed; 9 filtered out";

struct Case {
    events: Vec<TraceEvent>,
    tone: Tone,
    en: &'static str,
    ru: &'static str,
}

fn cases() -> Vec<Case> {
    let missing = || Ended::NotStarted("No such file or directory (os error 2)".to_owned());
    let case = |events, tone, en, ru| Case {
        events,
        tone,
        en,
        ru,
    };
    vec![
        case(
            vec![
                edit(1, "a.rs"),
                check(2, "tests", Ended::Passed),
                check(3, "analyze", Ended::Passed),
            ],
            Tone::Proven,
            "Tests and analyze passed. Nothing changed since.",
            "Тесты и analyze прошли. После них ничего не менялось.",
        ),
        case(
            vec![
                edit(1, "a.dart"),
                check(2, "tests", Ended::Passed),
                looked(3, "check_passed"),
            ],
            Tone::Proven,
            "Tests passed. Seen on a device.",
            "Тесты прошли. Проверено на устройстве.",
        ),
        case(
            vec![edit(1, "a.dart"), check(2, "tests", Ended::Passed)],
            Tone::Open,
            "Tests passed. The screen was not looked at.",
            "Тесты прошли. Экран не смотрели.",
        ),
        case(
            vec![check(1, "tests", Ended::Passed), edit(2, "a.rs")],
            Tone::Open,
            "Not checked since the last change. Before it: Tests passed.",
            "После последней правки не проверено. До неё: Тесты прошли.",
        ),
        case(
            vec![edit(1, "a.rs")],
            Tone::Open,
            "Not checked. Nothing ran after the last change.",
            "Не проверено. После правок ничего не запускали.",
        ),
        case(
            vec![edit(1, "a.rs"), looked(2, "check_passed")],
            Tone::Open,
            "No checks ran. It was seen on a device.",
            "Проверок не было. Посмотрели на устройстве.",
        ),
        case(
            vec![edit(1, "a.rs"), check(2, "tests", missing())],
            Tone::Unable,
            "Could not check. Tests did not start: the program was not found.",
            "Не удалось проверить. Тесты не запустились: программа не найдена.",
        ),
        case(
            vec![edit(1, "a.rs"), check(2, "tests", Ended::TooLong(600))],
            Tone::Unable,
            "Could not check. Tests took longer than 10 minutes.",
            "Не удалось проверить. Тесты шли дольше 10 минут.",
        ),
        case(
            vec![edit(1, "a.rs"), check(2, "tests", Ended::Stopped)],
            Tone::Unable,
            "Checks stopped.",
            "Проверки остановлены.",
        ),
        case(
            vec![
                edit(1, "a.rs"),
                check(2, "tests", Ended::Failed),
                check(3, "analyze", Ended::Passed),
            ],
            Tone::Failed,
            "Tests failed. Analyze passed.",
            "Тесты не прошли. Analyze: прошло.",
        ),
        case(
            vec![edit(1, "a.rs"), looked(2, "check_failed")],
            Tone::Failed,
            "It did not work on a device.",
            "На устройстве не работает.",
        ),
        case(
            vec![
                edit(1, "a.rs"),
                ran(2, "cargo test", 0),
                ran(3, "cargo clippy", 0),
            ],
            Tone::Proven,
            "Tests and code check passed. Nothing changed since.",
            "Тесты и проверка кода прошли. После них ничего не менялось.",
        ),
        case(
            vec![edit(1, "a.rs"), ran(2, "cargo test -p shop", 0)],
            Tone::Open,
            "Some tests passed. The rest was not run.",
            "Часть тестов прошла. Остальное не запускали.",
        ),
        case(
            vec![edit(1, "a.rs"), ran(2, "cargo clippy -p shop", 0)],
            Tone::Open,
            "Part of the code check passed. The rest was not run.",
            "Часть проверки кода: прошло. Остальное не запускали.",
        ),
        case(
            vec![
                edit(1, "a.rs"),
                ran(2, "cargo test one_name", 0),
                ran(3, "cargo test", 0),
            ],
            Tone::Proven,
            "Tests passed. Nothing changed since.",
            "Тесты прошли. После них ничего не менялось.",
        ),
        case(
            vec![edit(1, "a.rs"), printed(2, "cargo test nme", 0, NO_TESTS)],
            Tone::Unable,
            "Could not check. Not a single test ran.",
            "Не удалось проверить. Ни один тест не запустился.",
        ),
        case(
            vec![
                edit(1, "a.rs"),
                printed(2, "cargo test nme", 0, NO_TESTS),
                ran(3, "cargo test name", 0),
            ],
            Tone::Open,
            "Some tests passed. The rest was not run.",
            "Часть тестов прошла. Остальное не запускали.",
        ),
        case(
            vec![
                edit(1, "a.rs"),
                ran(2, "cargo test", 0),
                edit(3, "a.rs"),
                ran(4, "cargo clippy", 0),
            ],
            Tone::Open,
            "Code check passed. Not run since the last change: tests.",
            "Проверка кода: прошло. После последней правки не запускали: тесты.",
        ),
        case(
            vec![
                edit(1, "a.rs"),
                ran(2, "cargo test a", 101),
                edit(3, "a.rs"),
                ran(4, "cargo test", 0),
            ],
            Tone::Proven,
            "Tests passed. Nothing changed since.",
            "Тесты прошли. После них ничего не менялось.",
        ),
        case(
            vec![
                edit(1, "a.rs"),
                ran(2, "cargo test", 101),
                edit(3, "a.rs"),
                ran(4, "cargo test a", 0),
            ],
            Tone::Open,
            "Some tests passed. Not run since the last change: tests.",
            "Часть тестов прошла. После последней правки не запускали: тесты.",
        ),
        case(
            vec![
                edit(1, "a.rs"),
                ran(2, "cargo test", 101),
                ran(3, "cargo test a", 0),
            ],
            Tone::Failed,
            "Tests failed. Some tests passed.",
            "Тесты не прошли. Часть тестов прошла.",
        ),
        case(
            vec![
                edit(1, "a.rs"),
                ran(2, "npm test", 1),
                edit(3, "a.rs"),
                ran(4, "cargo test", 0),
            ],
            Tone::Failed,
            "Npm test failed. Tests passed.",
            "Npm test: не прошло. Тесты прошли.",
        ),
        case(
            vec![
                edit(1, "a.rs"),
                ran(2, "npm test", 0),
                edit(3, "a.rs"),
                ran(4, "cargo test", 0),
            ],
            Tone::Open,
            "Tests passed. Not run since the last change: npm test.",
            "Тесты прошли. После последней правки не запускали: npm test.",
        ),
        case(
            vec![edit(1, "a.rs"), ran(2, "cargo test", 127)],
            Tone::Unable,
            "Could not check. Tests did not start: the program was not found.",
            "Не удалось проверить. Тесты не запустились: программа не найдена.",
        ),
    ]
}

#[test]
fn every_turn_has_one_line_of_proof() {
    for case in cases() {
        let proof = proof(&case.events);
        let wanted = (case.tone, case.en.to_owned());
        assert_eq!(told(&proof, Tongue::English), wanted);
        assert_eq!(told(&proof, Tongue::Russian).1, case.ru);
    }
}

#[test]
fn what_did_not_pass_is_never_called_passed() {
    for case in cases() {
        let proof = proof(&case.events);
        let (tone, line) = told(&proof, Tongue::English);
        assert_eq!(tone == Tone::Proven, proof.is_proven(), "{line}");
        let holds = |check: &&ade_core::ProvenCheck| check.passed && !check.is_outdated;
        let some_hold = proof.checks.iter().chain(&proof.ran).any(|it| holds(&it));
        let first = line.split(". ").next().unwrap_or_default();
        let says_passed = first.contains("passed");
        assert!(!says_passed || some_hold, "{line}");
        let mut all = proof.checks.iter().chain(&proof.ran);
        let some_whole = all.any(|it| holds(&it) && !it.is_part);
        let says_all = says_passed && first.starts_with("Tests");
        assert!(!says_all || some_whole, "{line}");
    }
}

#[test]
fn a_row_names_the_checks_and_never_a_typed_command() {
    let _english = here(Tongue::English);
    let holds = |events: &[TraceEvent]| proof(events).which_hold();
    let fell = |events: &[TraceEvent]| proof(events).which_fell();
    let edited = || edit(1, "a.rs");
    let one = |name: &str| Some(WhichChecks::One(name.to_owned()));
    let tests = || check(2, "tests", Ended::Passed);
    assert_eq!(holds(&[edited(), tests()]), Some(WhichChecks::Tests));
    assert_eq!(
        holds(&[edited(), ran(2, "cargo test", 0)]),
        Some(WhichChecks::Tests),
        "the agent ran them itself"
    );
    assert_eq!(
        holds(&[edited(), check(2, "lint", Ended::Passed)]),
        one("lint")
    );
    assert_eq!(
        holds(&[edited(), tests(), check(3, "lint", Ended::Passed)]),
        Some(WhichChecks::Several)
    );
    assert_eq!(holds(&[edited()]), None);
    let red = ran(2, "cargo test", 101);
    assert_eq!(fell(&[edited(), red]), Some(WhichChecks::Tests));
    assert_eq!(fell(&[edited(), tests()]), None);
}

#[test]
fn another_session_in_the_folder_leaves_the_proof_open() {
    let mut proof = proof(&[edit(1, "a.rs"), check(2, "tests", Ended::Passed)]);
    proof.shared = true;
    let line = "Tests passed. Another session worked here too.".to_owned();
    assert_eq!(told(&proof, Tongue::English), (Tone::Open, line));
}

#[test]
fn a_turn_without_changes_needs_no_proof() {
    assert_eq!(proof(&[ran(1, "cargo test", 0)]).evidence(), None);
}

#[test]
fn a_proof_of_an_earlier_version_reads_the_same_way() {
    let proof = proof(&[edit(1, "a.rs"), check(2, "tests", Ended::Failed)]);
    let mut written = serde_json::to_value(&proof).unwrap();
    written["checks"][0]
        .as_object_mut()
        .unwrap()
        .remove("ended");
    let read: Proof = serde_json::from_value(written).unwrap();
    assert_eq!(read.evidence(), proof.evidence());
}

#[test]
fn a_run_inside_a_folder_of_the_project_is_a_part_of_it() {
    let line = |stands: Option<&str>, commands: &[&str]| {
        let proof = Proof::begins(SessionId::new(), "Add coupons", at(0));
        let mut proof = proof.works_in(Path::new("/work/shop"), stands.map(PathBuf::from));
        proof.hear(&edit(1, "a.rs"));
        for (command, second) in commands.iter().zip(2..) {
            proof.hear(&ran(second, command, 0));
        }
        told(&proof, Tongue::English).1
    };
    let all = "Tests passed. Nothing changed since.";
    let part = "Some tests passed. The rest was not run.";
    assert_eq!(line(None, &["cargo test"]), all);
    assert_eq!(line(None, &["cd /work/shop && cargo test"]), all);
    assert!(line(None, &["cd api && cargo test"]).ends_with("The rest was not run."));
    assert_eq!(line(None, &["cd api", "cargo test"]), part);
    assert_eq!(line(Some("/work/shop/api"), &["cargo test"]), part);
    assert_eq!(line(Some("/work/shop/api"), &["cd ..", "cargo test"]), all);
    assert_eq!(line(Some("/tmp"), &["cargo test"]), all);
}

#[test]
fn a_run_in_one_folder_does_not_answer_for_another() {
    let proof = Proof::begins(SessionId::new(), "Add coupons", at(0));
    let mut proof = proof.works_in(Path::new("/work/shop"), None);
    proof.hear(&edit(1, "a.rs"));
    proof.hear(&ran(2, "cargo test", 101));
    proof.hear(&ran(3, "cd api", 0));
    proof.hear(&ran(4, "cargo test", 0));
    let (tone, line) = told(&proof, Tongue::English);
    assert_eq!(tone, Tone::Failed, "{line}");
}

#[test]
fn a_check_of_the_project_without_a_single_test_did_not_pass() {
    let payload = TracePayload::Gate {
        check: "tests".to_owned(),
        command: "cargo test".to_owned(),
        status: GateStatus::Passed,
        output: NO_TESTS.to_owned(),
        ended: Some(Ended::Passed),
    };
    let proof = proof(&[edit(1, "a.rs"), event(2, TraceKind::GateCheck, payload)]);
    let line = "Could not check. Not a single test ran.".to_owned();
    assert_eq!(told(&proof, Tongue::English), (Tone::Unable, line));
}
