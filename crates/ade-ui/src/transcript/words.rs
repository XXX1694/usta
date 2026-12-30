use std::path::Path;
use std::sync::Arc;

use ade_core::timeline::event_label;
use ade_core::veil::for_others;
use ade_core::{RowKind, RowLabel, Timeline, TimelineItem, TraceEvent, TracePayload, enclosed};
use ade_words as say;
use chrono::{DateTime, Local, Utc};

use crate::format::from_the_root;
use crate::session::body_of;
use crate::status::gate_word;

const STEP: &str = "  ";

pub(super) struct Told<'a> {
    pub title: &'a str,
    pub agent: &'a str,
    pub project: Option<&'a str>,
    pub root: &'a Path,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Speaks {
    Person,
    Agent,
}

struct Sheet<'a> {
    of: &'a Told<'a>,
    written: String,
    speaks: Option<Speaks>,
    is_in_a_list: bool,
}

fn hour(at: DateTime<Utc>) -> String {
    let at = at.with_timezone(&Local);
    at.format("%Y-%m-%d %H:%M").to_string()
}

fn in_one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn act(label: &RowLabel) -> String {
    let code = label.code.as_deref().map(in_one_line);
    let code = code.map(|code| match code.contains('`') {
        true => code,
        false => format!("`{code}`"),
    });
    let parts = [Some(in_one_line(&label.text)), code];
    let parts = parts.into_iter().flatten().filter(|part| !part.is_empty());
    parts.collect::<Vec<_>>().join(" ")
}

fn acts(kind: RowKind, events: &[Arc<TraceEvent>]) -> impl Iterator<Item = String> + '_ {
    events
        .iter()
        .map(move |event| act(&event_label(RowKind::of(event).unwrap_or(kind), event)))
}

fn check(event: &TraceEvent) -> String {
    match &event.payload {
        TracePayload::Gate { check, status, .. } => format!("{check}: {}", gate_word(*status)),
        _ => event.said(),
    }
}

impl Sheet<'_> {
    fn clean(&self, text: &str) -> String {
        for_others(&from_the_root(text, self.of.root))
    }

    fn apart(&mut self) {
        if !self.written.is_empty() {
            let ends = self.written.trim_end().len();
            self.written.truncate(ends);
            self.written.push_str("\n\n");
        }
        self.is_in_a_list = false;
    }

    fn named(&mut self, speaks: Speaks, at: DateTime<Utc>) {
        if speaks == Speaks::Agent && self.speaks == Some(Speaks::Agent) {
            return;
        }
        self.speaks = Some(speaks);
        self.apart();
        let name = match speaks {
            Speaks::Person => say::session_menu::you(),
            Speaks::Agent => self.of.agent,
        };
        let heading = format!("## {name} · {}\n\n", hour(at));
        self.written.push_str(&heading);
    }

    fn says(&mut self, text: &str) {
        let text = self.clean(text);
        self.apart();
        self.written.push_str(text.trim());
        self.written.push('\n');
    }

    fn does(&mut self, depth: usize, what: &str) {
        let what = in_one_line(&self.clean(what));
        if what.is_empty() {
            return;
        }
        if !self.is_in_a_list {
            self.apart();
            self.is_in_a_list = true;
        }
        let line = format!("{}- {what}\n", STEP.repeat(depth));
        self.written.push_str(&line);
    }

    fn tells(&mut self, depth: usize, item: &TimelineItem) {
        match item {
            TimelineItem::Prompt(event) => {
                self.named(Speaks::Person, event.started_at);
                let opened = enclosed::opened(body_of(event));
                self.says(opened.words);
                for file in &opened.files {
                    self.does(0, file);
                }
            }
            TimelineItem::Text(event) if depth == 0 => {
                self.named(Speaks::Agent, event.started_at);
                self.says(body_of(event));
            }
            TimelineItem::Text(event) => self.does(depth, body_of(event)),
            TimelineItem::Row(row) => {
                let first = row.events().first().map(|event| event.started_at);
                if let Some(at) = first.filter(|_| depth == 0) {
                    self.named(Speaks::Agent, at);
                }
                for what in acts(row.kind(), row.events()) {
                    self.does(depth, &what);
                }
            }
            TimelineItem::Gate(event) => self.does(depth, &check(event)),
            TimelineItem::Error(event)
            | TimelineItem::Permission(event)
            | TimelineItem::Question(event)
            | TimelineItem::Drawing(event) => self.does(depth, &event.said()),
            TimelineItem::Subagent(subagent) => {
                if depth == 0 {
                    self.named(Speaks::Agent, subagent.started_at());
                }
                let task = subagent.task().unwrap_or(subagent.kind());
                self.does(depth, &say::session_menu::helper(task));
                for step in subagent.items() {
                    self.tells(depth + 1, step);
                }
            }
        }
    }
}

