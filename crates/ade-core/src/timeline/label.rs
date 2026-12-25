use std::sync::Arc;

use serde_json::Value;

use super::row::{RowKind, RowLabel};
use crate::deeds::{self, Tense};
use crate::letter::{self, Letter};
use crate::trace::{ToolStatus, TraceEvent, TracePayload};

const NOTE_LIMIT: usize = 64;
const TARGET_KEYS: [&str; 8] = [
    "target",
    "file_path",
    "path",
    "pattern",
    "query",
    "command",
    "url",
    "description",
];

pub(super) fn merged_label(kind: RowKind, events: &[Arc<TraceEvent>]) -> RowLabel {
    if kind == RowKind::Work || events.iter().any(|event| refused_edit(event)) {
        return work_label(events);
    }
    let mut targets: Vec<&str> = events.iter().filter_map(|event| target_of(event)).collect();
    targets.sort_unstable();
    targets.dedup();
    let distinct = targets.len().max(1);
    let text = match kind {
        RowKind::Read if distinct == 1 => "Read".to_owned(),
        RowKind::Read => format!("Read {distinct} files"),
        RowKind::Edit if distinct == 1 => "Edited".to_owned(),
        RowKind::Edit => format!("Edited {distinct} files"),
        RowKind::Search => format!("Ran {} searches", events.len()),
        RowKind::Device | RowKind::Board => format!("{} device actions", events.len()),
        RowKind::Command | RowKind::Git => format!("Ran {} commands", events.len()),
        RowKind::Subagent => format!("{} subagents", events.len()),
        RowKind::Redrawn => format!("{} drawings", events.len()),
        RowKind::Letter => format!("{} messages", events.len()),
        RowKind::Tool | RowKind::Work => capitalized(&used(events).unwrap_or_default()),
    };
    let code = match (kind, targets.as_slice()) {
        (RowKind::Read | RowKind::Edit, [only]) => Some(file_name(only).to_owned()),
        _ => None,
    };
    RowLabel {
        text,
        code,
        note: None,
    }
}

fn work_label(events: &[Arc<TraceEvent>]) -> RowLabel {
    let count = |kinds: &[RowKind]| {
        events
            .iter()
            .filter(|event| RowKind::of(event).is_some_and(|kind| kinds.contains(&kind)))
            .count()
    };
    let files = |kind: RowKind, refused: bool| {
        let mut targets: Vec<&str> = events
            .iter()
            .filter(|event| RowKind::of(event) == Some(kind) && refused_edit(event) == refused)
            .map(|event| target_of(event).unwrap_or_default())
            .collect();
        targets.sort_unstable();
        targets.dedup();
        targets.len()
    };
    let parts: Vec<String> = [
        (files(RowKind::Edit, false), "edited", "file", "files"),
        (files(RowKind::Edit, true), "tried to edit", "file", "files"),
        (
            count(&[RowKind::Command, RowKind::Git]),
            "ran",
            "command",
            "commands",
        ),
        (files(RowKind::Read, false), "read", "file", "files"),
        (count(&[RowKind::Search]), "ran", "search", "searches"),
        (
            count(&[RowKind::Device]),
            "made",
            "device action",
            "device actions",
        ),
    ]
    .into_iter()
    .filter(|(number, ..)| *number > 0)
    .map(|(number, verb, one, many)| {
        let noun = if number == 1 { one } else { many };
        format!("{verb} {number} {noun}")
    })
    .chain(used(events))
    .collect();
    let note = events
        .iter()
        .rev()
        .find(|event| event.is_running())
        .and_then(|event| RowKind::of(event).map(|kind| event_label(kind, event)))
        .map(|label| match label.code {
            Some(code) => format!("{} {code}", label.text),
            None => label.text,
        });
    RowLabel {
        text: capitalized(&parts.join(", ")),
        code: None,
        note,
    }
}

fn used(events: &[Arc<TraceEvent>]) -> Option<String> {
    let mut servers: Vec<(String, usize)> = Vec::new();
    let mut own = 0;
    for event in events {
        let TracePayload::Tool { tool, .. } = &event.payload else {
            continue;
        };
        if RowKind::of(event) != Some(RowKind::Tool) {
            continue;
        }
        let Some(server) = deeds::other_server(tool) else {
            own += 1;
            continue;
        };
        match servers.iter_mut().find(|(known, _)| *known == server) {
            Some((_, times)) => *times += 1,
            None => servers.push((server, 1)),
        }
    }
    let tools = match own {
        0 => None,
        1 => Some("1 tool".to_owned()),
        many => Some(format!("{many} tools")),
    };
    let is_all = servers.iter().map(|(_, times)| times).sum::<usize>() == events.len();
    let named = match servers.as_slice() {
        [] => None,
        [(only, times)] if *times > 1 && is_all => Some(format!("{only} {times} times")),
        [(only, _)] => Some(only.clone()),
        [(one, _), (other, _)] if tools.is_none() => Some(format!("{one} and {other}")),
        [(one, _), (other, _)] => Some(format!("{one}, {other}")),
        many => Some(format!("{} services", many.len())),
    };
    let what = match (named, tools) {
        (Some(named), Some(tools)) => format!("{named} and {tools}"),
        (Some(only), None) | (None, Some(only)) => only,
        (None, None) => return None,
    };
    Some(format!("used {what}"))
}

fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

