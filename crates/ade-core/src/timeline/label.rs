use std::sync::Arc;

use ade_words as say;
use chrono::Local;
use serde_json::Value;

use super::row::{RowKind, RowLabel};
use crate::deeds::{self, Tense};
use crate::letter::{self, Letter};
use crate::server_call::ServerCall;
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

const BETWEEN_PARTS: &str = ", ";

fn is_work(kind: RowKind, events: &[Arc<TraceEvent>]) -> bool {
    kind == RowKind::Work || events.iter().any(|event| refused_edit(event))
}

pub(super) fn merged_label(kind: RowKind, events: &[Arc<TraceEvent>]) -> RowLabel {
    if is_work(kind, events) {
        return work_label(events);
    }
    let targets = targets_of(events);
    let code = match (kind, targets.as_slice()) {
        (RowKind::Read | RowKind::Edit, [only]) => Some(file_name(only).to_owned()),
        _ => None,
    };
    RowLabel {
        text: merged_parts(kind, events).join(BETWEEN_PARTS),
        code,
        note: None,
    }
}

fn targets_of(events: &[Arc<TraceEvent>]) -> Vec<&str> {
    let mut targets: Vec<&str> = events.iter().filter_map(|event| target_of(event)).collect();
    targets.sort_unstable();
    targets.dedup();
    targets
}

pub(super) fn merged_parts(kind: RowKind, events: &[Arc<TraceEvent>]) -> Vec<String> {
    if is_work(kind, events) {
        return work_parts(events);
    }
    let distinct = targets_of(events).len().max(1);
    let text = match kind {
        RowKind::Read if distinct == 1 => say::labels::read_it().to_owned(),
        RowKind::Read => say::labels::read_files(distinct),
        RowKind::Edit if distinct == 1 => say::labels::edited().to_owned(),
        RowKind::Edit => say::labels::edited_files(distinct),
        RowKind::Search => say::labels::ran_searches(events.len()),
        RowKind::Device | RowKind::Board => say::labels::device_actions(events.len()),
        RowKind::Command | RowKind::Git => say::labels::ran_commands(events.len()),
        RowKind::Subagent => say::labels::subagents(events.len()),
        RowKind::Redrawn => say::labels::drawings(events.len()),
        RowKind::Letter => say::labels::messages(events.len()),
        RowKind::Return | RowKind::Rule | RowKind::Tool | RowKind::Work => {
            used(events).unwrap_or_default()
        }
    };
    [Some(text), server_errors(events)]
        .into_iter()
        .flatten()
        .collect()
}

fn server_errors(events: &[Arc<TraceEvent>]) -> Option<String> {
    let calls = events.iter().filter_map(|event| ServerCall::of(event));
    let failed = calls.filter(ServerCall::failed).count();
    (failed > 0).then(|| say::labels::server_errors(failed))
}

type Counted = (usize, fn(usize) -> String);

fn work_parts(events: &[Arc<TraceEvent>]) -> Vec<String> {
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
    let commands = count(&[RowKind::Command, RowKind::Git]);
    let told: [Counted; 6] = [
        (files(RowKind::Edit, false), |n| {
            say::labels::edited_files(n)
        }),
        (files(RowKind::Edit, true), |n| {
            say::labels::tried_to_edit(n)
        }),
        (commands, |n| say::labels::ran_commands(n)),
        (files(RowKind::Read, false), |n| say::labels::read_files(n)),
        (count(&[RowKind::Search]), |n| say::labels::ran_searches(n)),
        (count(&[RowKind::Device]), |n| {
            say::labels::made_device_actions(n)
        }),
    ];
    let parts = told.into_iter().filter(|(number, _)| *number > 0);
    let parts = parts.map(|(number, says)| says(number)).chain(used(events));
    let parts = parts.map(|part| say::small(&part));
    let mut parts: Vec<String> = parts.chain(server_errors(events)).collect();
    if let Some(first) = parts.first_mut() {
        *first = say::capital(first);
    }
    parts
}

fn work_label(events: &[Arc<TraceEvent>]) -> RowLabel {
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
        text: work_parts(events).join(BETWEEN_PARTS),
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
    let tools = (own > 0).then(|| say::labels::tools(own));
    let is_all = servers.iter().map(|(_, times)| times).sum::<usize>() == events.len();
    let named = match servers.as_slice() {
        [] => None,
        [(only, times)] if *times > 1 && is_all => Some(say::labels::times(only, *times)),
        [(only, _)] => Some(only.clone()),
        [(one, _), (other, _)] if tools.is_none() => Some(say::labels::both(one, other)),
        [(one, _), (other, _)] => Some(format!("{one}, {other}")),
        many => Some(say::labels::services(many.len())),
    };
    let what = match (named, tools) {
        (Some(named), Some(tools)) => say::labels::both(named, tools),
        (Some(only), None) | (None, Some(only)) => only,
        (None, None) => return None,
    };
    Some(say::labels::used(what))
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
            text: match running {
                true => say::labels::reading(),
                false => say::labels::read_it(),
            }
            .to_owned(),
            code: target.map(|path| file_name(path).to_owned()),
            note: why_failed(event),
        },
        RowKind::Edit => RowLabel {
            text: if refused_edit(event) {
                say::labels::edit_it()
            } else {
                say::labels::edited()
            }
            .to_owned(),
            code: target.map(|path| file_name(path).to_owned()),
            note: why_failed(event),
        },
        RowKind::Search => RowLabel {
            text: match running {
                true => say::labels::searching(),
                false => say::labels::searched(),
            }
            .to_owned(),
            code: target.map(str::to_owned),
            note: why_failed(event),
        },
        RowKind::Command | RowKind::Git => RowLabel {
            text: match running {
                true => say::labels::running(),
                false => say::labels::ran(),
            }
            .to_owned(),
            code: target.map(first_line),
            note: outcome_of(event),
        },
        RowKind::Letter => letter_label(event),
        RowKind::Return => RowLabel {
            text: match &event.payload {
                TracePayload::WentBack { to, .. } => {
                    let to = to.with_timezone(&Local).format("%H:%M");
                    say::labels::went_back_to(to)
                }
                _ => event.said(),
            },
            code: None,
            note: None,
        },
        RowKind::Subagent | RowKind::Redrawn | RowKind::Rule => RowLabel {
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
                let skill = skill.map(say::labels::the_skill);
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
        say::labels::writing_to(to)
    } else if is_lost {
        say::labels::did_not_reach(to)
    } else {
        say::labels::wrote_to(to)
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
        _ if code != 0 => Some(say::labels::exit_code(code)),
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
