#![allow(clippy::unwrap_used, clippy::expect_used)]

use ade_core::{GateStatus, Proof, SessionId, Stage, TraceEvent, TraceKind, TracePayload};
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
