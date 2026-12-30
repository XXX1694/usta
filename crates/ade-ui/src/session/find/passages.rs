use std::sync::Arc;

use ade_core::{EventId, RowKind, Timeline, TimelineItem, TraceEvent, enclosed};
use ade_files::search::Search;
use chrono::{DateTime, Utc};

use super::plainly::plainly;
use crate::cockpit::is_said_by_usta;
use crate::detail::event_detail;
use crate::session::items::body_of;
use crate::session::prompt::written;
use crate::session::walk::opens;
use crate::theme::layout;

const MOST_HITS: usize = 10_000;
const PLACE_OF_A_HUNK: &str = "@@";

#[derive(Clone, Debug, PartialEq)]
pub(in crate::session) struct Passage {
    pub top: EventId,
    pub key: EventId,
    pub at: DateTime<Utc>,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::session) struct Hit {
    pub passage: usize,
    pub nth: usize,
}

pub(in crate::session) fn is_counted(line: &str) -> bool {
    !line.starts_with(PLACE_OF_A_HUNK)
}

fn unfolded(events: &[Arc<TraceEvent>]) -> String {
    let lines = events
        .iter()
        .flat_map(|event| event_detail(event, layout::DETAIL_LINES));
    let lines = lines
        .map(|line| line.text)
        .filter(|line| is_counted(line.as_str()));
    lines.collect::<Vec<_>>().join("\n")
}

fn told(item: &TimelineItem) -> Option<String> {
    match item {
        TimelineItem::Prompt(event) if is_said_by_usta(event) => None,
        TimelineItem::Prompt(event) => {
            let words = enclosed::opened(body_of(event)).words;
            Some(written(words).collect::<Vec<_>>().join("\n"))
        }
        TimelineItem::Text(event) => Some(plainly(body_of(event))),
        TimelineItem::Row(row) => {
            let special = [
                RowKind::Board,
                RowKind::Redrawn,
                RowKind::Return,
                RowKind::Rule,
            ];
            if !special.contains(&row.kind()) && opens(row.events()) {
                return Some(unfolded(row.events()));
            }
            let label = row.label();
            Some(format!("{} {}", label.text, label.code.unwrap_or_default()))
        }
        TimelineItem::Gate(event) | TimelineItem::Error(event) => {
            let alone = std::slice::from_ref(event);
            Some(match opens(alone) {
                true => unfolded(alone),
                false => event.said(),
            })
        }
        TimelineItem::Permission(event) | TimelineItem::Question(event) => Some(event.said()),
        TimelineItem::Subagent(subagent) => {
            let parts = [subagent.task(), subagent.report().map(|(_, report)| report)];
            let parts: Vec<String> = parts.into_iter().flatten().map(plainly).collect();
            Some(parts.join("\n"))
        }
        TimelineItem::Drawing(_) => None,
    }
}

fn tells(top: EventId, at: DateTime<Utc>, item: &TimelineItem, all: &mut Vec<Passage>) {
    let text = told(item).filter(|text| !text.trim().is_empty());
    all.extend(text.map(|text| Passage {
        top,
        key: item.key(),
        at,
        text,
    }));
    if let TimelineItem::Subagent(subagent) = item {
        for step in subagent.items() {
            tells(top, at, step, all);
        }
    }
}

pub(in crate::session) fn passages(timeline: &Timeline) -> Vec<Passage> {
    let mut all = Vec::new();
    for item in timeline.items() {
        let top = item.key();
        let at = match item {
            TimelineItem::Subagent(subagent) => Some(subagent.started_at()),
            _ => timeline.event(top).map(|event| event.started_at),
        };
        if let Some(at) = at {
            tells(top, at, item, &mut all);
        }
    }
    all
}

pub(in crate::session) fn hits(search: &Search, passages: &[Passage]) -> Vec<Hit> {
    let each = passages.iter().enumerate().flat_map(|(passage, it)| {
        let count = search.places(&it.text).len();
        (0..count).map(move |nth| Hit { passage, nth })
    });
    each.take(MOST_HITS).collect()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use ade_core::{SessionId, Stage, TraceKind, TracePayload};
    use ade_files::search::Ask;

    use super::*;

    fn event(session: SessionId, kind: TraceKind, payload: TracePayload) -> Arc<TraceEvent> {
        let event = TraceEvent::new(session, Stage::Direct, "", kind, "a summary");
        Arc::new(event.with_payload(payload).finished())
    }

    #[test]
    fn a_word_is_counted_in_words_and_in_what_is_folded() {
        let session = SessionId::new();
        let said = |kind, text: &str| {
            let text = text.to_owned();
            event(session, kind, TracePayload::Text { text })
        };
        let command = TracePayload::Command {
            command: "grep total cart.rs".to_owned(),
            exit_code: Some(0),
            output: "let total = 1;\nother".to_owned(),
        };
        let timeline = Timeline::from_events([
            said(TraceKind::Prompt, "Why is the Total wrong?"),
            event(session, TraceKind::Command, command),
            said(TraceKind::Message, "The **total** adds `total` twice."),
        ]);
        let all = passages(&timeline);
        let ask = Ask {
            words: "total".to_owned(),
            ..Ask::default()
        };
        let search = Search::new(Path::new(""), &ask).unwrap();
        let found: Vec<(usize, usize)> = hits(&search, &all)
            .iter()
            .map(|hit| (hit.passage, hit.nth))
            .collect();
        assert_eq!(found, [(0, 0), (1, 0), (1, 1), (2, 0), (2, 1)]);
    }
}