pub fn event_label(kind: RowKind, event: &TraceEvent) -> RowLabel {
    let running = event.is_running();
    let target = target_of(event);
    match kind {
        RowKind::Work => {
            let own = RowKind::of(event).filter(|own| *own != RowKind::Work);
            event_label(own.unwrap_or(RowKind::Tool), event)
        }
        RowKind::Read => RowLabel {
            text: if running { "Reading" } else { "Read" }.to_owned(),
            code: target.map(|path| file_name(path).to_owned()),
            note: why_failed(event),
        },
        RowKind::Edit => RowLabel {
            text: if refused_edit(event) {
                "Edit"
            } else {
                "Edited"
            }
            .to_owned(),
            code: target.map(|path| file_name(path).to_owned()),
            note: why_failed(event),
        },
        RowKind::Search => RowLabel {
            text: if running { "Searching" } else { "Searched" }.to_owned(),
            code: target.map(str::to_owned),
            note: why_failed(event),
        },
        RowKind::Command | RowKind::Git => RowLabel {
            text: if running { "Running" } else { "Ran" }.to_owned(),
            code: target.map(first_line),
            note: outcome_of(event),
        },
        RowKind::Letter => letter_label(event),
        RowKind::Subagent | RowKind::Redrawn => RowLabel {
            text: event.said(),
            code: None,
            note: None,
        },
        RowKind::Board => RowLabel {
            text: match &event.payload {
                TracePayload::Device { detail, .. } => detail.clone(),
                _ => event.said(),
            },
            code: None,
            note: None,
        },
        RowKind::Device => RowLabel {
            text: match &event.payload {
                TracePayload::Device { action, detail, .. } => deeds::told_step(action, detail),
                TracePayload::Tool { tool, input, .. } => {
                    let tense = tense_of(event);
                    let known = event.deed_in(tense);
                    known.unwrap_or_else(|| deeds::retold(tool, &event.summary, input, tense))
                }
                _ => event.said(),
            },
            code: None,
            note: why_failed(event),
        },
        RowKind::Tool => match &event.payload {
            TracePayload::Tool { tool, input, .. } => {
                let skill = input.get("skill").and_then(Value::as_str);
                let skill = skill.map(|skill| format!("the {skill} skill"));
                RowLabel {
                    text: deeds::say(tool, tense_of(event), skill.as_deref()),
                    code: target.map(shown_target),
                    note: why_failed(event),
                }
            }
            _ => RowLabel {
                text: event.said(),
                code: None,
                note: None,
            },
        },
    }
}

fn letter_label(event: &TraceEvent) -> RowLabel {
    let letter = Letter::of(event);
    let to = letter
        .as_ref()
        .map_or("", |letter| letter::addressee(&letter.to));
    let is_lost = letter.as_ref().is_some_and(|it| it.delivery.is_lost());
    let text = if event.is_running() {
        format!("Writing to {to}")
    } else if is_lost {
        format!("Did not reach {to}")
    } else {
        format!("Wrote to {to}")
    };
    RowLabel {
        text,
        code: None,
        note: Some(event.summary.clone()).filter(|line| !line.is_empty()),
    }
}

pub(crate) fn tense_of(event: &TraceEvent) -> Tense {
    if event.is_running() {
        Tense::Running
    } else if event_failed(event) {
        Tense::Asked
    } else {
        Tense::Done
    }
}

fn shown_target(target: &str) -> String {
    let line = first_line(target);
    let is_path = line.starts_with(['/', '~']) && !line.contains(char::is_whitespace);
    if is_path {
        file_name(&line).to_owned()
    } else {
        line
    }
}

pub fn target_of(event: &TraceEvent) -> Option<&str> {
    match &event.payload {
        TracePayload::FileEdit { path, .. } => Some(path),
        TracePayload::Command { command, .. } => Some(command),
        TracePayload::Tool { input, .. } => input_target(input),
        _ => None,
    }
}

fn input_target(input: &Value) -> Option<&str> {
    match input {
        Value::String(text) => Some(text),
        Value::Object(fields) => TARGET_KEYS
            .iter()
            .find_map(|key| fields.get(*key).and_then(Value::as_str)),
        _ => None,
    }
}

fn outcome_of(event: &TraceEvent) -> Option<String> {
    let TracePayload::Command {
        exit_code, output, ..
    } = &event.payload
    else {
        return None;
    };
    let code = (*exit_code)?;
    let last = output
        .lines()
        .rev()
        .map(str::trim)
        .find(|line| !line.is_empty());
    match last {
        Some(line) if line.chars().count() <= NOTE_LIMIT => Some(line.to_owned()),
        _ if code != 0 => Some(format!("exit {code}")),
        _ => None,
    }
}

fn why_failed(event: &TraceEvent) -> Option<String> {
    let TracePayload::Tool {
        output: Some(said),
        status: ToolStatus::Failed,
        ..
    } = &event.payload
    else {
        return None;
    };
    Some(first_line(said)).filter(|why| !why.is_empty() && why.chars().count() <= NOTE_LIMIT)
}

fn refused_edit(event: &TraceEvent) -> bool {
    RowKind::of(event) == Some(RowKind::Edit) && event_failed(event)
}

pub(super) fn event_failed(event: &TraceEvent) -> bool {
    match &event.payload {
        TracePayload::Command { exit_code, .. } => exit_code.is_some_and(|code| code != 0),
        TracePayload::Tool { status, .. } => *status == ToolStatus::Failed,
        TracePayload::Letter { delivery, .. } => delivery.is_lost(),
        _ => false,
    }
}

fn first_line(text: &str) -> String {
    text.lines().next().unwrap_or_default().trim().to_owned()
}

pub fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}
