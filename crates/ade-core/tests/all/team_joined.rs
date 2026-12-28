use ade_core::{EventId, Joined, Store, ToolStatus, TraceEvent, TraceKind, TracePayload};
use rusqlite::Connection;
use serde_json::json;

use crate::common::turn::{Turn, by};

fn launch(turn: &mut Turn, input: serde_json::Value, said: &str) -> TraceEvent {
    turn.event(TraceKind::Subagent, "Port one")
        .with_payload(TracePayload::Tool {
            tool: "Agent".to_owned(),
            input,
            output: Some(said.to_owned()),
            status: ToolStatus::Completed,
        })
}

fn apart(agent: &str) -> String {
    json!({ "isAsync": true, "status": "async_launched", "agentId": agent }).to_string()
}

fn report(turn: &mut Turn, under: EventId, agent: &str, kind: &str) -> TraceEvent {
    let report = turn
        .event(TraceKind::Subagent, "Subagent reported back")
        .with_payload(TracePayload::Report {
            agent: Some(agent.to_owned()),
            text: "Ported.".to_owned(),
            under: None,
            toll: None,
        });
    let mut report = by(under, report);
    kind.clone_into(&mut report.agent);
    report
}

fn joined(agent: &str, launch: EventId, kind: &str, name: Option<&str>) -> Joined {
    Joined {
        agent: agent.to_owned(),
        launch,
        kind: kind.to_owned(),
        name: name.map(str::to_owned),
    }
}

#[test]
fn who_joined_is_read_from_a_history_that_was_closed_and_opened_again() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let mut turn = Turn::new();
    let named = json!({ "description": "Port one", "subagent_type": "porter", "name": "docs" });
    let went_apart = launch(&mut turn, named, &apart("a1"));
    let waited_for = launch(&mut turn, json!({ "description": "Port two" }), "Ported.");
    let told = report(&mut turn, waited_for.id, "a2", "general-purpose");
    let mut elsewhere = Turn::new();
    let of_another_chat = launch(&mut elsewhere, json!({}), &apart("a9"));
    {
        let store = Store::open(&file).unwrap();
        for row in [&went_apart, &waited_for, &told, &of_another_chat] {
            store.upsert_trace_event(row).unwrap();
        }
    }

    let found = Store::open(&file).unwrap().joined(turn.session).unwrap();

    let expected = [
        joined("a1", went_apart.id, "porter", Some("docs")),
        joined("a2", waited_for.id, "general-purpose", None),
    ];
    assert_eq!(found, expected);
}

#[test]
fn the_launch_that_names_an_agent_is_believed_over_where_its_report_stood() {
    let mut turn = Turn::new();
    let made_up = EventId::new();
    let early = report(&mut turn, made_up, "a1", "subagent");
    let alone = Joined::among([&early]);
    assert_eq!(alone, [joined("a1", made_up, "subagent", None)]);

    let told = launch(
        &mut turn,
        json!({ "description": "Port one" }),
        &apart("a1"),
    );
    let late = report(&mut turn, made_up, "a1", "subagent");
    let found = Joined::among([&early, &told, &late]);
    assert_eq!(found, [joined("a1", told.id, "general-purpose", None)]);
}

#[test]
fn an_id_an_agent_only_quotes_in_its_answer_ties_nobody_to_the_launch() {
    let mut turn = Turn::new();
    let quoted = r#"The answer of the tool was {"agentId":"a7"}."#;
    let waited_for = launch(&mut turn, json!({ "description": "Read it" }), quoted);
    assert_eq!(Joined::among([&waited_for]), []);
}

#[test]
fn a_row_this_usta_cannot_read_hides_nobody() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("usta.db");
    let mut turn = Turn::new();
    let went_apart = launch(
        &mut turn,
        json!({ "description": "Port one" }),
        &apart("a1"),
    );
    let of_tomorrow = report(&mut turn, went_apart.id, "a1", "general-purpose");
    let store = Store::open(&file).unwrap();
    store.upsert_trace_event(&went_apart).unwrap();
    store.upsert_trace_event(&of_tomorrow).unwrap();
    let changed = Connection::open(&file).unwrap().execute(
        "UPDATE trace_events SET payload = ?2 WHERE id = ?1",
        (
            of_tomorrow.id.to_string(),
            r#"{"type":"a_kind_of_tomorrow","agent":"a1"}"#,
        ),
    );
    assert_eq!(changed.unwrap(), 1);

    let found = store.joined(turn.session).unwrap();

    assert_eq!(
        found,
        [joined("a1", went_apart.id, "general-purpose", None)]
    );
}
