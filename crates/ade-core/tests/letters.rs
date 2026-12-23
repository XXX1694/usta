#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use ade_core::{
    Delivery, EventId, Letter, RowKind, SubagentState, TimelineItem, Toll, TraceEvent, TraceKind,
    TracePayload,
};
use serde_json::json;

use common::turn::{Turn, by};

fn letter(turn: &mut Turn, to: &str, delivery: Delivery) -> TraceEvent {
    turn.event(TraceKind::Letter, "Ask about calc.py")
        .with_payload(TracePayload::Letter {
            to: to.to_owned(),
            member: None,
            text: "What does add do?".to_owned(),
            delivery,
        })
}

#[test]
fn what_the_tool_answered_says_how_the_message_travelled() {
    let read = |response| Delivery::of(&response);
    assert_eq!(
        read(json!({ "success": true, "message": "Resuming agent docs", "resumedAgentId": "a7" })),
        Delivery::Woke
    );
    assert_eq!(
        read(json!({ "success": true, "queuedForAgent": true, "pin": { "id": "a7" } })),
        Delivery::Queued
    );
    assert_eq!(read(json!({ "success": true })), Delivery::Arrived);
    assert_eq!(
        read(json!({ "success": false, "message": "No agent named 'docs' is reachable.\nCheck" })),
        Delivery::lost("No agent named 'docs' is reachable.")
    );
    assert!(read(json!({ "success": false })).is_lost());
    assert_eq!(read(json!("a shape of a later version")), Delivery::Unknown);
}

#[test]
fn a_message_is_one_row_of_the_chat_that_names_its_addressee() {
    let mut turn = Turn::new();
    let step = turn.read("a.rs");
    turn.push(step);
    for (to, delivery, said) in [
        ("docs", Delivery::Queued, "Wrote to docs"),
        ("a24a500e1e8ca457c", Delivery::Woke, "Wrote to an agent"),
        ("main", Delivery::Arrived, "Wrote to the main agent"),
        ("qa", Delivery::lost("Nobody"), "Did not reach qa"),
    ] {
        let event = letter(&mut turn, to, delivery);
        turn.push(event);
        let TimelineItem::Row(row) = turn.timeline.items().last().unwrap() else {
            panic!("a message is a row");
        };
        assert_eq!((row.kind(), row.is_merged()), (RowKind::Letter, false));
        assert_eq!(row.label().text, said);
        assert_eq!(row.label().note.as_deref(), Some("Ask about calc.py"));
        assert_eq!(row.failed(), to == "qa");
    }
}

#[test]
fn a_message_and_a_report_survive_the_store() {
    let mut turn = Turn::new();
    let (under, member) = (EventId::new(), EventId::new());
    let mut sent = letter(&mut turn, "docs", Delivery::lost("Nobody"));
    if let TracePayload::Letter { member: to, .. } = &mut sent.payload {
        *to = Some(member);
    }
    let report = by(
        member,
        turn.event(TraceKind::Subagent, "Subagent reported back"),
    )
    .with_payload(TracePayload::Report {
        agent: Some("a7".to_owned()),
        text: "Done.".to_owned(),
        under: Some(under),
        toll: Some(Toll {
            tokens: 67_164,
            tools: 3,
            milliseconds: 4_711,
        }),
    });
    for event in [sent, report] {
        let text = serde_json::to_string(&event).unwrap();
        assert_eq!(serde_json::from_str::<TraceEvent>(&text).unwrap(), event);
    }
    let bare: TracePayload = serde_json::from_value(json!({
        "type": "report", "text": "Done.",
    }))
    .unwrap();
    assert!(matches!(
        bare,
        TracePayload::Report {
            toll: None,
            under: None,
            ..
        }
    ));
}

#[test]
fn a_report_with_its_cost_ends_the_subagent_in_the_chat() {
    let mut turn = Turn::new();
    let launch = turn.apart("Add sub");
    let id = launch.id;
    turn.push(launch);
    assert_eq!(
        turn.subagent(0).agent_id(),
        Some("a1"),
        "the launch names it"
    );
    let report = turn.report(id, "Subagent reported back", "");
    let report = report.with_payload(TracePayload::Report {
        agent: Some("a1".to_owned()),
        text: "Added sub.".to_owned(),
        under: None,
        toll: None,
    });
    turn.push(report);
    assert_eq!(turn.subagent(0).state(), SubagentState::Done);
    assert_eq!(turn.subagent(0).report().unwrap().1, "Added sub.");
}

#[test]
fn only_a_message_is_read_as_a_letter() {
    let mut turn = Turn::new();
    let step = turn.read("a.rs");
    assert_eq!(Letter::of(&step), None);
    let report = turn.report(step.id, "Subagent reported back", "Done.");
    assert_eq!(Letter::of(&report), None);
}
