use std::path::Path;
use std::sync::Arc;

use crate::ids::EventId;
use crate::proof::{Evidence, Proof};
use crate::trace::{TraceEvent, TraceKind, TracePayload};

type Told = Arc<TraceEvent>;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Facts {
    pub asked: Option<Told>,
    pub said: Option<Told>,
    pub evidence: Option<Evidence>,
    pub checked: Option<EventId>,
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

fn is_a_check(event: &TraceEvent) -> bool {
    matches!(
        event.payload,
        TracePayload::Gate { .. } | TracePayload::Command { .. }
    )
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
    let after = &events[from..];
    let ends = after
        .iter()
        .skip(1)
        .position(|event| is_asked_by_the_person(event))
        .map_or(after.len(), |ends| ends + 1);
    let turn = &after[..ends];
    let asked = asked.map(|at| Arc::clone(&events[at]));
    let evidence = turn.first().and_then(|first| {
        let words = asked.as_deref().map_or("", text_of);
        let mut proof = Proof::begins(first.session_id, words, first.started_at);
        proof = proof.works_in(folder, None);
        turn.iter().for_each(|event| proof.hear(event));
        proof.evidence()
    });
    let checked = turn.iter().rfind(|event| is_a_check(event));
    Facts {
        asked,
        said: None,
        evidence,
        checked: checked.map(|event| event.id),
    }
}
