#![cfg(unix)]

use std::collections::BTreeMap;

use ade_core::{EventId, TraceEvent, TraceKind, TracePayload, WordKind};
use serde_json::{Value, json};

use crate::support::team::{launch, launched, note, picture, stopped};
use crate::support::{Rig, by, hook, rig};

const AGENTS: usize = 80;

type Named = (String, String);

async fn hears(rig: &Rig, event: &str, extra: Value) {
    let (status, _) = rig
        .send(&format!("/notify/{event}"), &hook(event, extra))
        .await;
    assert_eq!(status, 204);
}

async fn crowd() -> (Rig, Vec<Named>) {
    let mut rig = rig().await;
    let asked = json!({ "prompt": "Port it" });
    hears(&rig, "UserPromptSubmit", asked).await;
    let names: Vec<Named> = (0..AGENTS)
        .map(|number| (format!("a{number:016x}"), format!("toolu_{number}")))
        .collect();
    for (agent, call) in &names {
        let task = json!({ "description": format!("Port {call}"), "run_in_background": true });
        hears(&rig, "PreToolUse", launch(call, task.clone())).await;
        hears(&rig, "PostToolUse", launched(call, task, agent)).await;
        hears(&rig, "SubagentStart", by(agent, json!({}))).await;
    }
    for (agent, call) in &names {
        let said = stopped(&format!("Ported {call}."));
        hears(&rig, "SubagentStop", by(agent, said)).await;
    }
    rig.quiet().await;
    (rig, names)
}

async fn notes(rig: &mut Rig, names: &[Named], edits: impl Fn(String) -> String) {
    for (agent, call) in names {
        let prompt = edits(note(agent, call, 1_000));
        hears(rig, "UserPromptSubmit", json!({ "prompt": prompt })).await;
    }
    rig.quiet().await;
}

fn reports(rig: &Rig) -> BTreeMap<EventId, TraceEvent> {
    let rows = rig.rows().into_iter();
    let reports = rows.filter(|row| {
        row.kind == TraceKind::Subagent && matches!(row.payload, TracePayload::Report { .. })
    });
    reports.map(|row| (row.id, row)).collect()
}

fn text_of(row: &TraceEvent) -> &str {
    match &row.payload {
        TracePayload::Report { text, .. } => text,
        _ => "",
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_report_is_told_once_however_late_its_cost_comes() {
    let (mut rig, names) = crowd().await;
    let before = reports(&rig);
    assert_eq!(before.len(), AGENTS);

    notes(&mut rig, &names, |note| note).await;
    let after = reports(&rig);
    assert_eq!(after.len(), AGENTS);
    let places = |rows: &BTreeMap<EventId, TraceEvent>| {
        let places = rows.iter().map(|(id, row)| (*id, row.started_at));
        places.collect::<Vec<_>>()
    };
    assert_eq!(places(&after), places(&before), "each in its own place");
    let seen = picture(&rig);
    let told = seen.words.iter();
    let told = told.filter(|word| word.kind == WordKind::Report).count();
    assert_eq!(told, AGENTS);
    let paid = seen.members.iter().filter(|member| member.toll().is_some());
    assert_eq!(paid.count(), AGENTS);
}

#[tokio::test(flavor = "multi_thread")]
async fn words_that_were_forgotten_are_never_written_over() {
    let (mut rig, names) = crowd().await;
    let before = reports(&rig);
    let without = |note: String| note.replace("<result>Ported.</result>\n", "");
    notes(&mut rig, &names, without).await;
    let after = reports(&rig);
    assert_eq!(after.len(), AGENTS);
    for (id, row) in &before {
        assert_eq!(text_of(&after[id]), text_of(row));
    }
}
