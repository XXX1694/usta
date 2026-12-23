use ade_core::{RowKind, TaskSession, TimelineItem, TraceEvent, TracePayload};

use crate::cockpit::Cockpit;

const LONGEST: usize = 60;
const FEWEST_WORDS: usize = 2;
const SMALL_WORD: usize = 3;
const CUT: char = '…';
const NOT_A_TASK: [char; 2] = ['/', '<'];
const MENTION: char = '@';
const ENDS: [char; 5] = ['.', '!', '?', ',', ':'];

fn subject(asked: &str) -> Option<String> {
    let line = asked.lines().map(str::trim).find(|line| !line.is_empty())?;
    if line.starts_with(NOT_A_TASK) {
        return None;
    }
    let words: Vec<&str> = line
        .split_whitespace()
        .skip_while(|word| word.starts_with(MENTION))
        .collect();
    let mut length = 0;
    let mut kept = words
        .iter()
        .take_while(|word| {
            length += word.chars().count() + 1;
            length <= LONGEST + 1
        })
        .count();
    if kept < words.len() {
        let hangs = |word: &&&str| word.chars().count() <= SMALL_WORD;
        kept -= words[..kept].iter().rev().take_while(hangs).count();
    }
    let named = words[..kept].join(" ");
    (kept >= FEWEST_WORDS).then(|| named.trim_end_matches(ENDS).to_owned())
}

fn text_of(prompt: &TraceEvent) -> &str {
    match &prompt.payload {
        TracePayload::Text { text } => text,
        _ => &prompt.summary,
    }
}

impl Cockpit {
    pub fn can_commit(&self) -> bool {
        self.shown_session()
            .and_then(|id| self.state.session(id))
            .and_then(|session| self.git_of(session))
            .is_some_and(|git| !git.files.is_empty())
    }

    pub fn commit_subject(&self, session: &TaskSession) -> Option<String> {
        let committed = self.git_of(session)?.snapshot.committed_at;
        let items = self.state.timeline(session.id)?.items();
        let turns = turns_since(items, committed);
        let edited = turns.iter().find(|turn| turn.edits);
        let last = || turns.last().filter(|_| self.works_alone(session));
        let turn = edited.or_else(last)?;
        let opens = turn.asked == session.prompt;
        let named = Some(&session.title).filter(|title| opens && !title.ends_with(CUT));
        named
            .and_then(|title| subject(title))
            .or_else(|| Some(turn.subject.clone()))
    }

    fn works_alone(&self, session: &TaskSession) -> bool {
        let is_beside = |other: &TaskSession| {
            other.id != session.id && other.project_root == session.project_root
        };
        let mut others = self.state.sessions().iter();
        !others.any(|other| is_beside(other) && self.state.is_open(other))
    }
}

struct Turn<'a> {
    asked: &'a str,
    subject: String,
    edits: bool,
}

fn edits(item: &TimelineItem) -> bool {
    match item {
        TimelineItem::Row(row) => row.events_of(RowKind::Edit).next().is_some(),
        TimelineItem::Subagent(subagent) => subagent.items().iter().any(edits),
        _ => false,
    }
}

fn turns_since(items: &[TimelineItem], committed: Option<i64>) -> Vec<Turn<'_>> {
    let mut turns = Vec::new();
    let mut has_edits = false;
    for item in items.iter().rev() {
        let TimelineItem::Prompt(prompt) = item else {
            has_edits |= edits(item);
            continue;
        };
        if committed.is_some_and(|committed| prompt.started_at.timestamp() <= committed) {
            break;
        }
        let asked = text_of(prompt);
        let edits = std::mem::take(&mut has_edits);
        turns.extend(subject(asked).map(|subject| Turn {
            asked,
            subject,
            edits,
        }));
    }
    turns.reverse();
    turns
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use ade_core::{SessionId, Stage, Timeline, TraceKind};
    use chrono::DateTime;

    use super::*;

    fn told(kind: TraceKind, said: &str, at: i64) -> Arc<TraceEvent> {
        let payload = match kind {
            TraceKind::FileEdit => TracePayload::FileEdit {
                path: said.to_owned(),
                added: 1,
                removed: 0,
                diff: String::new(),
            },
            _ => TracePayload::Text {
                text: said.to_owned(),
            },
        };
        let mut event = TraceEvent::new(SessionId::new(), Stage::Implementer, "claude", kind, said)
            .with_payload(payload);
        event.started_at = DateTime::from_timestamp(at, 0).unwrap();
        Arc::new(event)
    }

    #[test]
    fn a_commit_is_named_after_what_was_asked_since_the_last_one() {
        let timeline = Timeline::from_events([
            told(TraceKind::Prompt, "Count the items", 10),
            told(TraceKind::FileEdit, "cart.js", 11),
            told(TraceKind::Prompt, "What is left to do", 20),
            told(TraceKind::Prompt, "Add the tax", 30),
            told(TraceKind::FileEdit, "tax.js", 31),
        ]);
        let named = |committed: Option<i64>| {
            let turns = turns_since(timeline.items(), committed);
            let edited = turns.into_iter().find(|turn| turn.edits);
            edited.map(|turn| turn.subject)
        };
        assert_eq!(named(None).as_deref(), Some("Count the items"));
        assert_eq!(named(Some(15)).as_deref(), Some("Add the tax"));
        assert_eq!(named(Some(35)), None);
    }

    #[test]
    fn a_task_becomes_one_short_line() {
        for (asked, named) in [
            ("Fix the cart.", Some("Fix the cart")),
            (
                "\n  Make the page dark!\nand the menu",
                Some("Make the page dark"),
            ),
            ("@cart.js:3 rename this", Some("rename this")),
            (
                "Посчитай товары в корзине",
                Some("Посчитай товары в корзине"),
            ),
            (
                "Find every place where the total of the cart is counted twice and repair it",
                Some("Find every place where the total of the cart is counted"),
            ),
            (
                "Посчитай сумму всех товаров в корзине и покажи её на странице page",
                Some("Посчитай сумму всех товаров в корзине и покажи"),
            ),
            ("yes", None),
            ("/compact now", None),
            ("<task-notification> done", None),
            ("", None),
        ] {
            assert_eq!(subject(asked).as_deref(), named, "{asked}");
        }
    }
}
