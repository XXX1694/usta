use ade_words::{Tongue, said_in, tongue};

use crate::trace::{TraceEvent, TraceKind, TracePayload};
use crate::veil::without_keys;

pub(super) const SAID: u8 = 0;
pub(super) const DONE: u8 = 1;
const TONGUES: [Tongue; 3] = [Tongue::English, Tongue::Russian, Tongue::Kazakh];
const LONGEST: usize = 64 * 1024;

pub(super) struct Heard {
    pub(super) weight: u8,
    pub(super) pieces: Vec<String>,
}

fn weight_of(kind: TraceKind) -> Option<u8> {
    match kind {
        TraceKind::Prompt
        | TraceKind::Message
        | TraceKind::Question
        | TraceKind::Subagent
        | TraceKind::Letter => Some(SAID),
        TraceKind::ToolCall
        | TraceKind::FileEdit
        | TraceKind::Command
        | TraceKind::GateCheck
        | TraceKind::Permission
        | TraceKind::DeviceAction
        | TraceKind::Error
        | TraceKind::Drawing => Some(DONE),
        TraceKind::StageTransition | TraceKind::Thought | TraceKind::Handoff | TraceKind::Usage => {
            None
        }
    }
}

fn whole(text: &str) -> &str {
    match text
        .char_indices()
        .map(|(at, _)| at)
        .find(|at| *at >= LONGEST)
    {
        Some(end) => &text[..end],
        None => text,
    }
}

fn own_words(payload: &TracePayload) -> Vec<&str> {
    match payload {
        TracePayload::Text { text }
        | TracePayload::Report { text, .. }
        | TracePayload::Letter { text, .. } => vec![text],
        TracePayload::FileEdit { path, .. } => vec![path],
        TracePayload::Command { command, .. } | TracePayload::Gate { command, .. } => vec![command],
        TracePayload::Permission { detail, .. } => vec![detail],
        TracePayload::Question {
            question, options, ..
        } => std::iter::once(question)
            .chain(options)
            .map(String::as_str)
            .collect(),
        TracePayload::None
        | TracePayload::Tool { .. }
        | TracePayload::Usage { .. }
        | TracePayload::Transition { .. }
        | TracePayload::Handoff { .. }
        | TracePayload::Device { .. }
        | TracePayload::Json { .. }
        | TracePayload::Drawing { .. }
        | TracePayload::Redrawn { .. }
        | TracePayload::WentBack { .. } => Vec::new(),
    }
}

fn told_lines(event: &TraceEvent) -> Vec<String> {
    let Some(fact) = &event.fact else {
        return vec![event.summary.clone()];
    };
    let here = tongue();
    let others = TONGUES.into_iter().filter(|other| *other != here);
    let mut lines: Vec<String> = Vec::new();
    for tongue in std::iter::once(here).chain(others) {
        let line = said_in(tongue, || fact.say());
        if !lines.contains(&line) {
            lines.push(line);
        }
    }
    lines
}

pub(super) fn heard_in(event: &TraceEvent) -> Option<Heard> {
    let weight = weight_of(event.kind)?;
    let own = own_words(&event.payload).into_iter().map(whole);
    let mut pieces: Vec<String> = own
        .filter(|text| !text.trim().is_empty())
        .map(str::to_owned)
        .collect();
    let is_text = matches!(event.payload, TracePayload::Text { .. });
    if !(is_text && weight == SAID) {
        pieces.extend(told_lines(event));
    }
    let pieces = pieces.iter().map(|piece| without_keys(piece)).collect();
    Some(Heard { weight, pieces })
}
