use std::path::Path;
use std::sync::Arc;

use crate::ids::EventId;
use crate::proof::{Evidence, Proof, ProvenChange};
use crate::trace::{TraceEvent, TraceKind, TracePayload};

type Told = Arc<TraceEvent>;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Facts {
    pub asked: Option<Told>,
    pub said: Option<Told>,
    pub evidence: Option<Evidence>,
    pub checked: Option<EventId>,
    pub is_later: bool,
}

pub fn text_of(event: &TraceEvent) -> &str {
    match &event.payload {
        TracePayload::Text { text } => text,
        _ => &event.summary,
    }
}

fn is_asked_by_the_person(event: &TraceEvent) -> bool {
    event.kind == TraceKind::Prompt && event.agent_id.is_none()
}

fn is_a_launch_of(event: &TraceEvent, agent: &str) -> bool {
    event.kind == TraceKind::Subagent && event.agent_id.as_deref() == Some(agent)
}

pub fn message_of(events: &[Told], edit: &TraceEvent) -> Option<usize> {
    let at = events.iter().position(|event| event.id == edit.id)?;
    let began = match &edit.agent_id {
        Some(agent) => events[..=at]
            .iter()
            .position(|event| {
                is_a_launch_of(event, agent) || event.agent_id.as_ref() == Some(agent)
            })
            .unwrap_or(at),
        None => at,
    };
    events[..=began]
        .iter()
        .rposition(|event| is_asked_by_the_person(event))
}

pub fn facts_of_an_edit(events: &[Told], edit: EventId, folder: &Path) -> Facts {
    let Some(at) = events.iter().position(|event| event.id == edit) else {
        return Facts::default();
    };
    let edited = &events[at];
    let asked = message_of(events, edited);
    let since = asked.map_or(0, |asked| asked + 1);
    let said = events[since.min(at)..at]
        .iter()
        .rfind(|event| event.kind == TraceKind::Message && event.agent_id == edited.agent_id);
    Facts {
        said: said.cloned(),
        ..facts_after(events, asked, at, folder)
    }
}

pub fn facts_of_a_turn(events: &[Told], asked: EventId, folder: &Path) -> Facts {
    let Some(at) = events.iter().position(|event| event.id == asked) else {
        return Facts::default();
    };
    facts_after(events, Some(at), at, folder)
}

fn facts_after(events: &[Told], asked: Option<usize>, from: usize, folder: &Path) -> Facts {
    let mut facts = Facts {
        asked: asked.map(|at| Arc::clone(&events[at])),
        ..Facts::default()
    };
    let after = &events[from..];
    let Some(first) = after.first() else {
        return facts;
    };
    let is_an_edit = first.kind == TraceKind::FileEdit;
    let words = facts.asked.as_deref().map_or("", text_of);
    let mut proof = Proof::begins(first.session_id, words, first.started_at);
    proof = proof.works_in(folder, None);
    for (at, event) in after.iter().enumerate() {
        if at > 0 && is_asked_by_the_person(event) {
            if facts.checked.is_some() {
                break;
            }
            facts.is_later = true;
        }
        let is_a_command = matches!(event.payload, TracePayload::Command { .. });
        if is_a_command && !is_an_edit && !facts.is_later {
            continue;
        }
        proof.hear(event);
        if is_a_run(event) && has_heard_a_check(&proof, event) {
            facts.checked = Some(event.id);
        }
    }
    facts.is_later &= facts.checked.is_some();
    if proof.changes.is_empty() {
        proof.changes.push(ProvenChange {
            path: String::new(),
            added: 0,
            removed: 0,
        });
    }
    facts.evidence = facts.checked.and_then(|_| proof.evidence());
    facts
}

fn has_heard_a_check(proof: &Proof, event: &TraceEvent) -> bool {
    let mut checks = proof.checks.iter().chain(&proof.ran);
    checks.any(|check| check.started_at == event.started_at)
}

fn is_a_run(event: &TraceEvent) -> bool {
    matches!(
        event.payload,
        TracePayload::Gate { .. } | TracePayload::Command { .. }
    )
}