pub(super) fn written(told: &Told<'_>, timeline: &Timeline) -> String {
    let mut sheet = Sheet {
        of: told,
        written: String::new(),
        speaks: None,
        is_in_a_list: false,
    };
    let title = in_one_line(&sheet.clean(told.title));
    sheet.written = match told.project {
        Some(project) => format!("# {title}\n\n{project}\n"),
        None => format!("# {title}\n"),
    };
    for item in timeline.items() {
        sheet.tells(0, item);
    }
    sheet.written
}

#[cfg(test)]
mod tests {
    use ade_core::{SessionId, Stage, TraceKind};

    use super::*;

    fn event(session: SessionId, kind: TraceKind, payload: TracePayload) -> Arc<TraceEvent> {
        let event = TraceEvent::new(session, Stage::Direct, "", kind, "a summary");
        Arc::new(event.with_payload(payload).finished())
    }

    #[test]
    fn a_conversation_is_told_in_its_order_without_keys_and_places() {
        let session = SessionId::new();
        let said = |kind, text: &str| {
            let text = text.to_owned();
            event(session, kind, TracePayload::Text { text })
        };
        let key = format!("sk-ant-api03-{}", "aB3dE5fG7h".repeat(4));
        let command = TracePayload::Command {
            command: "cat /Users/dev/work/shop/src/cart.rs".to_owned(),
            exit_code: Some(0),
            output: "secret output".to_owned(),
        };
        let timeline = Timeline::from_events([
            said(TraceKind::Prompt, &format!("Use {key} for the shop")),
            said(TraceKind::Message, "## Plan\n\n- read\n- write"),
            event(session, TraceKind::Command, command),
            said(TraceKind::Message, "Done."),
            said(TraceKind::Prompt, "Thanks"),
        ]);
        let told = Told {
            title: "Shop",
            agent: "Claude",
            project: Some("harbor_app"),
            root: Path::new("/Users/dev/work/shop"),
        };
        let text = written(&told, &timeline);
        assert!(
            text.starts_with("# Shop\n\nharbor_app\n\n## You · "),
            "{text}"
        );
        let places = [
            "for the shop",
            "## Claude",
            "- read\n- write",
            "`cat src/cart.rs`",
        ];
        let places = places.map(|piece| {
            text.find(piece)
                .unwrap_or_else(|| panic!("{piece}: {text}"))
        });
        assert!(places.is_sorted(), "{text}");
        assert!(text.find("Done.") < text.find("Thanks"), "{text}");
        assert_eq!(text.matches("## Claude").count(), 1, "{text}");
        for hidden in [key.as_str(), "/Users/dev", "secret output"] {
            assert!(!text.contains(hidden), "{hidden}: {text}");
        }
    }

    #[test]
    fn the_name_of_the_account_stays_here_and_other_text_as_it_was() {
        let session = SessionId::new();
        let said = [
            "Look at /Users/serikbay/Desktop",
            "cd /Users/serikbay",
            "HOME=/Users/serikbay/work",
            "file:///Users/serikbay/notes/plan.md",
            "GET /api/v1/users answers",
            "cat /etc/nginx/conf.d/shop.conf",
        ];
        let events = said.map(|text| {
            let text = text.to_owned();
            event(session, TraceKind::Message, TracePayload::Text { text })
        });
        let told = Told {
            title: "/Users/serikbay/work/shop",
            agent: "Claude",
            project: None,
            root: Path::new("/Users/serikbay/work/shop"),
        };
        let text = written(&told, &Timeline::from_events(events));
        assert!(!text.contains("serikbay"), "{text}");
        for whole in [
            "Look at ~/Desktop",
            "GET /api/v1/users answers",
            "cat /etc/nginx/conf.d/shop.conf",
        ] {
            assert!(text.contains(whole), "{whole}: {text}");
        }
    }
}
