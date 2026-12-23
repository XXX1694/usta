#![allow(clippy::unwrap_used, clippy::expect_used)]

use ade_core::{GateStatus, Proof, SessionId, Stage, TraceEvent, TraceKind, TracePayload};
use chrono::{DateTime, TimeDelta, Utc};

fn at(second: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(1_790_000_000, 0).unwrap() + TimeDelta::seconds(second)
}

fn event(from: i64, to: i64, kind: TraceKind, payload: TracePayload) -> TraceEvent {
    TraceEvent::new(SessionId::new(), Stage::Direct, "claude", kind, "row")
        .with_payload(payload)
        .with_timestamps(at(from), Some(at(to)))
}

fn edit(second: i64, path: &str) -> TraceEvent {
    let payload = TracePayload::FileEdit {
        path: path.to_owned(),
        added: 2,
        removed: 1,
        diff: String::new(),
    };
    event(second, second, TraceKind::FileEdit, payload)
}

fn gate(from: i64, to: i64, status: GateStatus) -> TraceEvent {
    let payload = TracePayload::Gate {
        check: "tests".to_owned(),
        command: "make tests".to_owned(),
        status,
        output: String::new(),
    };
    event(from, to, TraceKind::GateCheck, payload)
}

fn seen(second: i64) -> TraceEvent {
    let payload = TracePayload::Device {
        platform: "web".to_owned(),
        action: "check_passed".to_owned(),
        detail: "The total is right".to_owned(),
        capture: None,
    };
    event(second, second, TraceKind::DeviceAction, payload)
}

fn lasting(from: i64, to: i64, command: &str, exit_code: Option<i32>) -> TraceEvent {
    let payload = TracePayload::Command {
        command: command.to_owned(),
        exit_code,
        output: String::new(),
    };
    event(from, to, TraceKind::Command, payload)
}

fn ran(second: i64, command: &str, exit_code: i32) -> TraceEvent {
    lasting(second, second, command, Some(exit_code))
}

fn is_proven(events: &[TraceEvent]) -> bool {
    let mut proof = Proof::begins(SessionId::new(), "Add coupons", at(0));
    events.iter().for_each(|event| proof.hear(event));
    proof.is_proven()
}

fn proven_by(command: &str) -> bool {
    is_proven(&[edit(1, "a.rs"), ran(2, command, 0)])
}

fn still_proven_after(command: &str) -> bool {
    is_proven(&[edit(1, "a.rs"), ran(2, "cargo test", 0), ran(3, command, 0)])
}

fn all(commands: &[&str], wanted: bool, of: impl Fn(&str) -> bool) {
    let wrong: Vec<&&str> = commands.iter().filter(|it| of(it) != wanted).collect();
    assert!(wrong.is_empty(), "wanted {wanted} for {wrong:?}");
}

#[test]
fn a_result_hidden_by_a_pipe_proves_nothing() {
    let commands = [
        "cargo test 2>&1 | tail -4",
        "python3 -m unittest 2>&1 | grep -c ok",
        "npm test | tee log.txt",
    ];
    all(&commands, false, proven_by);
}

#[test]
fn a_result_hidden_by_what_follows_proves_nothing() {
    let commands = [
        "cargo test; echo done",
        "cargo test\necho done",
        "cargo test || true",
        "cargo test &",
        "! cargo test",
    ];
    all(&commands, false, proven_by);
}

#[test]
fn a_check_that_is_only_mentioned_proves_nothing() {
    let commands = [
        "echo 'run cargo test'",
        "grep -rn 'npm test' docs",
        "true # && cargo test",
        "cat tests/pytest.ini",
        "git commit -m 'make cargo test pass'",
    ];
    all(&commands, false, proven_by);
}

#[test]
fn a_check_among_other_steps_still_proves() {
    let commands = [
        "cargo test -p shop",
        "cd app && CI=1 npm test && git status",
        "ls; python3 -m unittest",
        "npm test 2>&1",
        "npm test &&\n  npm run lint",
        "pytest -k 'a; b | c'",
        "cargo test > /tmp/log 2>&1",
    ];
    all(&commands, true, proven_by);
}

