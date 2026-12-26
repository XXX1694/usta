use ade_core::{
    GateStatus, Proof, ProvenCheck, SessionId, Stage, TraceEvent, TraceKind, TracePayload,
    leaves_the_proof_as_it_was,
};
use chrono::{DateTime, TimeDelta, Utc};

fn at(second: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(1_790_000_000, 0).unwrap() + TimeDelta::seconds(second)
}

fn event(second: i64, kind: TraceKind, payload: TracePayload) -> TraceEvent {
    TraceEvent::new(SessionId::new(), Stage::Direct, "claude", kind, "row")
        .with_payload(payload)
        .with_timestamps(at(second), Some(at(second)))
}

fn edit(second: i64, path: &str) -> TraceEvent {
    let payload = TracePayload::FileEdit {
        path: path.to_owned(),
        added: 2,
        removed: 1,
        diff: String::new(),
    };
    event(second, TraceKind::FileEdit, payload)
}

fn gate(second: i64, name: &str, status: GateStatus) -> TraceEvent {
    let payload = TracePayload::Gate {
        check: name.to_owned(),
        command: format!("make {name}"),
        status,
        output: String::new(),
        ended: None,
    };
    event(second, TraceKind::GateCheck, payload)
}

fn device(second: i64, action: &str, detail: &str, capture: Option<&str>) -> TraceEvent {
    let payload = TracePayload::Device {
        platform: "web".to_owned(),
        action: action.to_owned(),
        detail: detail.to_owned(),
        capture: capture.map(str::to_owned),
    };
    event(second, TraceKind::DeviceAction, payload)
}

fn lasting(from: i64, to: i64, event: TraceEvent) -> TraceEvent {
    event.with_timestamps(at(from), Some(at(to)))
}

fn command(second: i64, command: &str, exit_code: Option<i32>) -> TraceEvent {
    let payload = TracePayload::Command {
        command: command.to_owned(),
        exit_code,
        output: String::new(),
    };
    event(second, TraceKind::Command, payload)
}

fn passed(second: i64, run: &str) -> TraceEvent {
    command(second, run, Some(0))
}

fn failed(second: i64, run: &str) -> TraceEvent {
    command(second, run, Some(1))
}

fn proof(events: &[TraceEvent]) -> Proof {
    let mut proof = Proof::begins(SessionId::new(), "Add coupons", at(0));
    events.iter().for_each(|event| proof.hear(event));
    proof
}

#[test]
fn a_change_checked_after_it_was_made_is_proven() {
    let proof = proof(&[
        edit(1, "src/cart.rs"),
        gate(2, "tests", GateStatus::Failed),
        edit(3, "src/cart.rs"),
        gate(4, "tests", GateStatus::Running),
        gate(5, "tests", GateStatus::Passed),
    ]);
    assert!(proof.is_proven(), "{:?}", proof.unproven());
    assert_eq!((proof.changes.len(), proof.changes[0].added), (1, 4));
    assert_eq!(proof.checks.len(), 1);
}

#[test]
fn what_nobody_checked_is_said() {
    let late = proof(&[
        edit(1, "src/cart.rs"),
        gate(2, "tests", GateStatus::Passed),
        edit(3, "src/cart.rs"),
    ]);
    assert_eq!(
        late.unproven(),
        ["No check has passed since the last change"]
    );
    let failing = proof(&[edit(1, "a.rs"), gate(2, "tests", GateStatus::Failed)]);
    assert_eq!(failing.unproven(), ["The check tests fails"]);
    let unseen = proof(&[edit(1, "page.html"), gate(2, "tests", GateStatus::Passed)]);
    assert_eq!(unseen.unproven().len(), 1);
    let looked = [
        edit(1, "page.html"),
        gate(2, "tests", GateStatus::Passed),
        device(
            3,
            "check_passed",
            "The total follows the nights",
            Some("/c/1.png"),
        ),
    ];
    assert!(proof(&looked).is_proven());
    let answer = proof(&[]);
    assert!(answer.is_proven() && !answer.says_something());
}

#[test]
fn the_page_tells_the_facts_and_nothing_empty() {
    let mut proof = proof(&[
        edit(1, "page.html"),
        gate(2, "tests", GateStatus::Passed),
        device(3, "tap", "Pressed Book", None),
        device(
            4,
            "check_failed",
            "The phone is asked for",
            Some("/c d/2.png"),
        ),
    ]);
    proof.ends(Some("The form works.\nMore words".to_owned()));
    let page = proof.markdown();
    for part in [
        "# Add coupons",
        "> The form works. More words",
        "- `page.html` +2 −1",
        "- tests: `make tests` passed",
        "- The phone is asked for failed ([picture](</c d/2.png>))",
        "## Not proven",
        "Seen to fail on the device: The phone is asked for",
    ] {
        assert!(page.contains(part), "{part} is missing in {page}");
    }
    assert!(!page.contains("Run by the agent") && !page.contains("Pressed Book"));
}