#[test]
fn a_runner_that_checks_nothing_proves_nothing() {
    let commands = [
        "npx tsc --version",
        "cargo test -- --list",
        "cargo test --no-run",
        "pytest --collect-only",
        "npx jest --listTests",
        "cargo test --help",
    ];
    all(&commands, false, proven_by);
}

#[test]
fn a_short_flag_is_read_as_its_runner_reads_it() {
    all(
        &["npx tsc -v", "npx eslint -v", "npx jest -v", "mypy -V src"],
        false,
        proven_by,
    );
    all(
        &["pytest -v", "go test -v ./...", "python3 -m unittest -v"],
        true,
        proven_by,
    );
}

#[test]
fn a_check_under_way_while_a_file_changed_proves_nothing() {
    let over = |check: TraceEvent| is_proven(&[edit(1, "a.rs"), edit(3, "a.rs"), check]);
    assert!(!over(lasting(2, 5, "cargo test", Some(0))));
    assert!(!over(gate(2, 5, GateStatus::Passed)));
    assert!(over(lasting(4, 5, "cargo test", Some(0))));
    assert!(over(gate(4, 5, GateStatus::Passed)));
}

#[test]
fn a_command_that_may_have_written_files_is_a_change() {
    let commands = [
        "python3 generate.py",
        "sed -i '' s/a/b/ src/a.rs",
        "echo 'pub fn a() {}' > src/a.rs",
        "find . -name '*.orig' -delete",
        "git checkout src/a.rs",
        "cat <<'EOF' > src/a.rs\nEOF",
        "npm test && ./generate.sh",
        "grep a b | tee c",
        "ls | xargs rm",
    ];
    all(&commands, false, still_proven_after);
}

#[test]
fn a_check_that_rewrites_files_is_a_change() {
    let commands = [
        "npm run lint -- --fix",
        "cargo clippy --fix",
        "npx jest -u",
        "ruff check --fix",
    ];
    all(&commands, false, still_proven_after);
}

#[test]
fn a_command_that_plainly_reads_is_no_change() {
    let commands = [
        "ls -la && cat src/a.rs | head -5 2>/dev/null",
        "find . -name '*.rs' | wc -l",
        "sed -n '1,20p' src/a.rs; grep -rn 'a > b' src",
        "git --no-pager diff --stat && git log --oneline -3",
        "git status --short",
    ];
    all(&commands, true, still_proven_after);
}

#[test]
fn a_slow_command_that_ends_after_the_check_is_a_change() {
    assert!(!is_proven(&[
        edit(1, "a.rs"),
        lasting(3, 4, "cargo test", Some(0)),
        lasting(2, 6, "python3 generate.py", Some(0)),
    ]));
    assert!(!is_proven(&[
        edit(1, "a.rs"),
        ran(2, "cargo test", 0),
        lasting(3, 3, "python3 generate.py", None),
    ]));
}

#[test]
fn a_failed_check_stays_open_until_the_same_one_passes() {
    let after = |more: &[TraceEvent]| {
        let mut events = vec![
            edit(1, "a.rs"),
            ran(2, "cargo clippy", 0),
            ran(3, "npm test", 1),
        ];
        events.extend_from_slice(more);
        is_proven(&events)
    };
    assert!(!after(&[]));
    assert!(!after(&[ran(4, "npm run lint", 0)]));
    assert!(after(&[ran(4, "npm test", 0)]));
}

#[test]
fn a_look_at_the_screen_before_the_last_change_does_not_count() {
    let looked = |second| {
        is_proven(&[
            edit(1, "page.html"),
            seen(second),
            edit(3, "page.html"),
            gate(4, 5, GateStatus::Passed),
        ])
    };
    assert!(!looked(2));
    assert!(is_proven(&[
        edit(1, "page.html"),
        gate(2, 3, GateStatus::Passed),
        seen(4),
    ]));
}

#[test]
fn a_command_that_was_not_allowed_never_ran() {
    let refused = |command: &str| {
        let payload = TracePayload::Command {
            command: command.to_owned(),
            exit_code: Some(1),
            output: "Not allowed".to_owned(),
        };
        event(3, 3, TraceKind::Command, payload)
    };
    for command in ["npm test", "rm -r src"] {
        let events = [edit(1, "a.rs"), ran(2, "cargo test", 0), refused(command)];
        assert!(is_proven(&events), "{command}");
    }
}