const UNCHECKED: &str = "No check has passed since the last change";

#[test]
fn a_check_under_way_while_a_file_changed_proves_nothing() {
    let under_way = |check: TraceEvent| {
        proof(&[edit(1, "a.rs"), edit(3, "a.rs"), lasting(2, 5, check)]).unproven()
    };
    assert_eq!(under_way(passed(5, "cargo test")), [UNCHECKED]);
    assert_eq!(under_way(gate(5, "tests", GateStatus::Passed)), [UNCHECKED]);
    let slow_change = proof(&[
        edit(1, "a.rs"),
        lasting(3, 4, passed(4, "cargo test")),
        lasting(2, 6, passed(6, "python3 generate.py")),
    ]);
    assert_eq!(slow_change.unproven(), [UNCHECKED]);
    let after = [edit(1, "a.rs"), lasting(1, 5, passed(5, "cargo test"))];
    assert!(proof(&after).is_proven());
}

#[test]
fn a_command_that_may_have_written_files_counts_as_a_change() {
    let after_a_check =
        |last: TraceEvent| proof(&[edit(1, "a.rs"), passed(2, "cargo test"), last]).unproven();
    for run in [
        "python3 generate.py",
        "sed -i '' s/a/b/ src/a.rs",
        "echo 'pub fn a() {}' > src/a.rs",
        "find . -name '*.orig' -delete",
        "git checkout src/a.rs",
        "cat <<'EOF' > src/a.rs\nEOF",
        "echo \"it is",
        "npm run lint -- --fix",
        "npm test && ./generate.sh",
    ] {
        assert_eq!(after_a_check(passed(3, run)), [UNCHECKED], "{run}");
        assert_eq!(
            after_a_check(command(3, run, None)),
            [UNCHECKED],
            "{run} without a result"
        );
    }
    let mut helper = passed(3, "python3 generate.py");
    helper.agent_id = Some("a0000000000000001".to_owned());
    assert_eq!(after_a_check(helper), [UNCHECKED]);
    for run in [
        "ls -la && cat src/a.rs | head -5 2>/dev/null",
        "find . -name '*.rs' | wc -l",
        "sed -n '1,20p' src/a.rs; grep -rn 'a > b' src",
        "git --no-pager diff --stat && git log --oneline -3",
        "node --version",
        "cargo clippy 2>&1",
    ] {
        let open = after_a_check(passed(3, run));
        assert!(open.is_empty(), "{run}: {open:?}");
    }
}

#[test]
fn a_check_behind_a_change_in_the_same_command_holds() {
    let own = |run: &str| {
        let run = lasting(2, 9, passed(9, run));
        proof(&[edit(1, "a.rs"), run]).is_proven()
    };
    assert!(own("./generate.sh && cargo test"));
    assert!(own("./generate.sh\ncargo test"));
    assert!(!own("cargo test && ./generate.sh"));
    assert!(!own("./generate.sh & cargo test"));
}

#[test]
fn a_look_at_the_device_before_the_last_change_does_not_count() {
    let seen = |second| device(second, "check_passed", "The total is right", None);
    let tests = |second| gate(second, "tests", GateStatus::Passed);
    let early = proof(&[
        edit(1, "page.html"),
        seen(2),
        edit(3, "page.html"),
        tests(4),
    ]);
    assert_eq!(early.unproven().len(), 1, "{:?}", early.unproven());
    assert_eq!(early.seen[0].at, at(2));
    assert!(early.unproven()[0].contains("on a device"));
    let late = proof(&[
        edit(1, "page.html"),
        seen(2),
        edit(3, "page.html"),
        tests(4),
        seen(5),
    ]);
    assert!(late.is_proven(), "{:?}", late.unproven());
}

#[test]
fn a_failed_run_stays_open_until_the_same_command_passes() {
    let after = |more: &[TraceEvent]| {
        let mut events = vec![
            edit(1, "a.rs"),
            passed(2, "cargo clippy"),
            failed(3, "npm test"),
        ];
        events.extend_from_slice(more);
        proof(&events).unproven()
    };
    assert_eq!(after(&[]), ["`npm test` failed"]);
    assert_eq!(after(&[passed(4, "npm run lint")]), ["`npm test` failed"]);
    assert!(after(&[passed(4, "npm  test 2>&1")]).is_empty());
    assert!(after(&[passed(4, "npm test && npm run lint")]).is_empty());

    let chain = "npm test && npm run lint";
    let broken = proof(&[edit(1, "a.rs"), failed(2, chain)]);
    assert_eq!(broken.unproven(), [format!("`{chain}` failed")]);
    assert!(broken.markdown().contains(&format!("- `{chain}` failed")));
    let mended = proof(&[edit(1, "a.rs"), failed(2, chain), passed(3, chain)]);
    assert!(mended.is_proven(), "{:?}", mended.unproven());
    assert_eq!(mended.ran.len(), 2);

    let elsewhere = proof(&[
        edit(1, "a.rs"),
        failed(2, "cd web && npm test"),
        passed(3, "cd api && npm test"),
    ]);
    assert_eq!(elsewhere.unproven(), ["`cd web && npm test` failed"]);
}

#[test]
fn a_command_that_was_not_allowed_neither_failed_nor_changed_anything() {
    let refused = |run: &str| {
        let payload = TracePayload::Command {
            command: run.to_owned(),
            exit_code: Some(1),
            output: "Not allowed".to_owned(),
        };
        event(3, TraceKind::Command, payload)
    };
    for run in ["npm test", "rm -r src"] {
        let events = [edit(1, "a.rs"), passed(2, "cargo test"), refused(run)];
        assert!(proof(&events).is_proven(), "{run}");
    }
}

#[test]
fn a_check_that_was_not_run_again_holds_until_something_changes() {
    let row = |second| {
        let payload = TracePayload::Gate {
            check: "tests".to_owned(),
            command: "make tests".to_owned(),
            status: GateStatus::Passed,
            output: ProvenCheck::not_run_again("tests"),
            ended: None,
        };
        event(second, TraceKind::GateCheck, payload)
    };
    let held = proof(&[edit(1, "a.rs"), row(2)]);
    assert!(held.is_proven(), "{:?}", held.unproven());
    let page = held.markdown();
    assert!(
        page.contains("`make tests` passed earlier, not run again"),
        "{page}"
    );
    let changed = proof(&[edit(1, "a.rs"), row(2), edit(3, "a.rs")]);
    assert_eq!(changed.unproven(), [UNCHECKED]);
    assert!(!proof(&[row(1)]).says_something());

    let ran_here = proof(&[
        edit(1, "a.rs"),
        gate(2, "tests", GateStatus::Passed),
        row(3),
    ]);
    assert!(ran_here.markdown().contains("`make tests` passed\n"));
}

#[test]
fn work_of_another_session_in_the_same_folder_is_said() {
    let mut shared = proof(&[edit(1, "a.rs"), gate(2, "tests", GateStatus::Passed)]);
    shared.shared = true;
    assert_eq!(
        shared.unproven(),
        ["Another session worked in this folder at the same time, its changes may be counted here"]
    );
    let mut answer = proof(&[]);
    answer.shared = true;
    assert!(answer.is_proven());
}

#[test]
fn only_a_command_that_may_write_takes_a_proof_back() {
    for (run, code, leaves) in [
        ("ls -la", 0, true),
        ("ls nowhere", 1, true),
        ("git log -1 && cat README.md", 0, true),
        ("cargo test", 0, true),
        ("cargo test", 101, false),
        ("sed -i '' s/a/b/ a.rs", 0, false),
        ("npm install", 0, false),
        ("cat a.rs > b.rs", 0, false),
    ] {
        let event = command(1, run, Some(code));
        assert_eq!(leaves_the_proof_as_it_was(&event), leaves, "{run} {code}");
    }
    assert!(!leaves_the_proof_as_it_was(&edit(1, "a.rs")));
}

#[test]
fn a_file_written_while_the_checks_ran_is_theirs() {
    let mut proof = proof(&[
        edit(1, "src/cart.rs"),
        lasting(10, 12, gate(12, "lint", GateStatus::Passed)),
        lasting(12, 20, gate(20, "tests", GateStatus::Passed)),
    ]);
    for (second, theirs) in [(9, false), (10, true), (15, true), (20, true), (21, false)] {
        assert_eq!(
            proof.is_written_by_its_checks(at(second)),
            theirs,
            "{second}"
        );
    }
    proof.shared = true;
    assert!(
        !proof.is_written_by_its_checks(at(15)),
        "another agent worked in the same folder"
    );
    proof.shared = false;
    proof.may_have_changed(at(30));
    assert!(!proof.is_written_by_its_checks(at(15)), "they are over");
}
